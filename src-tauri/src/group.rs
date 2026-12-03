//! Turns a flat list of processes into apps.
//!
//! Rules, in order (see docs/DECISIONS.md):
//! 1. macOS: the outermost `.app` bundle in the executable path
//! 2. helper hosts (WebView2, crash handlers) belong to their parent's app
//! 3. a child running the same binary as its parent belongs to the parent
//! 4. otherwise the executable itself (or the process name if unknown)
//!
//! Everything here is pure data so it can be tested for every OS on any OS.

use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    Macos,
    Windows,
    Linux,
}

impl Os {
    pub fn current() -> Os {
        if cfg!(target_os = "macos") {
            Os::Macos
        } else if cfg!(windows) {
            Os::Windows
        } else {
            Os::Linux
        }
    }
}

#[derive(Clone, Debug)]
pub struct Proc {
    pub pid: u32,
    pub parent: Option<u32>,
    pub name: String,
    pub exe: Option<PathBuf>,
    /// Resident memory in bytes.
    pub memory: u64,
    /// CPU use in percent of one core (can exceed 100).
    pub cpu: f32,
    /// Seconds since the epoch; with `pid` it identifies a process uniquely.
    pub start_time: u64,
    /// Runs as the same user as memwise.
    pub own_user: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProcSummary {
    pub pid: u32,
    pub name: String,
    pub memory: u64,
    pub cpu: f32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppGroup {
    /// Stable id across snapshots: bundle path, executable path or `name:<name>`.
    pub key: String,
    /// Human name before knowledge lookup ("Google Chrome", "node").
    pub name: String,
    /// Bundle or executable path, for "Show in Finder" and knowledge lookup.
    pub path: Option<String>,
    /// Executable file name of the main process, lower-cased, without `.exe`.
    pub binary: String,
    /// Name of the `.app` bundle on macOS, if any.
    pub bundle: Option<String>,
    pub memory: u64,
    /// Sum of CPU over the group, in percent of one core.
    pub cpu: f32,
    pub main_pid: u32,
    pub main_start: u64,
    pub own_user: bool,
    /// Number of processes, even when `processes` is cut short for the UI.
    pub process_count: usize,
    pub processes: Vec<ProcSummary>,
}

/// Executables that host content for whatever app started them.
const HELPER_HOSTS: &[&str] = &[
    "msedgewebview2",
    "webkitwebprocess",
    "webkitnetworkprocess",
    "webkitgpuprocess",
    "crashpad_handler",
    "chrome_crashpad_handler",
    "conhost",
    "werfault",
];

/// Last path segment. Windows paths are split on `\\` too, so the grouping
/// rules for every OS can be tested on any OS.
fn file_name(path: &Path, os: Os) -> String {
    let s = path.to_string_lossy();
    let seps: &[char] = if os == Os::Windows {
        &['/', '\\']
    } else {
        &['/']
    };
    s.rsplit(seps).next().unwrap_or(&s).to_string()
}

/// File name without `.exe`, as users name a program.
fn stem(path: &Path, os: Os) -> String {
    let n = file_name(path, os);
    match n.to_lowercase().strip_suffix(".exe") {
        Some(_) => n[..n.len() - 4].to_string(),
        None => n,
    }
}

/// Lower-cased file stem without `.exe`.
pub fn binary_of(p: &Proc, os: Os) -> String {
    p.exe
        .as_deref()
        .map(|e| stem(e, os))
        .unwrap_or_else(|| {
            let n = p.name.clone();
            n.strip_suffix(".exe").map(String::from).unwrap_or(n)
        })
        .to_lowercase()
}

/// Outermost `X.app` in a path: `/Applications/Google Chrome.app/…/Helper.app/…`
/// gives `/Applications/Google Chrome.app`. Works on the text with `/`
/// (macOS paths always use it), so the result is the same on every OS.
pub fn outer_bundle(exe: &Path) -> Option<PathBuf> {
    let s = exe.to_string_lossy();
    let mut end = 0;
    for seg in s.split('/') {
        end += seg.len();
        if !seg.is_empty() && seg.to_lowercase().ends_with(".app") {
            return Some(PathBuf::from(&s[..end]));
        }
        end += 1; // the '/'
    }
    None
}

fn same_exe(a: &Proc, b: &Proc, os: Os) -> bool {
    match (&a.exe, &b.exe) {
        (Some(x), Some(y)) => {
            if os == Os::Linux {
                x == y
            } else {
                x.to_string_lossy().to_lowercase() == y.to_string_lossy().to_lowercase()
            }
        }
        _ => false,
    }
}

/// Group processes into apps, largest memory first.
pub fn group(procs: &[Proc], os: Os) -> Vec<AppGroup> {
    let by_pid: HashMap<u32, &Proc> = procs.iter().map(|p| (p.pid, p)).collect();
    let mut keys: HashMap<u32, String> = HashMap::new();

    fn key_of(
        p: &Proc,
        by_pid: &HashMap<u32, &Proc>,
        keys: &mut HashMap<u32, String>,
        os: Os,
        depth: usize,
    ) -> String {
        if let Some(k) = keys.get(&p.pid) {
            return k.clone();
        }
        let parent = p
            .parent
            .and_then(|pp| by_pid.get(&pp).copied())
            // a parent that started after its child is a reused pid, not the parent
            .filter(|pp| pp.pid != p.pid && pp.start_time <= p.start_time && pp.pid > 1);
        let k = if os == Os::Macos
            && let Some(b) = p.exe.as_deref().and_then(outer_bundle)
        {
            format!("app:{}", b.display())
        } else if depth < 64
            && let Some(pp) = parent
            && (HELPER_HOSTS.contains(&binary_of(p, os).as_str()) || same_exe(p, pp, os))
        {
            key_of(pp, by_pid, keys, os, depth + 1)
        } else if let Some(e) = &p.exe {
            let s = e.display().to_string();
            format!("exe:{}", if os == Os::Linux { s } else { s.to_lowercase() })
        } else {
            format!("name:{}", p.name)
        };
        keys.insert(p.pid, k.clone());
        k
    }

    for p in procs {
        key_of(p, &by_pid, &mut keys, os, 0);
    }

    let mut members: HashMap<String, Vec<&Proc>> = HashMap::new();
    for p in procs {
        members.entry(keys[&p.pid].clone()).or_default().push(p);
    }

    let mut apps: Vec<AppGroup> = members
        .into_iter()
        .map(|(key, ps)| {
            // Main process: the one whose parent is outside the group; the
            // oldest wins if there are several (e.g. two Chrome profiles).
            let start: HashMap<u32, u64> = ps.iter().map(|p| (p.pid, p.start_time)).collect();
            let main = ps
                .iter()
                // parent outside the group, or a reused pid that started later
                .filter(|p| {
                    p.parent
                        .and_then(|pp| start.get(&pp))
                        .is_none_or(|&ps| ps > p.start_time)
                })
                .min_by_key(|p| (p.start_time, p.pid))
                .or_else(|| ps.iter().min_by_key(|p| (p.start_time, p.pid)))
                .copied()
                .expect("group has members");
            let bundle_path = if os == Os::Macos {
                main.exe.as_deref().and_then(outer_bundle)
            } else {
                None
            };
            let bundle = bundle_path.as_ref().and_then(|b| {
                b.file_name()
                    .map(|n| n.to_string_lossy().trim_end_matches(".app").to_string())
            });
            let name = bundle.clone().unwrap_or_else(|| {
                main.exe
                    .as_deref()
                    .map(|e| stem(e, os))
                    .unwrap_or_else(|| main.name.clone())
            });
            let path = bundle_path
                .or_else(|| main.exe.clone())
                .map(|p| p.display().to_string());
            let mut processes: Vec<ProcSummary> = ps
                .iter()
                .map(|p| ProcSummary {
                    pid: p.pid,
                    name: p.name.clone(),
                    memory: p.memory,
                    cpu: p.cpu,
                })
                .collect();
            processes.sort_by(|a, b| b.memory.cmp(&a.memory).then(a.pid.cmp(&b.pid)));
            AppGroup {
                key,
                name,
                path,
                binary: binary_of(main, os),
                bundle,
                memory: ps.iter().map(|p| p.memory).sum(),
                cpu: ps.iter().map(|p| p.cpu).sum(),
                main_pid: main.pid,
                main_start: main.start_time,
                own_user: main.own_user,
                process_count: processes.len(),
                processes,
            }
        })
        .collect();
    apps.sort_by(|a, b| b.memory.cmp(&a.memory).then(a.key.cmp(&b.key)));
    apps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(pid: u32, parent: u32, name: &str, exe: Option<&str>, mb: u64) -> Proc {
        Proc {
            pid,
            parent: (parent != 0).then_some(parent),
            name: name.into(),
            exe: exe.map(PathBuf::from),
            memory: mb * 1_000_000,
            cpu: 1.0,
            start_time: 1_000 + pid as u64,
            own_user: true,
        }
    }

    fn find<'a>(apps: &'a [AppGroup], name: &str) -> &'a AppGroup {
        apps.iter().find(|a| a.name == name).unwrap_or_else(|| {
            panic!(
                "{name} not found in {:#?}",
                apps.iter().map(|a| &a.name).collect::<Vec<_>>()
            )
        })
    }

    #[test]
    fn macos_helpers_join_their_bundle() {
        let chrome = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
        let helper = "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Versions/1/Helpers/Google Chrome Helper (Renderer).app/Contents/MacOS/Google Chrome Helper (Renderer)";
        let procs = vec![
            p(1, 0, "launchd", Some("/sbin/launchd"), 10),
            p(100, 1, "Google Chrome", Some(chrome), 400),
            p(
                101,
                100,
                "Google Chrome Helper (Renderer)",
                Some(helper),
                300,
            ),
            p(
                102,
                100,
                "Google Chrome Helper (Renderer)",
                Some(helper),
                200,
            ),
            // launched by launchd, still the same bundle
            p(103, 1, "Google Chrome Helper", Some(helper), 50),
            p(
                200,
                1,
                "Terminal",
                Some("/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal"),
                80,
            ),
            p(201, 200, "zsh", Some("/bin/zsh"), 5),
            p(202, 201, "node", Some("/opt/homebrew/bin/node"), 120),
        ];
        let apps = group(&procs, Os::Macos);
        let c = find(&apps, "Google Chrome");
        assert_eq!(c.processes.len(), 4);
        assert_eq!(c.memory, 950_000_000);
        assert_eq!(c.main_pid, 100);
        assert_eq!(c.bundle.as_deref(), Some("Google Chrome"));
        assert_eq!(c.path.as_deref(), Some("/Applications/Google Chrome.app"));
        // a shell and the program it runs are not the Terminal app
        assert_eq!(find(&apps, "Terminal").processes.len(), 1);
        assert_eq!(find(&apps, "node").processes.len(), 1);
        assert_eq!(find(&apps, "zsh").processes.len(), 1);
        assert_eq!(apps[0].name, "Google Chrome", "largest first");
    }

    #[test]
    fn windows_same_binary_children_and_webview_join_the_parent() {
        let chrome = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
        let teams = r"C:\Users\me\AppData\Local\Microsoft\Teams\ms-teams.exe";
        let webview =
            r"C:\Program Files (x86)\Microsoft\EdgeWebView\Application\131.0\msedgewebview2.exe";
        let procs = vec![
            p(4, 0, "System", None, 1),
            p(500, 4, "explorer.exe", Some(r"C:\Windows\explorer.exe"), 90),
            p(600, 500, "chrome.exe", Some(chrome), 300),
            p(601, 600, "chrome.exe", Some(chrome), 250),
            p(602, 601, "chrome.exe", Some(&chrome.to_uppercase()), 100),
            p(700, 500, "ms-teams.exe", Some(teams), 200),
            p(701, 700, "msedgewebview2.exe", Some(webview), 400),
            p(702, 701, "msedgewebview2.exe", Some(webview), 150),
        ];
        let apps = group(&procs, Os::Windows);
        let c = find(&apps, "chrome");
        assert_eq!(c.processes.len(), 3, "case-insensitive paths on Windows");
        assert_eq!(c.main_pid, 600);
        assert_eq!(c.binary, "chrome");
        let t = find(&apps, "ms-teams");
        assert_eq!(t.processes.len(), 3, "WebView2 belongs to Teams");
        assert_eq!(t.memory, 750_000_000);
        assert_eq!(apps[0].name, "ms-teams", "750 MB beats Chrome's 650 MB");
    }

    #[test]
    fn linux_groups_by_binary_and_name() {
        let procs = vec![
            p(1, 0, "systemd", Some("/usr/lib/systemd/systemd"), 12),
            p(2, 0, "kthreadd", None, 0),
            p(3, 2, "kworker/0:1", None, 0),
            p(900, 1, "firefox", Some("/usr/lib/firefox/firefox"), 500),
            p(
                901,
                900,
                "Isolated Web Co",
                Some("/usr/lib/firefox/firefox"),
                300,
            ),
            p(
                902,
                900,
                "Web Content",
                Some("/usr/lib/firefox/firefox"),
                200,
            ),
        ];
        let mut procs = procs;
        procs.push(p(950, 1, "memwise", Some("/usr/bin/memwise"), 150));
        procs.push(p(
            951,
            950,
            "WebKitWebProcess",
            Some("/usr/lib/x86_64-linux-gnu/webkit2gtk-4.1/WebKitWebProcess"),
            170,
        ));
        let apps = group(&procs, Os::Linux);
        assert_eq!(find(&apps, "firefox").processes.len(), 3);
        assert_eq!(
            find(&apps, "memwise").processes.len(),
            2,
            "WebKitGTK helpers join their app"
        );
        assert!(apps.iter().any(|a| a.key == "name:kthreadd"));
        assert!(apps.iter().any(|a| a.key == "name:kworker/0:1"));
    }

    #[test]
    fn pid_reuse_does_not_merge_unrelated_processes() {
        let exe = Some("/usr/bin/python3");
        let mut parent = p(50, 0, "python3", exe, 10);
        parent.start_time = 9_999; // started *after* the child: a reused pid
        let child = p(60, 50, "python3", exe, 10);
        let apps = group(&[parent, child], Os::Linux);
        assert_eq!(apps.len(), 1, "same binary still groups by exe");
        assert_eq!(apps[0].processes.len(), 2);
        assert_eq!(apps[0].main_pid, 60, "oldest process is main");
    }

    #[test]
    fn parent_cycles_terminate() {
        let exe = Some("/usr/bin/odd");
        let a = p(10, 11, "odd", exe, 1);
        let mut b = p(11, 10, "odd", exe, 1);
        b.start_time = a.start_time;
        let apps = group(&[a, b], Os::Linux);
        assert_eq!(apps.iter().map(|a| a.processes.len()).sum::<usize>(), 2);
    }

    #[test]
    fn helpers_and_bundles() {
        assert_eq!(
            outer_bundle(Path::new(
                "/Applications/Slack.app/Contents/Frameworks/Slack Helper.app/Contents/MacOS/Slack Helper"
            )),
            Some(PathBuf::from("/Applications/Slack.app"))
        );
        assert_eq!(outer_bundle(Path::new("/usr/bin/node")), None);
        // Same text on every OS, including Windows where PathBuf uses '\\'.
        assert_eq!(
            outer_bundle(Path::new(
                "/Applications/Google Chrome.app/Contents/MacOS/x"
            ))
            .unwrap()
            .to_string_lossy(),
            "/Applications/Google Chrome.app"
        );
        assert_eq!(
            outer_bundle(Path::new("/Applications/.app/x"))
                .unwrap()
                .to_string_lossy(),
            "/Applications/.app"
        );
        let w = p(1, 0, "x", Some(r"C:\a\MsEdgeWebView2.EXE"), 1);
        assert_eq!(binary_of(&w, Os::Windows), "msedgewebview2");
        let n = p(1, 0, "node", Some("/usr/bin/node"), 1);
        assert_eq!(binary_of(&n, Os::Linux), "node");
    }
}
