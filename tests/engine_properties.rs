//! The mail engine's invariants as properties: what a fixed bug once broke, stated for every
//! input the parser can be given rather than the one string that broke it. proptest either
//! holds each over thousands of generated cases or hands back a shrunk counterexample.
//!
//! They live here, beside the app, so they build with the app's OpenSSL and run with its
//! other tests; the functions are `sudomail_core`'s.

use proptest::prelude::*;

proptest! {
    /// RFC 6068: any text that starts with `mailto:` is a link, and one that does not never
    /// is; neither ever panics, whatever the text holds (slicing it at byte 7 must not cut
    /// a character in half).
    #[test]
    fn a_link_is_a_mailto_when_it_starts_with_one(link in "\\PC{0,400}") {
        let starts = link
            .get(..7)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("mailto:"));
        prop_assert_eq!(sudomail_core::mailto::is_mailto(&link), starts, "{:?}", link);
        prop_assert_eq!(sudomail_core::mailto::parse(&link).is_some(), starts, "{:?}", link);
    }

    /// A `mailto:` address reaches the new message's To, exactly once, however it is spelled
    /// in the link (path or `to=`, with a subject and body after it).
    #[test]
    fn an_address_written_in_a_link_is_kept(
        local in "[a-z0-9]{1,16}",
        domain in "[a-z0-9]{1,12}\\.[a-z]{2,4}",
    ) {
        let address = format!("{local}@{domain}");
        for link in [
            format!("mailto:{address}"),
            format!("mailto:?to={address}"),
            format!("mailto:{address}?subject=Hi&body=There"),
        ] {
            let parsed = sudomail_core::mailto::parse(&link).expect("a mailto link");
            prop_assert_eq!(parsed.to, vec![address.clone()], "{}", link);
        }
    }

    /// Mail someone sends: whatever bytes arrive, reading a snippet or the headers gives
    /// something or nothing, never a panic (reading's fixed crashes were all parses).
    #[test]
    fn any_bytes_read_as_a_snippet_or_headers(
        raw in proptest::collection::vec(any::<u8>(), 0..1500),
    ) {
        let _ = sudomail_core::mime::snippet(&raw);
        let _ = sudomail_core::mime::headers(&raw);
    }

    /// Plain text into blocks: every link a block shows is the text it covers, in that block,
    /// on character boundaries, and the spans never overlap (a bad range would slice a string
    /// in the middle of a character and panic the reader).
    #[test]
    fn a_plain_texts_links_are_the_text_they_cover(text in "\\PC{0,400}") {
        let mut last_end = 0;
        for block in sudomail_core::rich::from_text(vec![text.clone()]) {
            for span in &block.spans {
                prop_assert!(span.range.start >= last_end, "{:?}", block.text);
                prop_assert!(span.range.end <= block.text.len(), "{:?}", block.text);
                prop_assert!(block.text.is_char_boundary(span.range.start));
                prop_assert!(block.text.is_char_boundary(span.range.end));
                let link = span.link.as_deref().expect("a span in plain text is a link");
                prop_assert_eq!(link, &block.text[span.range.clone()], "{:?}", block.text);
                last_end = span.range.end;
            }
        }
    }
}
