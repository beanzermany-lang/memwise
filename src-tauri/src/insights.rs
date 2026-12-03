//! "Why is my computer slow?" — a few plain-language findings per snapshot.

use crate::knowledge::{AppView, Category};
use crate::monitor::Machine;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Warn,
    Info,
    Ok,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Insight {
    pub level: Level,
    pub title: String,
    pub detail: String,
    /// The app this is about, so the UI can select it.
    pub app_key: Option<String>,
}

/// Binary gigabyte, so a 16 GB machine reads "16 GB" like the OS shows it.
const GB: f64 = 1_073_741_824.0;
const MAX: usize = 4;

fn gb(b: u64) -> String {
    let v = b as f64 / GB;
    if v >= 10.0 {
        format!("{v:.0} GB")
    } else {
        format!("{v:.1} GB")
    }
}

/// Binaries whose high CPU is temporary background work.
const SETTLES_DOWN: &[&str] = &[
    "mds",
    "mds_stores",
    "mdworker",
    "mdworker_shared",
    "photoanalysisd",
    "mediaanalysisd",
    "searchindexer",
    "searchprotocolhost",
    "msmpeng",
    "tracker-miner-fs-3",
    "baloo_file",
    "backupd",
];

pub fn analyze(m: &Machine, apps: &[AppView]) -> Vec<Insight> {
    let mut out: Vec<Insight> = vec![];
    let total = m.total_memory.max(1);
    let used_share = m.used_memory as f64 / total as f64;
    let ncpu = m.cpu_count.max(1) as f32;

    if used_share >= 0.9 {
        out.push(Insight {
            level: Level::Warn,
            title: "Memory is almost full".into(),
            detail: format!(
                "{} of {} is in use. When memory runs out, the computer moves data to disk and everything slows down.",
                gb(m.used_memory),
                gb(m.total_memory)
            ),
            app_key: None,
        });
    }
    if m.used_swap as f64 > 2.0 * GB {
        out.push(Insight {
            level: if used_share >= 0.8 { Level::Warn } else { Level::Info },
            title: format!("{} is swapped to disk", gb(m.used_swap)),
            detail: "Parts of open apps were moved to disk to make room. Switching to them can feel slow. Quitting a large app you don't need frees memory right away.".into(),
            app_key: None,
        });
    }

    // The biggest app that the user could actually do something about.
    if let Some(top) = apps
        .iter()
        .filter(|a| a.category != Category::System)
        .max_by_key(|a| a.group.memory)
    {
        let share = top.group.memory as f64 / total as f64;
        if share >= 0.2 {
            out.push(Insight {
                level: if used_share >= 0.8 {
                    Level::Warn
                } else {
                    Level::Info
                },
                title: format!(
                    "{} uses {} ({:.0}% of memory)",
                    top.display_name,
                    gb(top.group.memory),
                    share * 100.0
                ),
                detail: top.tip.clone().unwrap_or_else(|| {
                    "If you're not using it right now, quitting it frees that memory.".into()
                }),
                app_key: Some(top.group.key.clone()),
            });
        }
    }

    for a in apps {
        let share = a.group.cpu / ncpu;
        if share < 40.0 {
            continue;
        }
        let temporary = SETTLES_DOWN.contains(&a.group.binary.as_str());
        out.push(Insight {
            level: if temporary { Level::Info } else { Level::Warn },
            title: format!("{} is using {:.0}% of the processor", a.display_name, share),
            detail: if temporary {
                a.tip
                    .clone()
                    .unwrap_or_else(|| "This is background work that settles down on its own.".into())
            } else {
                a.tip.clone().unwrap_or_else(|| {
                    "That makes the computer warm and slow. If you're not using it, quitting it helps."
                        .into()
                })
            },
            app_key: Some(a.group.key.clone()),
        });
    }

    for a in apps.iter().filter(|a| a.category == Category::Browser) {
        let n = a.group.processes.len();
        if n >= 30 {
            out.push(Insight {
                level: Level::Info,
                title: format!("{} runs {n} processes", a.display_name),
                detail: "Browsers use one process per tab and extension. Closing tabs is the quickest way to free memory.".into(),
                app_key: Some(a.group.key.clone()),
            });
        }
    }

    out.sort_by_key(|i| i.level);
    out.dedup_by(|a, b| a.app_key.is_some() && a.app_key == b.app_key);
    out.truncate(MAX);
    if out.is_empty() {
        out.push(Insight {
            level: Level::Ok,
            title: "Nothing is slowing your computer down".into(),
            detail: format!(
                "{} of {} memory in use and the processor is mostly idle.",
                gb(m.used_memory),
                gb(m.total_memory)
            ),
            app_key: None,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group::{Os, Proc, group};
    use crate::knowledge::Knowledge;
    use std::path::PathBuf;

    fn machine(used_gb: f64, swap_gb: f64) -> Machine {
        Machine {
            total_memory: (16.0 * GB) as u64,
            used_memory: (used_gb * GB) as u64,
            available_memory: 0,
            total_swap: (8.0 * GB) as u64,
            used_swap: (swap_gb * GB) as u64,
            cpu_count: 8,
            cpu_usage: 10.0,
            process_count: 0,
        }
    }

    fn apps(list: &[(u32, &str, &str, f64, f32, usize)]) -> Vec<AppView> {
        // (pid, name, exe, GB, cpu% of one core, process count)
        let mut procs = vec![];
        for &(pid, name, exe, gbs, cpu, n) in list {
            for i in 0..n as u32 {
                procs.push(Proc {
                    pid: pid + i,
                    parent: if i == 0 { None } else { Some(pid) },
                    name: name.into(),
                    exe: Some(PathBuf::from(exe)),
                    memory: (gbs * GB / n as f64) as u64,
                    cpu: cpu / n as f32,
                    start_time: 1 + i as u64,
                    own_user: true,
                });
            }
        }
        Knowledge::builtin(Os::Linux).enrich(group(&procs, Os::Linux))
    }

    #[test]
    fn quiet_machine_says_so() {
        let a = apps(&[(100, "firefox", "/usr/lib/firefox/firefox", 1.0, 5.0, 4)]);
        let out = analyze(&machine(5.0, 0.0), &a);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].level, Level::Ok);
    }

    #[test]
    fn full_memory_points_at_the_biggest_app_with_its_tip() {
        let a = apps(&[
            (100, "chrome", "/opt/google/chrome/chrome", 6.0, 20.0, 40),
            (500, "slack", "/usr/bin/slack", 1.0, 1.0, 3),
        ]);
        let out = analyze(&machine(15.0, 3.0), &a);
        assert_eq!(out[0].title, "Memory is almost full");
        let chrome = out
            .iter()
            .find(|i| i.title.starts_with("Google Chrome uses"))
            .unwrap();
        assert_eq!(chrome.level, Level::Warn);
        assert!(chrome.detail.contains("Memory Saver"));
        assert!(out.iter().any(|i| i.title.contains("swapped to disk")));
        assert!(out.len() <= MAX);
    }

    #[test]
    fn cpu_hogs_and_temporary_indexing() {
        let a = apps(&[
            (100, "node", "/usr/bin/node", 0.5, 400.0, 1),
            (
                200,
                "tracker-miner-fs-3",
                "/usr/libexec/tracker-miner-fs-3",
                0.2,
                350.0,
                1,
            ),
        ]);
        let out = analyze(&machine(6.0, 0.0), &a);
        let node = out.iter().find(|i| i.title.starts_with("Node.js")).unwrap();
        assert_eq!(node.level, Level::Warn);
        assert!(node.title.contains("50%"), "{}", node.title);
        let idx = out
            .iter()
            .find(|i| i.title.starts_with("File search"))
            .unwrap();
        assert_eq!(idx.level, Level::Info);
        assert!(out.iter().position(|i| i == node) < out.iter().position(|i| i == idx));
    }
}
