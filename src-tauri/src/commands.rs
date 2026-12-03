//! Thin Tauri command layer. All logic lives in the other modules.

use crate::control;
use crate::group::Os;
use crate::guard::{Blocked, Guard};
use crate::knowledge::Knowledge;
use crate::monitor::Monitor;
use crate::snapshot::{self, Snapshot};
use std::sync::{Arc, Mutex};
use tauri::State;

pub struct Inner {
    pub monitor: Monitor,
    pub knowledge: Knowledge,
    pub os: Os,
    pub guard: Option<Guard>,
    pub last: Option<Snapshot>,
}

#[derive(Clone)]
pub struct AppState(pub Arc<Mutex<Inner>>);

impl AppState {
    pub fn new() -> Result<AppState, String> {
        let os = Os::current();
        Ok(AppState(Arc::new(Mutex::new(Inner {
            monitor: Monitor::new()?,
            knowledge: Knowledge::builtin(os),
            os,
            guard: None,
            last: None,
        }))))
    }
}

/// Refresh everything and return a new snapshot.
pub fn take_snapshot(inner: &mut Inner) -> Result<Snapshot, String> {
    let (machine, procs) = inner.monitor.refresh();
    let me = inner
        .monitor
        .my_pid()
        .ok_or("memwise can't find its own process")?;
    let guard = Guard::new(me, &procs);
    let snap = snapshot::build(machine, &procs, &inner.knowledge, &guard, inner.os);
    inner.guard = Some(guard);
    inner.last = Some(snap.clone());
    Ok(snap)
}

#[tauri::command]
pub async fn snapshot(state: State<'_, AppState>) -> Result<Snapshot, String> {
    let shared = state.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut inner = shared.lock().map_err(|_| "state poisoned".to_string())?;
        take_snapshot(&mut inner)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn quit_app(
    state: State<'_, AppState>,
    key: String,
    pid: u32,
    start: u64,
) -> Result<String, String> {
    let shared = state.0.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut inner = shared.lock().map_err(|_| "state poisoned".to_string())?;
        let app = inner
            .last
            .as_ref()
            .and_then(|s| s.apps.iter().find(|a| a.group.key == key))
            .cloned()
            .ok_or_else(|| Blocked::Gone.to_string())?;
        if app.group.main_pid != pid {
            return Err(Blocked::Restarted.to_string());
        }
        let live = inner.monitor.identity(pid);
        let os = inner.os;
        inner
            .guard
            .as_ref()
            .ok_or("No snapshot yet")?
            .check_live(&app, live.as_ref(), start, os)
            .map_err(|b| b.to_string())?;
        control::quit(&app, &mut inner.monitor, os)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// End to end on a throwaway `sleep` process this test starts itself.
    #[test]
    fn quits_a_process_it_is_allowed_to_and_refuses_itself() {
        let mut child = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .expect("start sleep");
        let pid = child.id();
        let state = AppState::new().unwrap();
        let mut inner = state.0.lock().unwrap();
        let snap = take_snapshot(&mut inner).unwrap();

        let app = snap
            .apps
            .iter()
            .find(|a| a.group.main_pid == pid)
            .expect("sleep is listed")
            .clone();
        assert!(app.can_quit, "{:?}", app.quit_blocked);

        // A stale start time is refused (pid reuse protection).
        let live = inner.monitor.identity(pid);
        let guard = inner.guard.take().unwrap();
        let os = inner.os;
        assert_eq!(
            guard.check_live(&app, live.as_ref(), app.group.main_start + 1, os),
            Err(Blocked::Restarted)
        );
        guard
            .check_live(&app, live.as_ref(), app.group.main_start, os)
            .unwrap();
        let msg = control::quit(&app, &mut inner.monitor, os).unwrap();
        assert!(msg.contains("quit"));
        let status = child.wait().unwrap();
        assert!(!status.success(), "sleep was stopped by SIGTERM");

        // memwise itself is never quittable.
        let me = inner.monitor.my_pid().unwrap();
        let mine = snap
            .apps
            .iter()
            .find(|a| a.group.processes.iter().any(|p| p.pid == me))
            .unwrap();
        assert_eq!(guard.check_app(mine), Err(Blocked::Itself));
    }
}
