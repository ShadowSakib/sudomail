<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/icon-dark.png" />
    <img src=".github/assets/icon-light.png" alt="Sudomail" width="128" height="128" />
  </picture>

  <h1>Sudomail</h1>

  <p>
    <strong>English</strong> ·
    <a href="docs/readme/README.es.md">Español</a> ·
    <a href="docs/readme/README.de.md">Deutsch</a> ·
    <a href="docs/readme/README.fr.md">Français</a> ·
    <a href="docs/readme/README.pt-BR.md">Português (Brasil)</a> ·
    <a href="docs/readme/README.ru.md">Русский</a> ·
    <a href="docs/readme/README.ja.md">日本語</a> ·
    <a href="docs/readme/README.zh-Hans.md">简体中文</a> ·
    <a href="docs/readme/README.md">More</a>
  </p>

  <p><strong>Blazing fast mail. No bloat.</strong></p>

  <p>
    A native email client for macOS, Windows and Linux, written in Rust and drawn on the GPU with <a href="https://www.gpui.rs">GPUI</a>.<br />
    Every action is one key, your mail stays on your computer, and there is nothing in it you didn’t ask for.
  </p>

  <p>
    <img src="https://img.shields.io/badge/macOS-12%2B-black?style=flat&logo=apple" alt="macOS 12 or newer" />
    <img src="https://img.shields.io/badge/Windows-10%20%C2%B7%2011-0078d4?style=flat" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Linux-Ubuntu%2024.04%2B-e95420?style=flat&logo=linux&logoColor=white" alt="Linux: Ubuntu 24.04 or newer" />
    <img src="https://img.shields.io/badge/Rust-2024-b7410e?style=flat&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/UI-GPUI-35e8c2?style=flat" alt="GPUI" />
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3da639?style=flat" alt="MIT license" /></a>
  </p>

  <p>
    <a href="#download">Download</a> ·
    <a href="#features">Features</a> ·
    <a href="#themes">Themes</a> ·
    <a href="#install">Build</a> ·
    <a href="#keys">Keys</a> ·
    <a href="#privacy">Privacy</a> ·
    <a href="docs/guide.md">Guide</a> ·
    <a href="CONTRIBUTING.md">Contributing</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/showcase-dark.png" />
    <img src=".github/assets/showcase-light.png" alt="Sudomail's window: the sidebar with the split inbox, mailboxes and labels, the thread list, and an open email." width="100%" />
  </picture>
</p>

## Features

- **Fast by nature.** Native Rust drawn on the GPU, no Electron. It opens straight into your mail.
- **One key for everything.** `E` done, `H` snooze, `R` reply, `/` search, and `⌘K` finds any action.
- **Every account in one inbox.** Gmail, Microsoft, IMAP and JMAP, with one search across them all.
- **Split inbox.** Gmail's Primary, Updates, Promotions and Social, each with its own count.
- **Snooze and reminders,** undo send and send later, on every account.
- **Your mail stays on your computer,** encrypted, and works offline.
- **Works with your assistant.** Claude, Cursor or any MCP app, in the accounts you allow.
- **Light and dark,** with emails darkened to match.
- **Speaks your language,** following your system's.

[Everything it does](docs/guide.md#features)

## Themes

Six color sets, each in light and dark, and the list laid out your way: beside the reading pane or across the window, at three densities. All in Settings › Appearance.

## Accounts

| Account | How Sudomail connects |
| --- | --- |
| Gmail, Google Workspace | IMAP and SMTP with an [app password](docs/accounts.md#gmail-and-google-workspace), or the Gmail API with your own OAuth client |
| Outlook.com, Hotmail, Microsoft 365 | IMAP and SMTP, signed in with Microsoft (OAuth, XOAUTH2) with a client ID you register |
| Fastmail, Stalwart, any JMAP server | JMAP, with an API token or the password |
| iCloud, Yahoo, AOL, Zoho, any other | IMAP and SMTP, with the password or an app password |

New mail arrives at once where the server supports it (IMAP IDLE, JMAP push), and only what changed is fetched (CONDSTORE). Passwords and sign-ins stay in your system's keychain. Not supported yet: POP3, and Exchange servers over EWS or ActiveSync. [Connecting your mail](docs/accounts.md) has the details, and [signing in](docs/oauth.md) the two OAuth clients and why everything else needs none.

## Download

Prebuilt Windows builds are on the [Releases page](https://github.com/ShadowSakib/sudomail/releases/latest). Download `sudomail.exe` and run it. It is a single file and needs no installer. The build is not code-signed, so Windows SmartScreen may ask you to confirm the first time.

macOS and Linux build from source, as below.

## Install

Sudomail builds from source. It needs Rust 1.100 or newer, and Node is not involved:

```sh
scripts/gpui-patch.sh sync
cargo run
```

`scripts/gpui-patch.sh sync` downloads GPUI 0.3.0 and applies `patches/gpui.patch`, which the app needs. For a release build:

- **Mac:** `./scripts/bundle-macos.sh` builds and wraps `Sudomail.app` (Xcode 26 or newer). `scripts/build-macos-release.sh` makes the disk image.
- **Windows:** `cargo build --release` and `windows/installer.iss` (Inno Setup) makes `Sudomail-Setup.exe`.
- **Linux:** `scripts/bundle-linux.sh` makes the `.deb`, `.rpm`, tarball and AppImage.

[Developing Sudomail](docs/development.md) has the platform requirements and every packaging step. Release signing keys, update feeds and package repositories are described in [docs/releasing.md](docs/releasing.md); they belong to whoever distributes a build.

## Keys

| Key | Action |
| --- | --- |
| `J` / `K` | Next / previous thread |
| `E` | Mark done |
| `H` | Snooze |
| `R` / `C` | Reply / new message |
| `/` | Search |
| `⌘K` | Any action, by typing |
| `?` | Every shortcut |

Every key can be changed in **Settings › Shortcuts**. The full list is in [docs/keys.md](docs/keys.md).

## Privacy

- **No Sudomail server.** Sudomail talks straight to your mail servers.
- **Encrypted at rest,** with sign-ins and the key in the Keychain (Credential Manager on Windows, the login keyring on Linux).
- **Locked-down email:** no scripts, nothing remote but images, and in the reader, images only when you ask.
- **Assistants only when you say so.** Off by default and local only; mail an assistant reads goes to its provider.
- **Anonymous usage counts only,** and only in builds made with `SUDOMAIL_POSTHOG_KEY` set: how many computers open Sudomail each day, with the app and system version. Nothing about you or your mail. Turn it off in **Settings › Privacy & Security**; [`src/usage.rs`](src/usage.rs) is all of the code. A build of your own sends nothing.

[Privacy and security](docs/privacy.md) has every detail, the telemetry event included.

## Documentation

- [Using Sudomail](docs/guide.md): reading, organising, snooze, blocking, writing
- [Keyboard shortcuts](docs/keys.md)
- [Connecting your mail](docs/accounts.md)
- [Privacy and security](docs/privacy.md)
- [Assistants (MCP)](docs/assistants.md)
- [Developing Sudomail](docs/development.md) and [testing](docs/testing.md)

## Contributing

Bug fixes are welcome; for anything bigger, start a discussion first. [CONTRIBUTING.md](CONTRIBUTING.md) has how to run it and what a good change looks like, and [Translations](CONTRIBUTING.md#translations) how to help translate. Found a security problem? Report it privately: see [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE). Sudomail is a rebranded fork of [Nimbra](https://github.com/nimbra-mail/desktop), which is MIT licensed; the original copyright notice is kept and the changes are described in [NOTICE.md](NOTICE.md).
