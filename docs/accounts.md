# Connecting your mail

Sudomail works with Gmail and Google Workspace, Outlook.com and Microsoft 365, Fastmail and any JMAP server, and any IMAP account. Add one from the welcome screen, or later from **Settings › Accounts**.

- [Gmail and Google Workspace](#gmail-and-google-workspace)
- [Outlook.com, Hotmail and Microsoft 365](#outlookcom-hotmail-and-microsoft-365)
- [Yahoo, AOL, iCloud and any other mail](#yahoo-aol-icloud-and-any-other-mail)
- [Certificates](#certificates)
- [Several accounts](#several-accounts)

## Gmail and Google Workspace

Two ways in, and the first needs nothing set up:

- **An app password**, over IMAP and SMTP. Turn on 2-Step Verification, then make one at [myaccount.google.com/apppasswords](https://myaccount.google.com/apppasswords). Works and school accounts, Advanced Protection accounts and keys-only accounts cannot make one.
- **Google sign-in**, in the browser, with an OAuth client you register (a Desktop app in a Cloud project). The steps are in [Signing in](oauth.md#google). Put its two values where the app reads them: `%APPDATA%\Sudomail\oauth.env` on Windows, `~/Library/Application Support/Sudomail/oauth.env` on macOS, `~/.local/share/sudomail/oauth.env` on Linux (or the environment).

  ```
  SUDOMAIL_GOOGLE_CLIENT_ID=...
  SUDOMAIL_GOOGLE_CLIENT_SECRET=...
  ```

  Without a client the **Google** card opens the app-password form instead. With one it opens Google's page.

Google's consent screen in Testing mode is capped at 100 accounts and expires its refresh tokens after seven days, so a client that stays in Testing asks you to sign in again every week. Publishing it lifts both, and because `gmail.modify` is a restricted scope that takes Google's verification (and a yearly CASA assessment). The app password route avoids all of that.

Sudomail asks for the `gmail.modify` scope only. It covers reading, archiving, labelling and sending; it does not allow permanent deletion (the first permanent delete in Trash asks Google for that permission, and every one asks for confirmation). Sudomail sends only when you press Send. Signing in again takes only that same Google account: another one picked in the browser is refused before anything is saved.

Your Google profile photo comes from the People API (turn it on in your Cloud project), which tells your own photo from the letter Google draws.

### Account pictures

Each account shows a picture in the sidebar, the composer's From and Settings: the one you chose, else your provider's profile photo (Google's, or Microsoft's for Outlook and Microsoft 365), else the photo on your own card in Apple Contacts when it lists the account's address and [Apple Contacts](#apple-contacts) is on (read on this Mac; Gravatar is then not asked), else the Gravatar of your address while **Gravatar** is on in **Settings › Appearance › Profile Pictures**, else your initial. Click an account's picture in **Settings › Accounts** to choose one of your own: a PNG, JPEG, GIF or WebP of at most 1 MB for that account, kept encrypted on this Mac, sent nowhere, and kept when you clear the mail kept on this Mac. Hovering a chosen picture shows an × in place of the provider's badge, which removes it and shows the provider's again. A Microsoft account signed in before Sudomail asked for your profile shows its photo once you sign in to it again: **Sign in again** in its row opens Microsoft in your browser, from the main window.

Your own mail wears your account's picture: in Sent, Drafts and anything waiting to be sent, and on your own messages in a conversation. Mail that arrives with your address in its From shows it only when it passed DMARC, so a forged message from "you" never looks like yours. This uses what is already on this Mac: nothing is asked of the network for it.

## Outlook.com, Hotmail and Microsoft 365

Microsoft no longer takes an account's password over IMAP, so these sign in with Microsoft in the browser (the **Microsoft** card in Add account), and IMAP and SMTP then use the token (XOAUTH2). That needs an app registered in Microsoft Entra (free, a few minutes) whose Application (client) ID goes in `SUDOMAIL_MICROSOFT_CLIENT_ID`, in the environment or `oauth.env`; [Signing in](oauth.md#microsoft) has the exact steps and redirect URI. Without one, the **Microsoft** card is not offered (there would be nothing to sign in to), and Gmail falls back to its app-password form. The refresh token is kept in the keychain; **Sign in again** renews it.

## Yahoo, AOL, iCloud and any other mail

**Add account** takes any address with a password (Zoho, iCloud, Fastmail, Yahoo, AOL, a company's own server). Yahoo, AOL and iCloud want an app password (or app-specific password), never the account's own; when theirs is turned down, Sudomail says so, and its **How?** link opens [the steps for each provider](https://sudomail.app/help/app-passwords). Sudomail finds the servers from the address (or you type them), checks that both take the password, and keeps the password in the keychain. Yahoo's, AOL's, iCloud's, Gmail's, Outlook's and the larger hosts' servers are built in, so a password is all those need; a custom domain is found from its SRV and `.well-known` records and its mail (MX) records, which also recognise one hosted at Google, Microsoft or Zoho.

Fastmail, and any server with JMAP (Stalwart and others), has its own card. Fastmail takes the address and an API token in place of the password ([Fastmail's page for one](https://app.fastmail.com/settings/security/tokens); give it Mail, and Email submission to send). Other servers take your password, or an app password or API key where the server makes them, all in the one field. Sudomail finds the JMAP session from the address: Fastmail's for its domains and for a domain whose mail Fastmail runs, else where the domain's `_jmap._tcp` record points, the domain's own `.well-known/jmap`, or its `mail.` server. It checks that the token or password can read and send as that address, and keeps it in the keychain. Under the form, **Use IMAP instead** (**Use a password instead** for Fastmail) adds the account over IMAP. An address with JMAP typed under **Another address** with no password goes to the same form; with a password it is added over IMAP, as before. When a token is revoked or a password changes, **Sign in again**, or **New token** in Settings › Accounts, asks for whichever the account uses.

Such an account's folders are its labels and archiving moves to its Archive folder. New mail arrives at once where the server can say so (IMAP IDLE), and only what changed is asked for (CONDSTORE).

An IMAP account signed in with a password can switch to JMAP when its server offers it. Open the account in **Settings › Accounts** (its pencil) and select **Check for JMAP** in Sign-in: Sudomail asks the server only then, never on its own. If the server has JMAP, select **Switch to JMAP** to open the sign-in form; otherwise the row says so, and you can check again. Finish queued work, scheduled sends and snoozes first. Sign in to switch: the account keeps its place, aliases and signatures, the IMAP sign-in and the mail kept for it are removed from this device, and Sudomail downloads the mail again. If you use Assistants, grant access again for the switched account.

## Certificates

Nothing is installed by hand. Every connection checks its certificate against the host it asked for, using Mozilla's roots compiled into the app and the operating system's own store (the Windows certificate store, the Keychain, the Linux CA bundle), so a public certificate works as it is and a corporate or antivirus TLS proxy works once its CA is in the system store. There is no switch to turn checking off. A local server with a self-signed certificate (Proton Mail Bridge, say) is the one exception: Sudomail offers its SHA-256 fingerprint to trust in the account's sign-in, and only while the host is on this computer.

## Apple Contacts

**Settings › Privacy & Security › Apple Contacts** is off until you turn it on. Turning it on asks macOS for permission to read your contacts, the first time only. While it is on, Sudomail uses their names, addresses and photos to suggest people as you write, to find them in search, and to show their photo on mail that passed DMARC; the photo on your own card becomes an account's picture when its provider has none. Contacts are read on this Mac and never sent anywhere; Sudomail never syncs contacts from Google, Microsoft or any other server. They are read again moments after Contacts changes, and when Sudomail comes to the front (every 15 minutes at most).

The row says how many contacts are kept, or what is wrong in a full sentence: if macOS was told no, **Open System Settings** goes to Privacy & Security › Contacts to allow it; if they could not be read, **Try Again** reads them again. What Sudomail keeps from your contacts is encrypted like your mail, and deleted when you turn the switch off, when you take the permission away in System Settings, when you choose **Clear mail kept on this Mac** in Privacy & Security, and when you sign out of your last account (the last two also turn the switch off).

## Several accounts

Switch from the Accounts list in the sidebar. Each account has its own sign-in in the keychain and its own encrypted store and key; Sign out removes only that account. Signing out of, or removing, a Google account also ends Sudomail's access at Google, so Sudomail leaves the Third-party apps list in your Google Account (on every Mac where that Google account is in Sudomail, which then asks to sign in again). With several accounts, **Settings › Composing › Send new messages from** picks the account a new message is written from on All inboxes and from links in other apps (the first account until you pick one); its profile is at the bottom of the sidebar. In a single account, a new message is from that account's own address. Drag an account by its handle in Settings › Accounts to change the order the sidebar and From list them in.

With two or more accounts the sidebar adds **All inboxes**: every account's inbox merged, newest first, loading further as you scroll. Every account is checked for new mail and notifies, snoozes and scheduled sends run for all of them, and the Dock badge counts them all. In All inboxes, actions and replies go to the message's own account; labels stay per account.
