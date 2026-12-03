//! Reads processes and memory through one long-lived `sysinfo::System`.
//! Keeping it alive between snapshots is what makes CPU usage meaningful.

use crate::group::Proc;
use serde::Serialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Clone, Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Machine {
    pub total_memory: u64,
    pub used_memory: u64,
    pub available_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,
    pub cpu_count: usize,
    /// Whole-machine CPU use, 0–100.
    pub cpu_usage: f32,
    pub process_count: usize,
}

pub struct Monitor {
    sys: System,
    me: Option<Pid>,
}

impl Monitor {
    pub fn new() -> Result<Monitor, String> {
        let mut sys =
            System::new().map_err(|e| format!("cannot read system information: {e:?}"))?;
        // Prime CPU counters so the first real snapshot has deltas.
        sys.refresh_cpu_usage();
        Ok(Monitor {
            sys,
            me: sysinfo::get_current_pid().ok(),
        })
    }

    pub fn my_pid(&self) -> Option<u32> {
        self.me.map(|p| p.as_u32())
    }

    pub fn refresh(&mut self) -> (Machine, Vec<Proc>) {
        self.sys.refresh_memory();
        self.sys.refresh_cpu_usage();
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing()
                .with_memory()
                .with_cpu()
                .with_exe(UpdateKind::OnlyIfNotSet)
                .with_user(UpdateKind::OnlyIfNotSet)
                .without_tasks(),
        );
        let my_user = self
            .me
            .and_then(|pid| self.sys.process(pid))
            .and_then(|p| p.user_id().cloned());

        let procs: Vec<Proc> = self
            .sys
            .processes()
            .values()
            .map(|p| Proc {
                pid: p.pid().as_u32(),
                parent: p.parent().map(|pp| pp.as_u32()),
                name: p.name().to_string_lossy().into_owned(),
                exe: p.exe().map(|e| e.to_path_buf()),
                memory: p.memory(),
                cpu: p.cpu_usage(),
                start_time: p.start_time(),
                own_user: my_user.is_some() && p.user_id() == my_user.as_ref(),
            })
            .collect();

        let machine = Machine {
            total_memory: self.sys.total_memory(),
            used_memory: self.sys.used_memory(),
            available_memory: self.sys.available_memory(),
            total_swap: self.sys.total_swap(),
            used_swap: self.sys.used_swap(),
            cpu_count: self.sys.cpus().len().max(1),
            cpu_usage: self.sys.global_cpu_usage(),
            process_count: procs.len(),
        };
        (machine, procs)
    }

    /// Current (pid, start time) of a process, if it still exists.
    pub fn identity(&mut self, pid: u32) -> Option<Proc> {
        let p = Pid::from_u32(pid);
        self.sys.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[p]),
            true,
            ProcessRefreshKind::nothing()
                .with_exe(UpdateKind::OnlyIfNotSet)
                .with_user(UpdateKind::OnlyIfNotSet),
        );
        let my_user = self
            .me
            .and_then(|pid| self.sys.process(pid))
            .and_then(|p| p.user_id().cloned());
        self.sys.process(p).map(|q| Proc {
            pid,
            parent: q.parent().map(|pp| pp.as_u32()),
            name: q.name().to_string_lossy().into_owned(),
            exe: q.exe().map(|e| e.to_path_buf()),
            memory: q.memory(),
            cpu: q.cpu_usage(),
            start_time: q.start_time(),
            own_user: my_user.is_some() && q.user_id() == my_user.as_ref(),
        })
    }

    /// Ask a process to stop the polite way (SIGTERM). Unix only.
    #[cfg(unix)]
    pub fn terminate(&mut self, pid: u32) -> Result<(), String> {
        let p = Pid::from_u32(pid);
        let proc = self
            .sys
            .process(p)
            .ok_or("The process has already exited.")?;
        match proc.kill_with(sysinfo::Signal::Term) {
            Some(true) => Ok(()),
            Some(false) => Err("The system refused to send the quit signal.".into()),
            None => Err("Quitting is not supported on this system.".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group::{Os, group};

    /// Reads the real process table (never changes anything).
    #[test]
    fn sees_itself_and_groups_the_machine() {
        let mut m = Monitor::new().unwrap();
        let (machine, procs) = m.refresh();
        assert!(machine.total_memory > 0);
        assert!(machine.used_memory <= machine.total_memory);
        assert!(machine.cpu_count >= 1);
        let me = m.my_pid().unwrap();
        let mine = procs
            .iter()
            .find(|p| p.pid == me)
            .expect("own process listed");
        assert!(mine.own_user);
        assert!(mine.memory > 0);
        let apps = group(&procs, Os::current());
        let total: usize = apps.iter().map(|a| a.processes.len()).sum();
        assert_eq!(total, procs.len(), "every process lands in exactly one app");
        assert!(
            m.identity(me)
                .is_some_and(|p| p.start_time == mine.start_time)
        );
        assert!(m.identity(u32::MAX - 7).is_none());
    }
}
