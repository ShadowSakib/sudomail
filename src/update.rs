//! Sudomail's own updates. A release build checks `sudomail.app/releases/latest.json` a minute
//! after it opens and then every few hours. When there is a newer version it downloads the
//! disk image, checks it, and keeps the new Sudomail.app ready in its caches; the sidebar then
//! offers a restart, and the new app takes the old one's place when Sudomail quits.
//!
//! Nothing in the manifest is trusted on its own. The disk image must match its SHA-256,
//! and the app in it must carry Sudomail's Developer ID signature (this team's, not any
//! developer's), pass Gatekeeper's notarization check, and be the version the manifest
//! names. Only then is it kept.
//!
//! On Windows (`update_windows.rs`) the feed and the download are the Windows release's:
//! its installer, which must match its SHA-256 and carry Sudomail's own Ed25519 signature
//! for that version, then runs quietly once Sudomail quits.
//!
//! On Linux (`update_linux.rs`) the system installs the .deb's and the .rpm's updates from
//! Sudomail's repositories: the check only finds the newer version, and once it is asked to,
//! PackageKit installs it. The tarball's Sudomail updates itself, as on Windows: its feed and
//! download are the Linux release's tarball for this machine, which must match its SHA-256
//! and carry Sudomail's Ed25519 signature for that version and machine.
//!
//! The Intel Macs' build reads its own feed, `latest-intel.json` on the newest release,
//! whose disk image is the Intel one; under Rosetta it reads the main feed instead.
//!
//! A build without `SUDOMAIL_UPDATE_FEED` (any build that isn't a release) never updates.
//! Settings › General › Update automatically turns the checks off.

use std::io::Read;
use std::path::{Path, PathBuf};
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use sha2::{Digest, Sha256};

/// Where release builds read the newest version from (set by `scripts/bundle-macos.sh`, and
/// on Windows by the release build in `.github/workflows/windows.yml`).
const FEED: Option<&str> = option_env!("SUDOMAIL_UPDATE_FEED");
/// Only downloads from Sudomail's own GitHub releases are fetched.
const DOWNLOADS: &str = "https://github.com/sudomail-mail/desktop/releases/download/";
/// The Apple team that signs Sudomail's releases, set with `SUDOMAIL_APPLE_TEAM` when
/// building one. A build without it (any build that isn't a release) accepts no update.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
const TEAM: Option<&str> = option_env!("SUDOMAIL_APPLE_TEAM");

/// The signature an update must carry: Apple's Developer ID chain, this team's leaf.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn requirement() -> String {
    format!(
        "anchor apple generic and certificate leaf[subject.OU] = \"{}\"",
        TEAM.unwrap_or_default()
    )
}
/// A download (disk image, installer or tarball) bigger than this is not Sudomail.
const MAX_DOWNLOAD: u64 = 300 * 1024 * 1024;

/// The Intel Macs' own feed, among the newest release's files: the main feed's disk image
/// is for Apple silicon only, and the Intel build is its own (`Sudomail-Intel-<version>.dmg`).
#[cfg(target_os = "macos")]
const INTEL_FEED: &str =
    "https://github.com/sudomail-mail/desktop/releases/latest/download/latest-intel.json";

/// The feed for this Mac: the Intel build reads its own, except under Rosetta. On an Apple
/// silicon Mac (moved there with Migration Assistant, say) it moves to the main build.
#[cfg(target_os = "macos")]
fn mac_feed(feed: String) -> String {
    if cfg!(target_arch = "x86_64") && !translated() {
        INTEL_FEED.to_string()
    } else {
        feed
    }
}

/// Whether this process runs under Rosetta.
#[cfg(target_os = "macos")]
fn translated() -> bool {
    let mut value: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    // SAFETY: a NUL-terminated name, and a buffer of an int with its size.
    let found = unsafe {
        libc::sysctlbyname(
            c"sysctl.proc_translated".as_ptr(),
            (&raw mut value).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    found == 0 && value == 1
}

/// Where each version's release notes are: a page of its own, named by the version.
const RELEASE_NOTES: &str = "https://sudomail.app/release-notes/";

/// The page of `version`'s release notes on the website (its number, without a "v").
pub fn release_notes(version: &str) -> String {
    format!("{RELEASE_NOTES}{}", version.trim_start_matches('v'))
}

/// Whether `current` runs for the first time after an update from `last_run`, the version
/// that ran before. Versions before this was kept left none: then it is an update when
/// Sudomail was in use already (`used_before`), and a new install when it was not.
pub fn first_run_after_update(last_run: &str, current: &str, used_before: bool) -> bool {
    if last_run.is_empty() {
        used_before
    } else {
        newer(current, last_run)
    }
}

/// First check, a moment after launch; then this often.
pub const FIRST: Duration = Duration::from_secs(60);
pub const EVERY: Duration = Duration::from_secs(6 * 60 * 60);

/// The newest release, as the website serves it.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Manifest {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub notes: String,
    /// Windows and the Linux tarball: Sudomail's Ed25519 signature of the version and
    /// checksum (base64). The Mac's feed has none; its download is checked by its Developer
    /// ID signature.
    #[serde(default)]
    pub signature: String,
}

/// How far a new version has got on its way in, for the window to show meanwhile.
#[derive(Debug, Clone, PartialEq)]
pub struct Progress {
    pub version: String,
    pub stage: Stage,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stage {
    /// Asked for, and the feed is being read: nothing known yet. `check` never reports
    /// this one; the app shows it as the check starts.
    Checking,
    /// Bytes of the disk image so far, and all of them when the server says.
    Downloading { done: u64, total: Option<u64> },
    /// Downloaded: its checksum, signature and notarization are being checked.
    Verifying,
    /// Checked and waiting: it is installed when Sudomail restarts. `check` never reports
    /// this one; the app shows it once `check` says the version is ready.
    Ready,
    /// Linux: there is a newer version, and the system installs it once asked to (the
    /// card's Update). `check` never reports this one either.
    Available,
    /// Asked for, and there is nothing newer: the version is the one running. `check`
    /// never reports this one either.
    Current,
}

impl Progress {
    /// From 0 to 1; `None` while the size is not known.
    pub fn fraction(&self) -> Option<f32> {
        match self.stage {
            Stage::Downloading { done, total } => total
                .filter(|t| *t > 0)
                .map(|t| (done as f64 / t as f64).clamp(0., 1.) as f32),
            Stage::Verifying | Stage::Ready | Stage::Available | Stage::Current => Some(1.),
            Stage::Checking => None,
        }
    }
}

/// Where `check` says how far it has got, read from the main thread while it works.
pub type Reporter = Arc<Mutex<Option<Progress>>>;

fn report(reporter: &Reporter, progress: Option<Progress>) {
    if let Ok(mut slot) = reporter.lock() {
        *slot = progress;
    }
}

/// Whether this build can update itself at all.
pub fn enabled() -> bool {
    FEED.is_some() && bundle().is_some()
}

/// What a check found.
#[derive(Debug, Clone, PartialEq)]
pub enum Found {
    /// Nothing newer.
    Current,
    /// A newer version, downloaded and checked: it opens with a restart.
    Ready(String),
    /// Linux: a newer version the system can install, once asked to (`install`).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    Available(String),
}

/// The installed Sudomail.app this process runs from.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
    // …/Sudomail.app/Contents/MacOS/sudomail
    let app = exe.parent()?.parent()?.parent()?.to_path_buf();
    (app.extension().is_some_and(|e| e == "app")).then_some(app)
}

/// Where a downloaded update waits: `~/Library/Caches/Sudomail/update` (on Linux,
/// `~/.cache/sudomail/update`).
fn work_dir() -> Option<PathBuf> {
    crate::folders::cache().map(|dir| dir.join("update"))
}

/// The new app, once it is downloaded and checked.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn staged_app() -> Option<PathBuf> {
    Some(work_dir()?.join("Sudomail.app"))
}

/// The version waiting in the caches, if one is (and it is newer than this one).
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn staged() -> Option<String> {
    let app = staged_app()?;
    let version = version_of(&app)?;
    newer(&version, env!("CARGO_PKG_VERSION")).then_some(version)
}

/// Whether `a` is a newer `x.y.z` than `b`.
pub fn newer(a: &str, b: &str) -> bool {
    let parse = |v: &str| -> Option<(u64, u64, u64)> {
        let mut parts = v.trim().split('.').map(|p| p.parse::<u64>().ok());
        Some((parts.next()??, parts.next()??, parts.next()??))
    };
    matches!((parse(a), parse(b)), (Some(a), Some(b)) if a > b)
}

/// Checks the manifest only what the app expects, from where it expects it.
fn checked(manifest: Manifest) -> Result<Manifest> {
    let numbers = manifest.version.split('.').count() == 3
        && manifest
            .version
            .split('.')
            .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()));
    if !numbers {
        bail!("{}", t!("system-update-error-bad-version"));
    }
    let ours = manifest.url.starts_with(DOWNLOADS);
    if !ours || manifest.url.contains("..") {
        bail!("{}", t!("system-update-error-not-ours"));
    }
    if manifest.sha256.len() != 64 || !manifest.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        bail!("{}", t!("system-update-error-no-checksum"));
    }
    Ok(manifest)
}

/// Looks for a newer version and, if there is one, gets it ready (on Linux, says it is
/// there). Blocking: run off the main thread. While it downloads and checks one, it says how
/// far it has got in `reporter` (empty again when it returns).
pub fn check(reporter: &Reporter) -> Result<Found> {
    if cfg!(not(any(
        target_os = "macos",
        target_os = "windows",
        target_os = "linux"
    ))) {
        return Ok(Found::Current);
    }
    let result = check_reporting(reporter);
    report(reporter, None);
    result
}

fn check_reporting(reporter: &Reporter) -> Result<Found> {
    let asked = std::env::var("SUDOMAIL_UPDATE_FEED").ok();
    let built_in = FEED;
    if asked.is_none() && built_in.is_none() {
        bail!("{}", t!("system-update-error-not-here"));
    }
    let install = bundle().ok_or_else(|| anyhow!("{}", t!("system-update-error-not-bundle")))?;
    // Asked for (to try a feed), or the build's own: on Linux the tarball reads its own.
    let built_in = built_in.map(str::to_string);
    #[cfg(target_os = "linux")]
    let built_in = built_in.map(|feed| linux::feed(&feed, &install));
    #[cfg(target_os = "macos")]
    let built_in = built_in.map(mac_feed);
    let feed = asked
        .or(built_in)
        .ok_or_else(|| anyhow!("{}", t!("system-update-error-not-here")))?;
    // The engine's TLS: behind antivirus or a work network that looks inside HTTPS, the
    // certificate it shows is taken when the system trusts its root, as the engine's are.
    let agent = ureq::AgentBuilder::new()
        .tls_config(sudomail_core::tls::https_config())
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(600))
        .build();
    let manifest: Manifest = agent
        .get(&feed)
        .call()
        .with_context(|| t!("system-update-error-asking"))?
        .into_json()
        .with_context(|| t!("system-update-error-reading"))?;
    let manifest = checked(manifest)?;
    if !newer(&manifest.version, env!("CARGO_PKG_VERSION")) {
        return Ok(Found::Current);
    }
    if staged().as_deref() == Some(manifest.version.as_str()) {
        return Ok(Found::Ready(manifest.version));
    }
    get_ready(&agent, manifest, &install, reporter)
}

/// Linux: the system installs the .deb's and the .rpm's, once asked to; the tarball's
/// Sudomail gets it ready itself.
#[cfg(target_os = "linux")]
fn get_ready(
    agent: &ureq::Agent,
    manifest: Manifest,
    install: &Path,
    reporter: &Reporter,
) -> Result<Found> {
    if linux::by_the_system(install) {
        return Ok(Found::Available(manifest.version));
    }
    download_ready(agent, manifest, install, reporter)
}

#[cfg(not(target_os = "linux"))]
fn get_ready(
    agent: &ureq::Agent,
    manifest: Manifest,
    install: &Path,
    reporter: &Reporter,
) -> Result<Found> {
    download_ready(agent, manifest, install, reporter)
}

/// Downloads the newer version and checks it, ready for a restart.
fn download_ready(
    agent: &ureq::Agent,
    manifest: Manifest,
    install: &Path,
    reporter: &Reporter,
) -> Result<Found> {
    // The new app replaces the old one in its folder: that folder must be writable.
    let folder = install
        .parent()
        .ok_or_else(|| anyhow!("{}", t!("system-update-error-no-folder")))?;
    if !writable(folder) {
        bail!(
            "{}",
            t!(
                "system-update-error-folder",
                folder = folder.display().to_string()
            )
        );
    }
    let work = work_dir().ok_or_else(|| anyhow!("{}", t!("system-update-error-no-home")))?;
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).with_context(|| t!("system-update-error-making-folder"))?;
    let result = fetch_and_unpack(agent, &manifest, &work, reporter);
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&work);
    }
    result.map(|()| Found::Ready(manifest.version))
}

fn writable(folder: &Path) -> bool {
    let probe = folder.join(".sudomail-update-probe");
    let ok = std::fs::write(&probe, b"").is_ok();
    let _ = std::fs::remove_file(&probe);
    ok
}

/// The update's file (the disk image, the Windows installer or the Linux tarball), no bigger
/// than Sudomail can be, and only if it matches the manifest's checksum. Says how far it has
/// got meanwhile, and `Verifying` once it is all there.
fn download(agent: &ureq::Agent, manifest: &Manifest, reporter: &Reporter) -> Result<Vec<u8>> {
    let progress = |stage| {
        report(
            reporter,
            Some(Progress {
                version: manifest.version.clone(),
                stage,
            }),
        )
    };
    progress(Stage::Downloading {
        done: 0,
        total: None,
    });
    let response = agent
        .get(&manifest.url)
        .call()
        .with_context(|| t!("system-update-error-downloading"))?;
    // Only for the progress bar: the size limit and the checksum decide what is kept.
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|t| *t <= MAX_DOWNLOAD);
    let mut reader = response.into_reader().take(MAX_DOWNLOAD + 1);
    let mut bytes = Vec::with_capacity(total.unwrap_or(0) as usize);
    let mut chunk = vec![0; 64 * 1024];
    loop {
        let read = reader
            .read(&mut chunk)
            .with_context(|| t!("system-update-error-downloading"))?;
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read]);
        progress(Stage::Downloading {
            done: bytes.len() as u64,
            total,
        });
    }
    if bytes.len() as u64 > MAX_DOWNLOAD {
        bail!("{}", t!("system-update-error-too-large"));
    }
    progress(Stage::Verifying);
    let sum = Sha256::digest(&bytes);
    let hex: String = sum.iter().map(|b| format!("{b:02x}")).collect();
    if hex != manifest.sha256.to_ascii_lowercase() {
        bail!("{}", t!("system-update-error-damaged"));
    }
    Ok(bytes)
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn fetch_and_unpack(
    agent: &ureq::Agent,
    manifest: &Manifest,
    work: &Path,
    reporter: &Reporter,
) -> Result<()> {
    let bytes = download(agent, manifest, reporter)?;
    let dmg = work.join("Sudomail.dmg");
    std::fs::write(&dmg, &bytes).with_context(|| t!("system-update-error-saving"))?;

    // Its app, copied out of the mounted image.
    let mount = work.join("mount");
    std::fs::create_dir_all(&mount)?;
    run(Command::new("/usr/bin/hdiutil")
        .args([
            "attach",
            "-nobrowse",
            "-readonly",
            "-noautoopen",
            "-mountpoint",
        ])
        .arg(&mount)
        .arg(&dmg))?;
    let staged = work.join("Sudomail.app");
    let copied = run(Command::new("/usr/bin/ditto")
        .arg(mount.join("Sudomail.app"))
        .arg(&staged));
    let _ = run(Command::new("/usr/bin/hdiutil")
        .args(["detach", "-quiet", "-force"])
        .arg(&mount));
    let _ = std::fs::remove_dir(&mount);
    copied?;
    let _ = std::fs::remove_file(&dmg);

    // Signed by this team, notarized, and the version it says it is.
    run(Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict", "-R"])
        .arg(format!("={}", requirement()))
        .arg(&staged))
    .with_context(|| t!("system-update-error-not-signed"))?;
    run(Command::new("/usr/sbin/spctl")
        .args(["--assess", "--type", "execute"])
        .arg(&staged))
    .with_context(|| t!("system-update-error-not-notarized"))?;
    if version_of(&staged).as_deref() != Some(manifest.version.as_str()) {
        bail!(
            "{}",
            t!(
                "system-update-error-wrong-version",
                version = &manifest.version
            )
        );
    }
    // Sudomail quarantines what it writes (LSFileQuarantineEnabled), this copy included. Once
    // it is checked above, it is ours: left quarantined, macOS would run it from a random
    // read-only copy (App Translocation), where it is not the app in Applications (the
    // default mail app could never be it) and cannot update itself.
    run(Command::new("/usr/bin/xattr")
        .args(["-d", "-r", "com.apple.quarantine"])
        .arg(&staged))
    .with_context(|| t!("system-update-error-quarantine"))?;
    Ok(())
}

/// The version in an app's Info.plist.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn version_of(app: &Path) -> Option<String> {
    let output = Command::new("/usr/bin/defaults")
        .arg("read")
        .arg(app.join("Contents/Info"))
        .arg("CFBundleShortVersionString")
        .stderr(Stdio::null())
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|v| !v.is_empty())
}

#[cfg(not(any(target_os = "windows", target_os = "linux")))]
fn run(command: &mut Command) -> Result<()> {
    let output = command
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("running {:?}", command.get_program()))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(anyhow!(
            "{:?} failed: {}",
            command.get_program(),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Once this process has quit, puts the waiting app in the installed one's place (keeping
/// the old one until the new one is there), and opens it again if `relaunch`. Does nothing
/// when no update is waiting.
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
pub fn install_on_quit(relaunch: bool) {
    let (Some(new), Some(app)) = (staged_app(), bundle()) else {
        return;
    };
    if staged().is_none() {
        return;
    }
    let old = app.with_extension("app.old");
    // Paths go in as arguments, never into the script's text.
    let script = r#"
pid="$1"; new="$2"; app="$3"; old="$4"; relaunch="$5"
while kill -0 "$pid" 2>/dev/null; do sleep 0.2; done
rm -rf "$old"
if mv "$app" "$old"; then
  if mv "$new" "$app"; then
    rm -rf "$old"
  else
    mv "$old" "$app"
  fi
fi
[ "$relaunch" = 1 ] && /usr/bin/open "$app"
exit 0
"#;
    let _ = Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("sudomail-update")
        .arg(std::process::id().to_string())
        .arg(&new)
        .arg(&app)
        .arg(&old)
        .arg(if relaunch { "1" } else { "0" })
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

#[cfg(target_os = "windows")]
#[path = "update_windows.rs"]
mod windows;
#[cfg(target_os = "windows")]
use windows::fetch_and_unpack;
#[cfg(target_os = "windows")]
pub use windows::{bundle, install_on_quit, staged};

#[cfg(target_os = "linux")]
#[path = "update_linux.rs"]
mod linux;
#[cfg(target_os = "linux")]
use linux::fetch_and_unpack;
#[cfg(target_os = "linux")]
pub use linux::{bundle, install, install_on_quit, staged};

/// The public half of the key that signs Sudomail's Windows and Linux updates (Ed25519, its
/// 32 bytes as 64 hex digits), set with `SUDOMAIL_UPDATE_KEY` when building a release. Its
/// private half signs each release in `.github/workflows/windows.yml` and `linux.yml` (the
/// `SUDOMAIL_WINDOWS_UPDATE_KEY` secret); each system signs a text of its own (`sudomail-windows-
/// update`, `sudomail-linux-update`), so one's signature never passes for the other's.
///
/// A build without a key (any build that isn't a release) takes no update: it never trusts a
/// key it was not built with, and Sudomail keeps no key of another project's.
#[cfg(any(target_os = "windows", target_os = "linux"))]
const UPDATE_KEY: Option<&str> = option_env!("SUDOMAIL_UPDATE_KEY");

/// A key written as 64 hex digits (upper or lower case), or `None` when it is anything else.
#[cfg(any(target_os = "windows", target_os = "linux"))]
fn key_from_hex(hex: &str) -> Option<[u8; 32]> {
    let hex = hex.as_bytes();
    if hex.len() != 64 {
        return None;
    }
    let mut key = [0u8; 32];
    for (i, byte) in key.iter_mut().enumerate() {
        let hi = (hex[i * 2] as char).to_digit(16)?;
        let lo = (hex[i * 2 + 1] as char).to_digit(16)?;
        *byte = (hi * 16 + lo) as u8;
    }
    Some(key)
}

/// Whether `signature` (base64) is the build's update key's Ed25519 signature of `message`.
/// A build that was given no key (`SUDOMAIL_UPDATE_KEY`, see `UPDATE_KEY`) takes nothing.
#[cfg(any(target_os = "windows", target_os = "linux"))]
fn signed_by_the_build(message: &str, signature: &str) -> bool {
    UPDATE_KEY
        .and_then(key_from_hex)
        .is_some_and(|key| signed_with(&key, message, signature))
}

/// Whether `signature` (base64) is `key`'s Ed25519 signature of `message`.
#[cfg(any(target_os = "windows", target_os = "linux"))]
fn signed_with(key: &[u8; 32], message: &str, signature: &str) -> bool {
    use base64::Engine as _;
    use ed25519_dalek::{Signature, VerifyingKey};
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(signature.trim()) else {
        return false;
    };
    let Ok(signature) = Signature::from_slice(&bytes) else {
        return false;
    };
    let Ok(key) = VerifyingKey::from_bytes(key) else {
        return false;
    };
    key.verify_strict(message.as_bytes(), &signature).is_ok()
}

/// Only Linux's system installs an update when asked: elsewhere `check` gets it ready.
#[cfg(not(target_os = "linux"))]
pub fn install(_version: &str, _reporter: &Reporter) -> Result<()> {
    bail!("{}", t!("system-update-error-system-installs"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(version: &str, url: &str, sha: &str) -> Manifest {
        Manifest {
            version: version.into(),
            url: url.into(),
            sha256: sha.into(),
            notes: "https://github.com/sudomail-mail/desktop/releases/tag/v0.1.1".into(),
            signature: String::new(),
        }
    }

    const SHA: &str = "d0d8030a50fa031a48be09b83a7d431be96e9d6581c54e85a04cc4da604fc81a";

    #[test]
    fn progress_is_a_fraction_once_the_size_is_known() {
        let at = |done, total| Progress {
            version: "0.1.4".into(),
            stage: Stage::Downloading { done, total },
        };
        assert_eq!(at(0, None).fraction(), None);
        assert_eq!(at(5, Some(0)).fraction(), None);
        assert_eq!(at(25, Some(100)).fraction(), Some(0.25));
        assert_eq!(at(120, Some(100)).fraction(), Some(1.));
        let verifying = Progress {
            version: "0.1.4".into(),
            stage: Stage::Verifying,
        };
        assert_eq!(verifying.fraction(), Some(1.));
    }

    #[test]
    fn release_notes_open_only_on_the_first_run_after_an_update() {
        // Updated from a version that kept the last one that ran.
        assert!(first_run_after_update("0.1.3", "0.1.4", true));
        // The same version again, or an older one put back: no.
        assert!(!first_run_after_update("0.1.4", "0.1.4", true));
        assert!(!first_run_after_update("0.1.5", "0.1.4", true));
        // Nothing kept yet: an update for someone signed in, a new install otherwise.
        assert!(first_run_after_update("", "0.1.4", true));
        assert!(!first_run_after_update("", "0.1.4", false));
        assert_eq!(
            release_notes("0.1.3"),
            "https://sudomail.app/release-notes/0.1.3"
        );
        assert_eq!(
            release_notes("v0.1.3"),
            "https://sudomail.app/release-notes/0.1.3"
        );
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert!(newer("0.1.10", "0.1.9"));
        assert!(newer("1.0.0", "0.9.9"));
        assert!(!newer("0.1.0", "0.1.0"));
        assert!(!newer("0.1.0", "0.2.0"));
        assert!(!newer("0.1", "0.0.1"));
        assert!(!newer("x.y.z", "0.0.1"));
    }

    #[test]
    fn only_sudomails_own_releases_are_fetched() {
        let good = format!("{DOWNLOADS}v0.1.1/Sudomail-0.1.1.dmg");
        assert!(checked(manifest("0.1.1", &good, SHA)).is_ok());
        for url in [
            "https://example.com/Sudomail.dmg",
            "http://github.com/sudomail-mail/desktop/releases/download/v0.1.1/Sudomail.dmg",
            "http://github.com/other/sudomail/releases/download/v0.1.1/Sudomail.dmg",
            "https://github.com/sudomail-mail/desktop-x/releases/download/v0.1.1/Sudomail.dmg",
            "https://github.com/someone/sudomail/releases/download/v0.1.1/Sudomail.dmg",
            "https://github.com/sudomail-mail/desktop/releases/download/../../x/Sudomail.dmg",
        ] {
            assert!(checked(manifest("0.1.1", url, SHA)).is_err(), "{url}");
        }
        assert!(checked(manifest("0.1.1-beta", &good, SHA)).is_err());
        assert!(checked(manifest("0.1.1", &good, "abc")).is_err());
    }

    #[test]
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    fn an_update_key_is_64_hex_digits_and_nothing_else() {
        // `SUDOMAIL_UPDATE_KEY`, as a release sets it: a key either case, and no other text.
        let key = key_from_hex("8c07ce80139d5f98c0ffa8de495578c2e5b7db66ba6ecfc95ec57b29d6ab18b3");
        assert_eq!(key.map(|key| key[0]), Some(0x8c));
        assert_eq!(
            key_from_hex("8C07CE80139D5F98C0FFA8DE495578C2E5B7DB66BA6ECFC95EC57B29D6AB18B3"),
            key
        );
        // Short, long, not hex, empty: no key, so no update is ever taken for it.
        assert!(key_from_hex("8c07").is_none());
        assert!(key_from_hex(&"8c".repeat(33)).is_none());
        assert!(key_from_hex(&"zz".repeat(32)).is_none());
        assert!(key_from_hex("").is_none());
    }

    use proptest::prelude::*;

    proptest! {
        /// Versions form a strict order: nothing is newer than itself, two versions are never
        /// each newer than the other, and "newer" carries through three of them.
        #[test]
        fn versions_form_a_strict_order(
            a in "[0-9]{1,4}\\.[0-9]{1,4}\\.[0-9]{1,4}",
            b in "[0-9]{1,4}\\.[0-9]{1,4}\\.[0-9]{1,4}",
            c in "[0-9]{1,4}\\.[0-9]{1,4}\\.[0-9]{1,4}",
        ) {
            prop_assert!(!newer(&a, &a), "{a}");
            prop_assert!(!(newer(&a, &b) && newer(&b, &a)), "{} and {}", a, b);
            if newer(&a, &b) && newer(&b, &c) {
                prop_assert!(newer(&a, &c), "{a} > {b} > {c}");
            }
        }
    }
}
