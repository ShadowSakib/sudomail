# Signing in: OAuth clients, app passwords and certificates

Sudomail reaches mail two ways. A password or app password needs no setup at all: the servers
are known for the big providers, found from DNS for the rest, and the password is kept in the
operating system's keychain (Credential Manager on Windows, the Keychain on macOS, the Secret
Service on Linux). OAuth sign-in needs a client registered by whoever builds the app, because
Google and Microsoft will only sign an app in that they know. This page says exactly what to
register and where to put it.

| Provider | Way in | What it needs |
| --- | --- | --- |
| Gmail, Google Workspace | App password over IMAP/SMTP, or Google sign-in | Nothing, or a Google OAuth client |
| Outlook.com, Hotmail, Live, Microsoft 365 | Microsoft sign-in; IMAP/SMTP with XOAUTH2 | A Microsoft Entra app (client ID) |
| Yahoo, AOL | App password over IMAP/SMTP | Nothing |
| iCloud | App-specific password over IMAP/SMTP | Nothing |
| Fastmail, any JMAP server | JMAP token, or IMAP with a password | Nothing |
| Any other mail | IMAP/SMTP with the password or app password | Nothing |

## Where the app reads a client from

In this order, the first that has the value wins:

1. The environment variable (`SUDOMAIL_GOOGLE_CLIENT_ID`, `SUDOMAIL_GOOGLE_CLIENT_SECRET`,
   `SUDOMAIL_MICROSOFT_CLIENT_ID`).
2. `oauth.env` in the app's data folder: `%APPDATA%\Sudomail\oauth.env` on Windows,
   `~/Library/Application Support/Sudomail/oauth.env` on macOS,
   `$XDG_DATA_HOME/sudomail/oauth.env` (usually `~/.local/share/sudomail/oauth.env`) on Linux.
3. `~/.config/sudomail/oauth.env` (on Windows, `%USERPROFILE%\.config\sudomail\oauth.env`).
4. A value the build was made with (`SUDOMAIL_BUILTIN_*`, a release build only; a normal
   `cargo run` has none).

The file is lines of `NAME=value`; blank lines and `#` comments are ignored, and quotes around
the value are optional. There is an example at [`oauth.env.example`](oauth.env.example).

Never commit a filled-in `oauth.env`. The clients are public in the sense that anyone can read
them out of a shipped app, but a secret in a repository is still a secret in a repository, and
Google will tell you to rotate it.

## Google

1. Open <https://console.cloud.google.com>, make a project, and choose it.
2. **APIs & Services › Library**: enable **Gmail API**. Enable **People API** too if you want
   your Google profile photo to appear on the account.
3. **APIs & Services › OAuth consent screen**: choose **External**, give it a name, and add
   your own address under **Test users**. The consent screen may stay in **Testing** while you
   are the only user.
4. **APIs & Services › Credentials › Create credentials › OAuth client ID**, type
   **Desktop app**. Copy the client ID and the client secret.
5. Put them in `oauth.env`:

   ```
   SUDOMAIL_GOOGLE_CLIENT_ID=1234567890-abc.apps.googleusercontent.com
   SUDOMAIL_GOOGLE_CLIENT_SECRET=GOCSPX-...
   ```

6. Start Sudomail and choose **Google**. The page opens in your browser and comes back to a
   local listener; no port has to be registered for a Desktop app.

The sign-in asks for `gmail.modify` and `userinfo.profile` only. A client in **Testing** mode
is limited to 100 accounts and expires refresh tokens after **seven days**, so it asks you to
sign in again weekly. Publishing the app lifts both, but `gmail.modify` is a restricted scope,
so publishing takes Google's verification and a yearly CASA assessment. For a single person
the app password route is usually less work.

## Microsoft

Outlook.com, Hotmail, Live and Microsoft 365 no longer accept a password over IMAP, so this is
the only way in for them; it is free and takes a few minutes.

1. Open <https://portal.azure.com> and go to **Microsoft Entra ID › App registrations › New
   registration**.
2. Name it, and under **Supported account types** choose **Accounts in any organizational
   directory and personal Microsoft accounts** (the app signs in to both).
3. **Authentication › Add a platform › Mobile and desktop applications**, and tick
   `http://localhost`. (Microsoft accepts any port on that loopback address; the app picks
   one.)
4. Leave **Allow public client flows** alone: the app is a public client that uses PKCE and a
   loopback redirect, so it needs no secret.
5. Copy the **Application (client) ID** (a GUID) from the Overview page:

   ```
   SUDOMAIL_MICROSOFT_CLIENT_ID=11111111-2222-3333-4444-555555555555
   ```

6. **API permissions**: the sign-in asks for
   `https://outlook.office.com/IMAP.AccessAsUser.All`,
   `https://outlook.office.com/SMTP.Send`, `offline_access`, `openid`, `email`, `profile`
   and `https://graph.microsoft.com/User.Read` (the account's photo). Personal accounts
   consent to these at sign-in; a work account's tenant may need an admin to grant them.

A personal-account app works without verification; people outside your tenant see an
"unverified app" notice until a verified publisher is added. That notice is Microsoft's, not an
error.

## Yahoo, AOL, iCloud and the rest

- **Yahoo and AOL** take only an app password. Make one in the account's security settings
  (Yahoo: Account Security › Generate app password), and type it as the password.
  `imap.mail.yahoo.com:993` and `smtp.mail.yahoo.com:465` are built in, as AOL's are.
- **iCloud** takes an app-specific password from <https://account.apple.com> (Sign-In and
  Security › App-Specific Passwords).
- **Any other server**: type the address and password, and the servers if they are not found
  from DNS (SRV records, `.well-known`, or the mail's MX records, which also recognise a domain
  hosted at Google, Microsoft or Zoho).
- **JMAP** (Fastmail, Stalwart) uses a token or an API key in the same field.

## Certificates

There is nothing to install and no per-provider certificate file. Every TLS connection is
checked against the host name it asked for, using two stores together: Mozilla's roots,
compiled into the app, and the operating system's own trust store (Windows Certificate Store,
the macOS Keychain, the Linux CA bundle). A corporate proxy or antivirus that inspects TLS
works once its CA is trusted by the operating system. Certificate checking cannot be turned
off.

A server on this computer with a self-signed certificate (Proton Mail Bridge and the like) is
the one exception: its sign-in offers the certificate's SHA-256 fingerprint to trust, and that
trust is honoured only while the host is local. Nothing else is trusted that way.

## Checking that a client was picked up

With the file in place, start the app and add an account:

- **Google** with a client opens Google's page; without one it opens the Gmail app-password
  form instead.
- **Microsoft** with a client shows its card in Add account and opens Microsoft's page;
  without one the card is not offered at all, since there is nothing to sign in to.

If a value is wrong, the app says what failed. A client ID that is not a GUID is refused for
Microsoft; a Google client whose secret is missing is not used.

Release builds can bake these in with `SUDOMAIL_BUILTIN_GOOGLE_CLIENT_ID`,
`SUDOMAIL_BUILTIN_GOOGLE_CLIENT_SECRET` and `SUDOMAIL_BUILTIN_MICROSOFT_CLIENT_ID`
(`scripts/bundle-macos.sh`, `scripts/bundle-linux.sh`); the `.github/workflows` files do not,
so a build made there asks for its own.
