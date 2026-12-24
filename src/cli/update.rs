// `doug update`: the newest release on GitHub, installed by the updater the installer put beside
// the program (`doug-update`, from dist), or by whatever else installed it (Scoop, winget, cargo).
// Once a day, a command typed by hand asks GitHub in the background and, when a newer release is
// out, the next one says so on stderr. A program built in a checkout (`target/`) never asks.

use std::path::{Path, PathBuf};

pub const REPO: &str = "rogeriojunior31/doug";
pub const USE: &str = "usage: doug update [--check]";
const DAY: u64 = 24 * 60 * 60;

/// A version as three numbers: a leading `v` and anything after `-` or `+` are left out.
pub fn version(s: &str) -> Option<(u64, u64, u64)> {
    let core = s.trim().trim_start_matches('v').split(['-', '+']).next()?;
    let mut n = core.split('.').map(|p| p.parse::<u64>().ok());
    let v = (n.next()??, n.next()??, n.next()??);
    n.next().is_none().then_some(v)
}

/// Whether `latest` is a later version than `this`.
pub fn newer(latest: &str, this: &str) -> bool {
    matches!((version(latest), version(this)), (Some(a), Some(b)) if a > b)
}

/// What put this program where it is, which says how it is updated.
#[derive(Debug, PartialEq)]
pub enum Via {
    /// dist's installer: its updater lies beside the program.
    Updater(PathBuf),
    Scoop,
    Winget,
    Cargo,
    /// Built in a checkout (`target/release`, `target/debug`): never asks GitHub.
    Checkout,
    Other,
}

/// A package manager's place comes first: what it installed it updates, and an updater found beside
/// its copy must not replace it behind its back (it would keep the old version in its books).
pub fn via(exe: &Path) -> Via {
    let p = exe.to_string_lossy().replace('\\', "/").to_lowercase();
    let beside = exe.with_file_name(if cfg!(windows) { "doug-update.exe" } else { "doug-update" });
    if p.contains("/scoop/apps/") || p.contains("/scoop/shims/") {
        Via::Scoop
    } else if p.contains("/winget/packages/") || p.contains("/winget/links/") {
        Via::Winget
    } else if p.contains("/target/release/") || p.contains("/target/debug/") {
        Via::Checkout
    } else if beside.is_file() {
        Via::Updater(beside)
    } else if p.contains("/.cargo/bin/") {
        Via::Cargo
    } else {
        Via::Other
    }
}

/// The command that updates a program installed this way.
pub fn how(v: &Via) -> String {
    match v {
        Via::Updater(p) => p.to_string_lossy().into_owned(),
        Via::Scoop => "scoop update doug".to_string(),
        Via::Winget => "winget upgrade --id rogeriojunior31.Doug".to_string(),
        Via::Cargo => format!("cargo install --git https://github.com/{} --locked --force", REPO),
        Via::Checkout => "git pull, then cargo install --path . --locked --force".to_string(),
        Via::Other if cfg!(windows) => format!("powershell -c \"irm https://github.com/{}/releases/latest/download/doug-installer.ps1 | iex\"", REPO),
        Via::Other => format!("curl -LsSf https://github.com/{}/releases/latest/download/doug-installer.sh | sh", REPO),
    }
}

/// curl: Windows 10 and later have it in System32 (another one on the PATH, as Git's, may not
/// speak to GitHub the same way).
fn curl() -> PathBuf {
    if cfg!(windows) {
        if let Ok(root) = std::env::var("SystemRoot") {
            let c = Path::new(&root).join("System32").join("curl.exe");
            if c.is_file() {
                return c;
            }
        }
    }
    PathBuf::from("curl")
}

/// The tag of the newest release (`DOUG_RELEASES` names another address, as a `file://` one).
pub fn latest(url: &str) -> Result<String, String> {
    let o = std::process::Command::new(curl())
        .args(["-fsSL", "--max-time", "20", "-H", "Accept: application/vnd.github+json", url])
        .output()
        .map_err(|e| format!("no curl to ask GitHub: {}", e))?;
    if !o.status.success() {
        return Err(format!("GitHub did not answer: {}", String::from_utf8_lossy(&o.stderr).trim()));
    }
    tag_of(&String::from_utf8_lossy(&o.stdout))
}

/// The version a release's JSON (GitHub's `releases/latest`) is tagged with.
pub fn tag_of(answer: &str) -> Result<String, String> {
    let j = crate::adapt::json::parse(answer)?;
    let tag = j.get("tag_name").and_then(|t| t.as_str()).ok_or("GitHub's answer has no tag_name")?;
    version(tag).ok_or_else(|| format!("the newest release is called '{}', not a version", tag))?;
    Ok(tag.trim_start_matches('v').to_string())
}

pub fn releases_url() -> String {
    std::env::var("DOUG_RELEASES").unwrap_or_else(|_| format!("https://api.github.com/repos/{}/releases/latest", REPO))
}

/// Where the last check is kept: `DOUG_STATE`, else the user's cache folder.
pub fn state_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("DOUG_STATE") {
        return Some(PathBuf::from(d));
    }
    if cfg!(windows) {
        return std::env::var("LOCALAPPDATA").ok().map(|d| Path::new(&d).join("doug"));
    }
    std::env::var("XDG_CACHE_HOME").ok().map(PathBuf::from).or_else(|| std::env::var("HOME").ok().map(|h| Path::new(&h).join(".cache"))).map(|d| d.join("doug"))
}

/// The last check: when (seconds since 1970) and the newest version it saw.
#[derive(Debug, Default, PartialEq)]
pub struct Seen {
    pub checked: u64,
    pub latest: Option<String>,
}

fn file(dir: &Path) -> PathBuf {
    dir.join("update-check.txt")
}

pub fn seen(dir: &Path) -> Seen {
    let text = std::fs::read_to_string(file(dir)).unwrap_or_default();
    let mut s = Seen::default();
    for l in text.lines() {
        match l.split_once(' ') {
            Some(("checked", t)) => s.checked = t.trim().parse().unwrap_or(0),
            Some(("latest", v)) if version(v).is_some() => s.latest = Some(v.trim().to_string()),
            _ => {}
        }
    }
    s
}

pub fn keep(dir: &Path, s: &Seen) -> std::io::Result<()> {
    let mut text = format!("checked {}\n", s.checked);
    if let Some(v) = &s.latest {
        text.push_str(&format!("latest {}\n", v));
    }
    crate::io::write_atomic(&file(dir), text.as_bytes())
}

pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// What a command says before it runs, and whether it starts a check: the line when the last check
/// saw a newer release, and a new check when the last one is a day old.
pub fn notice(s: &Seen, now: u64, this: &str, v: &Via) -> (Option<String>, bool) {
    let line = s.latest.as_deref().filter(|l| newer(l, this)).map(|l| format!("doug {} is out (this is {}); to update: {}", l, this, if matches!(v, Via::Updater(_)) { "doug update".to_string() } else { how(v) }));
    (line, s.checked == 0 || now.saturating_sub(s.checked) >= DAY)
}

/// Before a command typed by hand: the line about a newer release, and once a day a check in the
/// background (its answer is for the next command). Never in a checkout's build, the MCP server or
/// with `DOUG_NO_UPDATE_CHECK` set.
pub fn before(cmd: Option<&str>) {
    if matches!(cmd, None | Some("mcp" | "update" | "help" | "--help" | "-h")) || std::env::var_os("DOUG_NO_UPDATE_CHECK").is_some() {
        return;
    }
    let (Ok(exe), Some(dir)) = (std::env::current_exe(), state_dir()) else { return };
    let v = via(&exe);
    if v == Via::Checkout {
        return;
    }
    let mut s = seen(&dir);
    let (line, check) = notice(&s, now(), env!("CARGO_PKG_VERSION"), &v);
    if let Some(l) = line {
        eprintln!("{}", l);
    }
    if check {
        // The day starts now, so the commands after this one do not start checks of their own.
        s.checked = now();
        if keep(&dir, &s).is_ok() {
            let mut c = std::process::Command::new(&exe);
            c.args(["update", "--background"]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // No console window of its own, and not ended with the terminal.
                c.creation_flags(0x0800_0000 | 0x0000_0008);
            }
            let _ = c.spawn();
        }
    }
}

/// Asks GitHub and keeps the answer: the newest version.
fn check_now() -> Result<String, String> {
    let latest = latest(&releases_url())?;
    if let Some(dir) = state_dir() {
        let _ = keep(&dir, &Seen { checked: now(), latest: Some(latest.clone()) });
    }
    Ok(latest)
}

pub fn cmd_update(args: &[String]) -> Result<(), String> {
    let this = env!("CARGO_PKG_VERSION");
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let v = via(&exe);
    match args.iter().map(|a| a.as_str()).collect::<Vec<_>>()[..] {
        // The daily check `before` starts: quiet, its answer kept for the next command.
        ["--background"] => {
            let _ = check_now();
            Ok(())
        }
        ["--check"] => {
            let latest = check_now()?;
            if newer(&latest, this) {
                println!("doug {} is out (this is {}); to update: {}", latest, this, if matches!(v, Via::Updater(_)) { "doug update".to_string() } else { how(&v) });
            } else {
                println!("doug {} is the newest", this);
            }
            Ok(())
        }
        [] => match &v {
            Via::Updater(updater) => {
                // Asked first: the updater runs only for a newer release.
                let latest = check_now()?;
                if !newer(&latest, this) {
                    println!("doug {} is the newest", this);
                    return Ok(());
                }
                println!("doug {} is out (this is {}): installing it", latest, this);
                let ran = std::process::Command::new(updater).status().map_err(|e| format!("{}: {}", updater.display(), e))?;
                if !ran.success() {
                    return Err(format!("{} failed", updater.display()));
                }
                // The program in this place may be the new one now: it writes its own skill.
                let _ = std::process::Command::new(&exe).args(["setup", "skills"]).status();
                if let Some(dir) = state_dir() {
                    let _ = keep(&dir, &Seen { checked: now(), latest: None });
                }
                println!("MCP servers keep the program they started with: reconnect them (Claude Code: /mcp)");
                Ok(())
            }
            Via::Checkout => Err(format!("this doug was built in a checkout ({}): {}", exe.display(), how(&v))),
            // Scoop keeps each version in a folder of its own: it can put the new one in while this
            // one runs, and it knows which it has.
            Via::Scoop => {
                let scoop = if cfg!(windows) { "scoop.cmd" } else { "scoop" };
                let ran = std::process::Command::new(scoop).args(["update", "doug"]).status().map_err(|e| format!("Scoop installed doug, but no scoop to run: {} (run: scoop update doug)", e))?;
                if !ran.success() {
                    return Err("scoop update doug failed".to_string());
                }
                let _ = std::process::Command::new("doug").args(["setup", "skills"]).status();
                println!("MCP servers keep the program they started with: reconnect them (Claude Code: /mcp)");
                Ok(())
            }
            // winget and cargo write over this very file, which a running program holds on
            // Windows: they run after this one has ended.
            _ => {
                let latest = check_now()?;
                if newer(&latest, this) {
                    let who = match v {
                        Via::Winget => "winget installed this doug, and it updates it (its catalogue may take a few days to have a new release)",
                        Via::Cargo => "cargo installed this doug, and it updates it",
                        _ => "this doug did not come from Doug's installer",
                    };
                    Err(format!("doug {} is out (this is {}); {}: {}", latest, this, who, how(&v)))
                } else {
                    println!("doug {} is the newest", this);
                    Ok(())
                }
            }
        },
        _ => Err(USE.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_their_numbers() {
        assert_eq!(version("v0.2.10"), Some((0, 2, 10)));
        assert_eq!(version("1.0.0-rc.1"), Some((1, 0, 0)));
        assert!(version("0.2").is_none() && version("v1.2.3.4").is_none() && version("latest").is_none());
        assert!(newer("0.2.10", "0.2.9") && newer("v1.0.0", "0.9.9"));
        assert!(!newer("0.2.2", "0.2.2") && !newer("0.2.1", "0.2.2") && !newer("nonsense", "0.2.2"));
    }

    #[test]
    fn where_the_program_is_says_how_it_is_updated() {
        let dir = std::env::temp_dir().join(format!("doug_update_via_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join(if cfg!(windows) { "doug.exe" } else { "doug" });
        assert_eq!(via(&exe), Via::Other);
        let updater = dir.join(if cfg!(windows) { "doug-update.exe" } else { "doug-update" });
        std::fs::write(&updater, b"").unwrap();
        assert_eq!(via(&exe), Via::Updater(updater.clone()));
        assert_eq!(via(Path::new("C:\\Users\\me\\scoop\\apps\\doug\\current\\doug.exe")), Via::Scoop);
        // An updater left beside a package manager's copy does not take it over.
        let scoop = dir.join("scoop").join("apps").join("doug").join("current");
        std::fs::create_dir_all(&scoop).unwrap();
        std::fs::write(scoop.join(updater.file_name().unwrap()), b"").unwrap();
        assert_eq!(via(&scoop.join(exe.file_name().unwrap())), Via::Scoop);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(via(Path::new("C:\\Users\\me\\AppData\\Local\\Microsoft\\WinGet\\Packages\\rogeriojunior31.Doug_x\\doug.exe")), Via::Winget);
        assert_eq!(via(Path::new("/home/me/doug/target/release/doug")), Via::Checkout);
        assert_eq!(via(Path::new("/home/me/.cargo/bin/doug")), Via::Cargo);
        assert!(how(&Via::Cargo).starts_with("cargo install --git https://github.com/rogeriojunior31/doug"));
    }

    #[test]
    fn a_newer_release_is_said_and_a_check_runs_once_a_day() {
        let day = 24 * 60 * 60;
        let s = Seen { checked: 1000, latest: Some("0.3.0".to_string()) };
        let (line, check) = notice(&s, 1000 + day - 1, "0.2.2", &Via::Updater(PathBuf::from("doug-update")));
        assert_eq!(line.as_deref(), Some("doug 0.3.0 is out (this is 0.2.2); to update: doug update"));
        assert!(!check);
        assert!(notice(&s, 1000 + day, "0.2.2", &Via::Scoop).0.unwrap().ends_with("scoop update doug"));
        assert!(notice(&s, 1000 + day, "0.2.2", &Via::Scoop).1);
        assert_eq!(notice(&s, 1000, "0.3.0", &Via::Other).0, None);
        assert!(notice(&Seen::default(), 5, "0.3.0", &Via::Other).1, "never checked: a check");
    }

    #[test]
    fn a_check_reads_the_newest_tag_and_is_kept() {
        // (curl itself is not run here: a process started while another test's socket is being
        // accepted can inherit it on Windows, and reset that test's connection.)
        assert_eq!(tag_of(r#"{"tag_name": "v9.8.7", "name": "Doug v9.8.7", "assets": []}"#).unwrap(), "9.8.7");
        assert!(tag_of(r#"{"message": "Not Found"}"#).unwrap_err().contains("no tag_name"));
        assert!(tag_of(r#"{"tag_name": "nightly"}"#).unwrap_err().contains("not a version"));
        let dir = std::env::temp_dir().join(format!("doug_update_check_{}", std::process::id()));
        let s = Seen { checked: 42, latest: Some("9.8.7".to_string()) };
        keep(&dir, &s).unwrap();
        assert_eq!(seen(&dir), s);
        assert_eq!(seen(&dir.join("nowhere")), Seen::default());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
