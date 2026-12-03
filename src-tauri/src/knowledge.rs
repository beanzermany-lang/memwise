//! Plain-language knowledge about processes, from `data/processes.toml`.

use crate::group::{AppGroup, Os};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const PROCESSES_TOML: &str = include_str!("../data/processes.toml");

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Browser,
    Dev,
    Chat,
    Media,
    Work,
    Background,
    App,
    System,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum QuitPolicy {
    Safe,
    Careful,
    Never,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    #[serde(rename = "match")]
    pub matches: Vec<String>,
    pub name: Option<String>,
    pub category: Category,
    pub description: String,
    pub quit: QuitPolicy,
    pub tip: Option<String>,
    #[serde(default)]
    pub os: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct File {
    process: Vec<Entry>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppView {
    #[serde(flatten)]
    pub group: AppGroup,
    pub display_name: String,
    pub category: Category,
    pub description: Option<String>,
    pub quit: QuitPolicy,
    pub tip: Option<String>,
    /// True when the knowledge base has an entry for this app.
    pub known: bool,
    /// Set by the guard: whether memwise will offer to quit it.
    pub can_quit: bool,
    /// Why quitting is not offered, in plain language.
    pub quit_blocked: Option<String>,
}

#[derive(Debug)]
pub struct Knowledge {
    entries: Vec<Entry>,
    index: HashMap<String, usize>,
}

fn os_name(os: Os) -> &'static str {
    match os {
        Os::Macos => "macos",
        Os::Windows => "windows",
        Os::Linux => "linux",
    }
}

impl Knowledge {
    pub fn parse(src: &str, os: Os) -> Result<Knowledge, String> {
        let file: File = toml::from_str(src).map_err(|e| e.to_string())?;
        validate(&file.process)?;
        let entries: Vec<Entry> = file
            .process
            .into_iter()
            .filter(|e| e.os.is_empty() || e.os.iter().any(|o| o == os_name(os)))
            .collect();
        let mut index = HashMap::new();
        for (i, e) in entries.iter().enumerate() {
            for m in &e.matches {
                index.entry(m.to_lowercase()).or_insert(i);
            }
        }
        Ok(Knowledge { entries, index })
    }

    pub fn builtin(os: Os) -> Knowledge {
        Knowledge::parse(PROCESSES_TOML, os).expect("data/processes.toml is validated by tests")
    }

    pub fn lookup(&self, g: &AppGroup) -> Option<&Entry> {
        // "python3.13" → "python": drop a trailing version as a last resort.
        let unversioned = g
            .binary
            .trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '-')
            .to_string();
        let candidates = [
            g.bundle.as_deref().map(str::to_lowercase),
            Some(g.binary.clone()),
            Some(g.name.to_lowercase()),
            (!unversioned.is_empty()).then_some(unversioned),
        ];
        candidates
            .iter()
            .flatten()
            .find_map(|c| self.index.get(c))
            .map(|&i| &self.entries[i])
    }

    /// Add names, categories and descriptions. `can_quit` starts false; the
    /// guard decides it afterwards.
    pub fn enrich(&self, groups: Vec<AppGroup>) -> Vec<AppView> {
        groups
            .into_iter()
            .map(|g| {
                let entry = self.lookup(&g);
                let fallback_category = if g.own_user && !looks_like_system(g.path.as_deref()) {
                    Category::App
                } else {
                    Category::System
                };
                AppView {
                    display_name: entry
                        .and_then(|e| e.name.clone())
                        .unwrap_or_else(|| g.name.clone()),
                    category: entry.map(|e| e.category).unwrap_or(fallback_category),
                    description: entry.map(|e| e.description.clone()),
                    quit: entry.map(|e| e.quit).unwrap_or(if g.own_user {
                        QuitPolicy::Safe
                    } else {
                        QuitPolicy::Never
                    }),
                    tip: entry.and_then(|e| e.tip.clone()),
                    known: entry.is_some(),
                    can_quit: false,
                    quit_blocked: None,
                    group: g,
                }
            })
            .collect()
    }
}

/// Executables in operating-system folders.
pub fn looks_like_system(path: Option<&str>) -> bool {
    let Some(p) = path else { return false };
    let lower = p.replace('\\', "/").to_lowercase();
    // Apple's own apps (Music, Photos, Terminal, Safari in its cryptex) live
    // under /System but are ordinary apps the user can quit.
    if lower.contains("/applications/") && lower.contains(".app") {
        return false;
    }
    [
        "/system/",
        "/usr/libexec/",
        "/usr/sbin/",
        "/sbin/",
        "/usr/lib/systemd/",
        "c:/windows/",
    ]
    .iter()
    .any(|d| lower.starts_with(d))
}

fn validate(entries: &[Entry]) -> Result<(), String> {
    let mut seen: HashMap<(String, String), usize> = HashMap::new();
    for (i, e) in entries.iter().enumerate() {
        let label = e.matches.first().cloned().unwrap_or_default();
        let err = |m: &str| Err(format!("process entry {} ({label}): {m}", i + 1));
        if e.matches.is_empty() {
            return err("needs at least one name in match");
        }
        if e.description.trim().is_empty() || e.description.len() > 220 {
            return err("description must be 1–220 characters");
        }
        if e.tip.as_ref().is_some_and(|t| t.len() > 200) {
            return err("tip must be at most 200 characters");
        }
        for o in &e.os {
            if !["macos", "windows", "linux"].contains(&o.as_str()) {
                return err("os must be macos, windows or linux");
            }
        }
        if e.category == Category::System && e.quit == QuitPolicy::Safe {
            return err("system processes can't be marked safe to quit");
        }
        let oses: Vec<String> = if e.os.is_empty() {
            vec!["macos".into(), "windows".into(), "linux".into()]
        } else {
            e.os.clone()
        };
        for m in &e.matches {
            if m.trim().is_empty() || m.to_lowercase().ends_with(".exe") {
                return err("match names are program names without .exe");
            }
            for o in &oses {
                // The same name twice in one entry ("Firefox"/"firefox") is fine.
                if let Some(prev) = seen.insert((o.clone(), m.to_lowercase()), i)
                    && prev != i
                {
                    return err(&format!("\"{m}\" is already listed in entry {}", prev + 1));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group::{Proc, group};
    use std::path::PathBuf;

    fn proc(pid: u32, name: &str, exe: &str, own: bool) -> Proc {
        Proc {
            pid,
            parent: None,
            name: name.into(),
            exe: Some(PathBuf::from(exe)),
            memory: 100,
            cpu: 0.0,
            start_time: 1,
            own_user: own,
        }
    }

    #[test]
    fn builtin_knowledge_is_valid_on_every_os() {
        for os in [Os::Macos, Os::Windows, Os::Linux] {
            let k = Knowledge::builtin(os);
            assert!(k.entries.len() > 20, "{os:?}");
        }
    }

    #[test]
    fn validation_catches_mistakes() {
        let base = r#"
            [[process]]
            match = ["foo"]
            category = "app"
            description = "d"
            quit = "safe"
        "#;
        assert!(Knowledge::parse(base, Os::Linux).is_ok());
        let dup = format!("{base}{base}");
        assert!(
            Knowledge::parse(&dup, Os::Linux)
                .unwrap_err()
                .contains("already listed")
        );
        let exe = base.replace("\"foo\"", "\"foo.exe\"");
        assert!(Knowledge::parse(&exe, Os::Linux).is_err());
        let sys_safe = base.replace("\"app\"", "\"system\"");
        assert!(
            Knowledge::parse(&sys_safe, Os::Linux)
                .unwrap_err()
                .contains("system")
        );
        let unknown = format!("{base}\nnope = 1\n");
        assert!(Knowledge::parse(&unknown, Os::Linux).is_err());
        let bad_cat = base.replace("\"app\"", "\"games\"");
        assert!(Knowledge::parse(&bad_cat, Os::Linux).is_err());
    }

    #[test]
    fn enriches_by_bundle_binary_or_name() {
        let k = Knowledge::builtin(Os::Macos);
        let procs = vec![
            proc(
                10,
                "Google Chrome",
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                true,
            ),
            proc(11, "kernel_task", "/kernel_task", false),
            proc(12, "mystery", "/Users/me/bin/mystery", true),
            proc(13, "launchd-helper", "/usr/libexec/launchd-helper", true),
        ];
        let apps = k.enrich(group(&procs, Os::Macos));
        let by = |n: &str| apps.iter().find(|a| a.group.name == n).unwrap();
        let chrome = by("Google Chrome");
        assert_eq!(chrome.category, Category::Browser);
        assert!(chrome.known && chrome.tip.is_some());
        let kt = by("kernel_task");
        assert_eq!(
            (kt.category, kt.quit),
            (Category::System, QuitPolicy::Never)
        );
        assert_eq!(kt.display_name, "macOS kernel");
        let py = k.enrich(group(
            &[proc(20, "python3.13", "/usr/bin/python3.13", true)],
            Os::Macos,
        ));
        assert_eq!(py[0].display_name, "Python");
        let m = by("mystery");
        assert_eq!(
            (m.category, m.quit, m.known),
            (Category::App, QuitPolicy::Safe, false)
        );
        assert_eq!(by("launchd-helper").category, Category::System);
    }

    #[test]
    fn windows_names_and_os_filter() {
        let k = Knowledge::builtin(Os::Windows);
        let procs = vec![
            proc(
                1,
                "WINWORD.EXE",
                r"C:\Program Files\Microsoft Office\root\Office16\WINWORD.EXE",
                true,
            ),
            proc(2, "svchost.exe", r"C:\Windows\System32\svchost.exe", false),
        ];
        let apps = k.enrich(group(&procs, Os::Windows));
        let word = apps.iter().find(|a| a.group.binary == "winword").unwrap();
        assert_eq!(word.display_name, "Microsoft Word");
        let svc = apps.iter().find(|a| a.group.binary == "svchost").unwrap();
        assert_eq!(svc.quit, QuitPolicy::Never);
        // macOS-only entries don't apply on Windows
        assert!(
            !Knowledge::builtin(Os::Windows)
                .index
                .contains_key("windowserver")
        );
    }

    #[test]
    fn system_folders() {
        assert!(looks_like_system(Some(
            "/System/Library/CoreServices/Dock.app"
        )));
        assert!(looks_like_system(Some(r"C:\Windows\System32\svchost.exe")));
        assert!(!looks_like_system(Some("/Applications/Slack.app")));
        assert!(!looks_like_system(Some(
            "/System/Applications/Music.app/Contents/MacOS/Music"
        )));
        assert!(!looks_like_system(Some(
            "/System/Volumes/Preboot/Cryptexes/App/System/Applications/Safari.app/Contents/MacOS/Safari"
        )));
        assert!(!looks_like_system(None));
    }
}
