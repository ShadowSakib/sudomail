//! Updates on Windows (see `update.rs` for the checks every system shares).
//!
//! The release build reads the Windows release's feed: the newest version, its installer
//! (`Sudomail-Setup-<version>.exe` on Sudomail's GitHub releases), the installer's SHA-256, and
//! Sudomail's Ed25519 signature of that version and checksum. The installer is not signed by
//! Microsoft yet, so the signature is what says it is Sudomail's: the key that makes it is
//! kept only as a GitHub secret, and the one that checks it is built in from
//! `SUDOMAIL_UPDATE_KEY` (`src/update.rs`); a build without one takes no update. An
//! installer that fails either check is never kept, and never run.
//!
//! A checked installer waits in `%LOCALAPPDATA%\Sudomail\Cache\update`, with the version it
//! is. Once Sudomail quits it runs there quietly (`/VERYSILENT`), replacing sudomail.exe, and
//! opens the new Sudomail when the person asked for a restart (`/RELAUNCH=1`, see
//! `windows/installer.iss`). Sudomail downloads it itself, so it carries no mark of the web
//! and Windows does not stop it as a file from a browser.

use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, anyhow, bail};

use super::{Manifest, Reporter, download, newer, work_dir};

/// The checked installer, and the file with its version, in the update folder.
const INSTALLER: &str = "Sudomail-Setup.exe";
const VERSION: &str = "version";

/// The installer's own uninstaller, next to sudomail.exe only in a copy it installed.
const UNINSTALLER: &str = "unins000.exe";

/// What the release signs: the version and the installer's checksum, so a genuine
/// installer can't be passed off as another version (an older one as the newest).
fn signed_text(version: &str, sha256: &str) -> String {
    format!(
        "sudomail-windows-update\nversion={version}\nsha256={}\n",
        sha256.to_ascii_lowercase()
    )
}

/// Whether `signature` (base64) is `key`'s signature of this version and checksum. Tests sign
/// with keys of their own; a build checks with `signed_by_the_build`.
#[cfg(test)]
fn signed_by_sudomail(key: &[u8; 32], version: &str, sha256: &str, signature: &str) -> bool {
    super::signed_with(key, &signed_text(version, sha256), signature)
}

/// The installed sudomail.exe this process runs from: only a copy the installer put there
/// updates itself (not one run from a build folder or a download).
pub fn bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    exe.parent()?.join(UNINSTALLER).is_file().then_some(exe)
}

/// The version waiting in the update folder, if one is and it is newer than this one. One
/// that is not (it has been installed) is cleared away.
pub fn staged() -> Option<String> {
    let work = work_dir()?;
    let version = std::fs::read_to_string(work.join(VERSION)).ok()?;
    let version = version.trim();
    if newer(version, env!("CARGO_PKG_VERSION")) && work.join(INSTALLER).is_file() {
        return Some(version.to_string());
    }
    let _ = std::fs::remove_dir_all(&work);
    None
}

/// Downloads the installer into `work` and keeps it only if it is the one Sudomail released
/// for this version.
pub(super) fn fetch_and_unpack(
    agent: &ureq::Agent,
    manifest: &Manifest,
    work: &Path,
    reporter: &Reporter,
) -> Result<()> {
    if manifest.signature.is_empty() {
        bail!("{}", t!("system-update-error-not-signed"));
    }
    let bytes = download(agent, manifest, reporter)?;
    if !super::signed_by_the_build(
        &signed_text(&manifest.version, &manifest.sha256),
        &manifest.signature,
    ) {
        bail!("{}", t!("system-update-error-not-signed"));
    }
    std::fs::write(work.join(INSTALLER), &bytes)
        .with_context(|| t!("system-update-error-saving"))?;
    // Last, so a half-saved update is never taken for a ready one.
    std::fs::write(work.join(VERSION), &manifest.version)
        .with_context(|| t!("system-update-error-saving"))?;
    Ok(())
}

/// Runs the waiting installer, which replaces sudomail.exe once this process has quit (it
/// closes what is left of it), and opens the new Sudomail again if `relaunch`. Does nothing
/// when no update is waiting.
pub fn install_on_quit(relaunch: bool) {
    if staged().is_none() {
        return;
    }
    let Some(installer) = work_dir().map(|work| work.join(INSTALLER)) else {
        return;
    };
    let _ = run_installer(&installer, relaunch);
}

fn run_installer(installer: &Path, relaunch: bool) -> Result<()> {
    // Its own process, not tied to this one or its console: it outlives Sudomail.
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    let mut command = Command::new(installer);
    command
        .args([
            "/VERYSILENT",
            "/SUPPRESSMSGBOXES",
            "/NORESTART",
            "/CLOSEAPPLICATIONS",
        ])
        .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if relaunch {
        command.arg("/RELAUNCH=1");
    }
    command
        .spawn()
        .map(drop)
        .map_err(|e| anyhow!("starting the installer: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use ed25519_dalek::{Signer as _, SigningKey};

    const SHA: &str = "d0d8030a50fa031a48be09b83a7d431be96e9d6581c54e85a04cc4da604fc81a";

    fn sign(key: &SigningKey, version: &str, sha: &str) -> String {
        let signature = key.sign(signed_text(version, sha).as_bytes());
        base64::engine::general_purpose::STANDARD.encode(signature.to_bytes())
    }

    #[test]
    fn only_sudomails_signature_for_this_version_and_file_is_taken() {
        let ours = SigningKey::from_bytes(&[7; 32]);
        let public = ours.verifying_key().to_bytes();
        let good = sign(&ours, "0.1.27", SHA);
        assert!(signed_by_sudomail(&public, "0.1.27", SHA, &good));
        // The same signature for another version, or another file.
        assert!(!signed_by_sudomail(&public, "0.1.28", SHA, &good));
        let other_file = SHA.replace('d', "e");
        assert!(!signed_by_sudomail(&public, "0.1.27", &other_file, &good));
        // Someone else's key.
        let theirs = SigningKey::from_bytes(&[9; 32]);
        assert!(!signed_by_sudomail(
            &public,
            "0.1.27",
            SHA,
            &sign(&theirs, "0.1.27", SHA)
        ));
        // Not a signature at all.
        assert!(!signed_by_sudomail(&public, "0.1.27", SHA, ""));
        assert!(!signed_by_sudomail(&public, "0.1.27", SHA, "not base64!"));
    }

    #[test]
    fn the_checksum_is_signed_in_lowercase() {
        assert_eq!(
            signed_text("0.1.27", &SHA.to_ascii_uppercase()),
            signed_text("0.1.27", SHA)
        );
    }

    #[test]
    fn a_release_signature_checks_as_openssl_makes_it() {
        // `openssl pkeyutl -sign -rawin`, as the release workflow signs (`linux.yml`'s Linux
        // tarball the same), with a key of the test's own: the build's own key comes from
        // `SUDOMAIL_UPDATE_KEY`, and a test has no private half for one.
        use super::super::key_from_hex;
        let key = key_from_hex("8c07ce80139d5f98c0ffa8de495578c2e5b7db66ba6ecfc95ec57b29d6ab18b3")
            .expect("64 hex digits");
        let release = "XHvBvCBETi41OOS48/NWmLthZZoJYr+ULLXJbJWGYk0jOpPNTcL7qirWWaWGG95uwn5iLPx+VVcV89yrLc6pDQ==";
        assert!(signed_by_sudomail(&key, "0.0.0", SHA, release));
        assert!(!signed_by_sudomail(&key, "0.0.1", SHA, release));
    }
}
