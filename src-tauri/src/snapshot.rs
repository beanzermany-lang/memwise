//! One complete picture for the UI: machine totals, apps and findings.

use crate::group::{Os, Proc, group};
use crate::guard::Guard;
use crate::insights::{self, Insight};
use crate::knowledge::{AppView, Knowledge};
use crate::monitor::Machine;
use serde::Serialize;

/// Processes listed per app; the rest are summed into the totals only.
const MAX_PROCESSES: usize = 40;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub machine: Machine,
    pub apps: Vec<AppView>,
    pub insights: Vec<Insight>,
    pub taken_at: u64,
}

pub fn build(machine: Machine, procs: &[Proc], k: &Knowledge, guard: &Guard, os: Os) -> Snapshot {
    let mut apps = k.enrich(group(procs, os));
    for a in &mut apps {
        match guard.check_app(a) {
            Ok(()) => a.can_quit = true,
            Err(b) => a.quit_blocked = Some(b.to_string()),
        }
        a.group.process_count = a.group.processes.len();
        a.group.processes.truncate(MAX_PROCESSES);
    }
    let insights = insights::analyze(&machine, &apps);
    Snapshot {
        machine,
        apps,
        insights,
        taken_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::monitor::Monitor;

    #[test]
    fn real_machine_snapshot_is_consistent() {
        let mut m = Monitor::new().unwrap();
        let (machine, procs) = m.refresh();
        let me = m.my_pid().unwrap();
        let guard = Guard::new(me, &procs);
        let os = Os::current();
        let s = build(machine, &procs, &Knowledge::builtin(os), &guard, os);
        let total: usize = s.apps.iter().map(|a| a.group.process_count).sum();
        assert_eq!(total, procs.len());
        assert!(!s.insights.is_empty());
        // memwise (this test binary) is never offered for quitting
        let mine = s
            .apps
            .iter()
            .find(|a| a.group.processes.iter().any(|p| p.pid == me))
            .unwrap();
        assert!(!mine.can_quit);
        assert!(mine.quit_blocked.is_some());
        assert!(
            s.apps
                .iter()
                .all(|a| a.can_quit != a.quit_blocked.is_some())
        );
        let json = serde_json::to_string(&s).unwrap();
        assert!(json.contains("\"displayName\"") && json.contains("\"canQuit\""));
    }
}
