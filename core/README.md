# sudomail-core

Sudomail's mail engine, without any UI: providers (Gmail, Microsoft, IMAP and SMTP),
MIME, discovery, the encrypted store, sending, contacts, signatures and preferences.

It is vendored here so Sudomail builds from one checkout. The desktop app depends on it
as `sudomail-core = { path = "core/crates/sudomail-core" }`, and the same workspace
patches `imap-proto` from `vendor/imap-proto`.

## Where it comes from

This is a rebranded fork of [Nimbra's mail engine](https://github.com/nimbra-mail/core),
version 0.1.69, which is MIT licensed. The original copyright notice is kept in
[LICENSE](LICENSE) and the adaptation is described in [NOTICE.md](../NOTICE.md).

## Working on it

```sh
cd core
cargo test -p sudomail-core
```

The live IMAP/SMTP tests need local Dovecot and Mailpit servers; their setup is in the
upstream engine's `docs/testing.md`.
