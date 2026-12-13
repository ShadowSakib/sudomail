# Testing Sudomail

```sh
cargo test
```

runs every unit test. They use sample data and `example.com` addresses, and never touch the network or a real
mailbox. `i18n::tests` checks every language against English (`locales/`): the same messages and `{ $variables }`,
each drawn without an error on macOS, Windows and Linux, and every `t!` key in the code present in English.

## Live tests

The IMAP and SMTP code is in `core/crates/sudomail-core` now, with its live tests against
local Dovecot and Mailpit servers; the upstream engine's `docs/testing.md` has the setup.
