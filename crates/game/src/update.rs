//! Update from the GitHub releases of the repository, only when asked: finds the newest one,
//! downloads the .zip, checks the SHA-256 GitHub states, swaps the program and goes back by itself
//! if the new one does not open. Only the program is touched: the saved worlds live elsewhere.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

pub const REPO: &str = "FelipeWASD83/worldbox-2";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const EXE: &str = "WorldBox2.exe";
const OLD: &str = "WorldBox2.old.exe";
const NEW: &str = "WorldBox2.new.exe";
const FAILED: &str = "WorldBox2.failed.exe";
const LARGEST: u64 = 100 * 1024 * 1024;
const DETACHED: u32 = 0x0000_0008 | 0x0000_0200;
const NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    pub notes: String,
    asset: String,
    digest: String,
}

impl Release {
    /// One that cannot be installed, to see the button that offers it.
    pub fn pretend(version: &str) -> Self {
        Self { version: version.into(), notes: String::new(), asset: String::new(), digest: String::new() }
    }
}

/// Nothing here carries text from the network: what failed is all that is told.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    Offline,
    NotFound,
    Refused,
    /// Missing or different checksum, or a package that is not what it says.
    Broken,
    CannotReplace,
}

fn numbers(v: &str) -> [u32; 3] {
    let mut parts = v.trim().trim_start_matches(['v', 'V']).split('.').map(|p| p.parse().unwrap_or(0));
    std::array::from_fn(|_| parts.next().unwrap_or(0))
}

pub fn newer(a: &str, b: &str) -> bool {
    numbers(a) > numbers(b)
}

fn get(url: &str, accept: &str) -> Result<Vec<u8>, Error> {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    // Nothing but GitHub is ever asked.
    if !url.starts_with("https://api.github.com/") {
        return Err(Error::Broken);
    }
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .https_only(true)
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_global(Some(Duration::from_secs(300)))
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .new_agent();
    let request = agent.get(url).header("Accept", accept).header("User-Agent", format!("WorldBox2/{VERSION}"));
    let answer = request.call().map_err(|_| Error::Offline)?;
    match answer.status().as_u16() {
        200 => {}
        404 => return Err(Error::NotFound),
        401 | 403 => return Err(Error::Refused),
        _ => return Err(Error::Offline),
    }
    let mut bytes = Vec::new();
    answer.into_body().into_reader().take(LARGEST).read_to_end(&mut bytes).map_err(|_| Error::Offline)?;
    Ok(bytes)
}

/// `None`: this is already the newest.
pub fn check() -> Result<Option<Release>, Error> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    read_release(&get(&url, "application/vnd.github+json")?)
}

fn read_release(json: &[u8]) -> Result<Option<Release>, Error> {
    let r: serde_json::Value = serde_json::from_slice(json).map_err(|_| Error::Broken)?;
    let text = |v: &serde_json::Value| v.as_str().unwrap_or_default().to_owned();
    let version = text(&r["tag_name"]).trim_start_matches(['v', 'V']).to_owned();
    if !newer(&version, VERSION) {
        return Ok(None);
    }
    let asset = r["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(".zip"))))
        .ok_or(Error::Broken)?;
    Ok(Some(Release { version, notes: text(&r["body"]), asset: text(&asset["url"]), digest: text(&asset["digest"]) }))
}

/// The program, once the package proves to be the one GitHub states.
fn unpack(package: &[u8], digest: &str) -> Result<Vec<u8>, Error> {
    let expected = digest.strip_prefix("sha256:").ok_or(Error::Broken)?;
    let got: String = Sha256::digest(package).iter().map(|b| format!("{b:02x}")).collect();
    if !got.eq_ignore_ascii_case(expected) {
        return Err(Error::Broken);
    }
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(package)).map_err(|_| Error::Broken)?;
    let mut program = Vec::new();
    zip.by_name(EXE).map_err(|_| Error::Broken)?.take(LARGEST).read_to_end(&mut program).map_err(|_| Error::Broken)?;
    Ok(program)
}

fn marker(data: &Path) -> PathBuf {
    data.join("update-ok")
}

/// Puts `new` in the place of `now`, which becomes `old`.
fn swap(now: &Path, new: &Path, old: &Path) -> std::io::Result<()> {
    if old.exists() {
        std::fs::remove_file(old)?;
    }
    std::fs::rename(now, old)?;
    std::fs::rename(new, now).inspect_err(|_| drop(std::fs::rename(old, now)))
}

/// On `Ok` the app must close: the new version is starting, watched by the old one.
/// `home` is the folder of the saves, where the two versions leave word for each other.
pub fn install(home: &Path, release: &Release) -> Result<(), Error> {
    let exe = std::env::current_exe().map_err(|_| Error::CannotReplace)?;
    if exe.file_name().is_none_or(|n| n != EXE) {
        return Err(Error::CannotReplace);
    }
    let program = unpack(&get(&release.asset, "application/octet-stream")?, &release.digest)?;
    let (staged, old) = (exe.with_file_name(NEW), exe.with_file_name(OLD));
    std::fs::write(&staged, &program).map_err(|_| Error::CannotReplace)?;
    // It has to run here, and be the version it says it is, before it takes the place of this one.
    let says = Command::new(&staged).arg("--version").creation_flags(NO_WINDOW).status().ok().and_then(|s| s.code());
    if says != Some(version_code(&release.version)) {
        let _ = std::fs::remove_file(&staged);
        return Err(Error::Broken);
    }
    let _ = std::fs::remove_file(marker(home));
    swap(&exe, &staged, &old).map_err(|_| Error::CannotReplace)?;
    let started = Command::new(&exe).arg("--after-update").creation_flags(DETACHED).spawn();
    let watched = started.and_then(|child| Command::new(&old).args(["--watch-update", &child.id().to_string()]).creation_flags(DETACHED).spawn());
    if watched.is_err() {
        let _ = std::fs::remove_file(&exe);
        let _ = std::fs::rename(&old, &exe);
        return Err(Error::CannotReplace);
    }
    Ok(())
}

/// What the player sees of the update.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Step {
    #[default]
    Idle,
    Asking,
    Newest,
    Found(Release),
    Fetching,
    /// The new version is starting: this one closes.
    Done,
    Failed(Error),
}

#[derive(Default)]
pub struct Updater {
    pub step: Step,
    answer: Option<std::sync::mpsc::Receiver<Step>>,
}

impl Updater {
    fn work(&mut self, now: Step, job: impl FnOnce() -> Step + Send + 'static) {
        let (send, receive) = std::sync::mpsc::channel();
        self.step = now;
        self.answer = Some(receive);
        std::thread::spawn(move || drop(send.send(job())));
    }

    pub fn ask(&mut self) {
        self.work(Step::Asking, || match check() {
            Ok(Some(r)) => Step::Found(r),
            Ok(None) => Step::Newest,
            Err(e) => Step::Failed(e),
        });
    }

    pub fn fetch(&mut self, home: PathBuf) {
        if let Step::Found(r) = self.step.clone() {
            self.work(Step::Fetching, move || install(&home, &r).map_or_else(Step::Failed, |()| Step::Done));
        }
    }

    pub fn poll(&mut self) {
        if let Some(step) = self.answer.as_ref().and_then(|a| a.try_recv().ok()) {
            (self.step, self.answer) = (step, None);
        }
    }
}

/// A program without console cannot print, so `--version` answers through its exit code.
pub fn version_code(v: &str) -> i32 {
    let [x, y, z] = numbers(v);
    (x * 10_000 + y * 100 + z) as i32
}

/// The new version calls this once its window is up.
pub fn started(data: &Path) {
    let _ = std::fs::write(marker(data), std::process::id().to_string());
}

/// Runs as the old program: puts itself back if the new one dies or never shows its window.
pub fn watch(data: &Path, pid: u32) {
    let start = Instant::now();
    loop {
        if std::fs::read_to_string(marker(data)).is_ok_and(|s| s.trim() == pid.to_string()) {
            return;
        }
        if !alive(pid) || start.elapsed() > Duration::from_secs(90) {
            break;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    kill(pid);
    std::thread::sleep(Duration::from_secs(1));
    let Ok(old) = std::env::current_exe() else { return };
    let exe = old.with_file_name(EXE);
    let _ = std::fs::rename(&exe, old.with_file_name(FAILED));
    if std::fs::copy(&old, &exe).is_ok() {
        let _ = Command::new(&exe).creation_flags(DETACHED).spawn();
    }
}

/// What a finished update leaves behind.
pub fn clean(data: &Path) {
    if let Ok(exe) = std::env::current_exe() {
        // The one that watched may still be leaving, and Windows holds its file until it does.
        std::thread::spawn(move || {
            for name in [OLD, FAILED, NEW] {
                let file = exe.with_file_name(name);
                for _ in 0..20 {
                    if std::fs::remove_file(&file).is_ok() || !file.exists() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(250));
                }
            }
        });
    }
    let _ = std::fs::remove_file(marker(data));
}

fn alive(pid: u32) -> bool {
    use windows::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    unsafe {
        let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) else { return false };
        let running = WaitForSingleObject(h, 0) == WAIT_TIMEOUT;
        let _ = CloseHandle(h);
        running
    }
}

fn kill(pid: u32) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};
    unsafe {
        if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, pid) {
            let _ = TerminateProcess(h, 1);
            let _ = CloseHandle(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn package(files: &[(&str, &[u8])]) -> (Vec<u8>, String) {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, content) in files {
            z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(content).unwrap();
        }
        let bytes = z.finish().unwrap().into_inner();
        let sum: String = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
        (bytes, format!("sha256:{sum}"))
    }

    #[test]
    fn only_a_package_that_matches_is_accepted() {
        let (bytes, sum) = package(&[(EXE, b"program")]);
        assert_eq!(unpack(&bytes, &sum).unwrap(), b"program");
        assert_eq!(unpack(&bytes, ""), Err(Error::Broken));
        assert_eq!(unpack(&bytes[1..], &sum), Err(Error::Broken));
        let (bytes, sum) = package(&[("other.exe", b"program")]);
        assert_eq!(unpack(&bytes, &sum), Err(Error::Broken));
    }

    #[test]
    fn the_program_changes_and_goes_back() {
        let f = std::env::temp_dir().join(format!("wb2-swap-{}", std::process::id()));
        std::fs::create_dir_all(&f).unwrap();
        let [now, new, old] = ["now", "new", "old"].map(|n| f.join(n));
        std::fs::write(&now, "1").unwrap();
        std::fs::write(&new, "2").unwrap();
        swap(&now, &new, &old).unwrap();
        assert_eq!([&now, &old].map(|p| std::fs::read_to_string(p).unwrap()), ["2", "1"]);
        assert!(swap(&now, &new, &old).is_err(), "nothing to put in its place");
        let _ = std::fs::remove_dir_all(f);
    }

    #[test]
    fn versions_and_releases() {
        assert!(newer("1.10.0", "1.9.9") && newer("v2.0.0", "1.9.9") && !newer("1.0.0", "1.0.0"));
        assert_eq!(version_code("1.2.3"), 10203);
        let old = br#"{"tag_name":"v0.0.1","assets":[]}"#;
        assert!(read_release(old).unwrap().is_none());
        let new = br#"{"tag_name":"v99.0.0","body":"n","assets":[{"name":"a.zip","url":"u","digest":"sha256:0"}]}"#;
        assert_eq!(read_release(new).unwrap().unwrap().version, "99.0.0");
        assert_eq!(read_release(br#"{"tag_name":"v99.0.0","assets":[]}"#).err(), Some(Error::Broken));
    }

    /// Needs the network: `cargo test -p worldbox2 -p game-ui-kit --lib -- --ignored`.
    #[test]
    #[ignore]
    fn github_answers() {
        let answer = check();
        assert!(answer.is_ok(), "{answer:?}");
    }

    #[test]
    fn only_github_is_asked() {
        assert_eq!(get("https://example.com/x", "").err(), Some(Error::Broken));
        assert_eq!(get("http://api.github.com/x", "").err(), Some(Error::Broken));
    }
}
