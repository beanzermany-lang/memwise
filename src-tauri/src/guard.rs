//! Decides which apps memwise may ask to quit. Hard rules live here, in
//! code; `processes.toml` can only make memwise more careful, never less.

use crate::group::{Os, Proc, binary_of};
use crate::knowledge::{AppView, Category, QuitPolicy, looks_like_system};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocked {
    Gone,
    Restarted,
    Itself,
    StartedMemwise,
    OtherUser,
    CoreSystem,
    SystemFolder,
    Policy,
}

impl std::fmt::Display for Blocked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Blocked::Gone => "It has already quit.",
            Blocked::Restarted => "It restarted since this list was made. Try again.",
            Blocked::Itself => "That's memwise itself.",
            Blocked::StartedMemwise => {
                "memwise was opened from this app, so quitting it would close memwise too."
            }
            Blocked::OtherUser => {
                "It runs as another user, usually the system, so memwise leaves it alone."
            }
            Blocked::CoreSystem => "It's part of the operating system.",
            Blocked::SystemFolder => "It runs from a system folder.",
            Blocked::Policy => "Quitting it would break something the system needs.",
        })
    }
}

/// Programs memwise never asks to quit, whatever any data file says.
const NEVER: &[&str] = &[
    // macOS
    "kernel_task",
    "launchd",
    "windowserver",
    "loginwindow",
    "systemuiserver",
    "dock",
    "finder",
    "controlcenter",
    "notificationcenter",
    "coreaudiod",
    // Windows (closing the shell window opens the shut-down dialog)
    "system",
    "registry",
    "secure system",
    "memory compression",
    "smss",
    "csrss",
    "wininit",
    "winlogon",
    "services",
    "lsass",
    "lsaiso",
    "svchost",
    "dwm",
    "explorer",
    "fontdrvhost",
    "sihost",
    "ctfmon",
    // Linux
    "init",
    "systemd",
    "xorg",
    "xwayland",
    "gnome-shell",
    "plasmashell",
    "kwin_wayland",
    "kwin_x11",
    "mutter",
    "gdm",
    "sddm",
    "lightdm",
    "dbus-daemon",
    "dbus-broker",
    "pipewire",
    "wireplumber",
    "pulseaudio",
    "networkmanager",
    "polkitd",
];

pub struct Guard {
    my_pid: u32,
    /// Processes that started memwise (its parent, grandparent, …).
    my_ancestors: Vec<u32>,
}

impl Guard {
    pub fn new(my_pid: u32, procs: &[Proc]) -> Guard {
        let mut my_ancestors = vec![];
        let mut cur = procs
            .iter()
            .find(|p| p.pid == my_pid)
            .and_then(|p| p.parent);
        while let Some(pid) = cur {
            if my_ancestors.contains(&pid) || my_ancestors.len() > 64 {
                break;
            }
            my_ancestors.push(pid);
            cur = procs.iter().find(|p| p.pid == pid).and_then(|p| p.parent);
        }
        Guard {
            my_pid,
            my_ancestors,
        }
    }

    /// Whether to offer "Quit" for an app in a snapshot.
    pub fn check_app(&self, app: &AppView) -> Result<(), Blocked> {
        let g = &app.group;
        if g.processes.iter().any(|p| p.pid == self.my_pid) || g.binary == "memwise" {
            return Err(Blocked::Itself);
        }
        if g.main_pid <= 4 || NEVER.contains(&g.binary.as_str()) {
            return Err(Blocked::CoreSystem);
        }
        if let Some(b) = &g.bundle
            && NEVER.contains(&b.to_lowercase().as_str())
        {
            return Err(Blocked::CoreSystem);
        }
        if self.my_ancestors.contains(&g.main_pid) {
            return Err(Blocked::StartedMemwise);
        }
        if !g.own_user {
            return Err(Blocked::OtherUser);
        }
        if looks_like_system(g.path.as_deref()) {
            return Err(Blocked::SystemFolder);
        }
        if app.category == Category::System || app.quit == QuitPolicy::Never {
            return Err(Blocked::Policy);
        }
        Ok(())
    }

    /// Check again right before quitting, against the live process.
    pub fn check_live(
        &self,
        app: &AppView,
        live: Option<&Proc>,
        expected_start: u64,
        os: Os,
    ) -> Result<(), Blocked> {
        self.check_app(app)?;
        let live = live.ok_or(Blocked::Gone)?;
        if live.pid != app.group.main_pid || live.start_time != expected_start {
            return Err(Blocked::Restarted);
        }
        if live.pid == self.my_pid {
            return Err(Blocked::Itself);
        }
        if !live.own_user {
            return Err(Blocked::OtherUser);
        }
        if NEVER.contains(&binary_of(live, os).as_str()) {
            return Err(Blocked::CoreSystem);
        }
        if looks_like_system(live.exe.as_deref().map(|e| e.to_string_lossy()).as_deref()) {
            return Err(Blocked::SystemFolder);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group::group;
    use crate::knowledge::Knowledge;
    use std::path::PathBuf;

    fn p(pid: u32, parent: u32, name: &str, exe: &str, own: bool) -> Proc {
        Proc {
            pid,
            parent: (parent != 0).then_some(parent),
            name: name.into(),
            exe: Some(PathBuf::from(exe)),
            memory: 1_000_000,
            cpu: 0.0,
            start_time: 100 + pid as u64,
            own_user: own,
        }
    }

    fn mac_world() -> Vec<Proc> {
        vec![
            p(1, 0, "launchd", "/sbin/launchd", false),
            p(
                90,
                1,
                "WindowServer",
                "/System/Library/PrivateFrameworks/SkyLight.framework/Resources/WindowServer",
                false,
            ),
            p(
                91,
                1,
                "Dock",
                "/System/Library/CoreServices/Dock.app/Contents/MacOS/Dock",
                true,
            ),
            p(
                92,
                1,
                "Finder",
                "/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder",
                true,
            ),
            p(
                93,
                1,
                "mds_stores",
                "/System/Library/Frameworks/CoreServices.framework/mds_stores",
                false,
            ),
            p(
                100,
                1,
                "Google Chrome",
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                true,
            ),
            p(
                200,
                1,
                "Terminal",
                "/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal",
                true,
            ),
            p(201, 200, "zsh", "/bin/zsh", true),
            p(
                300,
                201,
                "memwise",
                "/Users/me/memwise/target/debug/memwise",
                true,
            ),
            p(
                400,
                1,
                "Slack",
                "/Applications/Slack.app/Contents/MacOS/Slack",
                true,
            ),
            p(500, 1, "mystery", "/usr/local/bin/mystery", false),
            p(600, 1, "node", "/opt/homebrew/bin/node", true),
        ]
    }

    fn views(procs: &[Proc], os: Os) -> Vec<AppView> {
        Knowledge::builtin(os).enrich(group(procs, os))
    }

    fn verdict(apps: &[AppView], g: &Guard, name: &str) -> Result<(), Blocked> {
        let a = apps
            .iter()
            .find(|a| a.group.name == name)
            .unwrap_or_else(|| panic!("{name} missing"));
        g.check_app(a)
    }

    #[test]
    fn mac_rules() {
        let procs = mac_world();
        let g = Guard::new(300, &procs);
        let apps = views(&procs, Os::Macos);
        assert_eq!(verdict(&apps, &g, "Google Chrome"), Ok(()));
        assert_eq!(verdict(&apps, &g, "Slack"), Ok(()));
        assert_eq!(verdict(&apps, &g, "node"), Ok(()));
        assert_eq!(verdict(&apps, &g, "launchd"), Err(Blocked::CoreSystem));
        assert_eq!(verdict(&apps, &g, "WindowServer"), Err(Blocked::CoreSystem));
        assert_eq!(verdict(&apps, &g, "Dock"), Err(Blocked::CoreSystem));
        assert_eq!(verdict(&apps, &g, "Finder"), Err(Blocked::CoreSystem));
        assert_eq!(verdict(&apps, &g, "mds_stores"), Err(Blocked::OtherUser));
        assert_eq!(verdict(&apps, &g, "mystery"), Err(Blocked::OtherUser));
        assert_eq!(verdict(&apps, &g, "memwise"), Err(Blocked::Itself));
        // memwise was started from Terminal → zsh
        assert_eq!(verdict(&apps, &g, "Terminal"), Err(Blocked::StartedMemwise));
        assert_eq!(verdict(&apps, &g, "zsh"), Err(Blocked::StartedMemwise));
    }

    #[test]
    fn windows_rules() {
        let procs = vec![
            p(4, 0, "System", "System", false),
            p(700, 600, "explorer.exe", r"C:\Windows\explorer.exe", true),
            p(
                710,
                700,
                "svchost.exe",
                r"C:\Windows\System32\svchost.exe",
                true,
            ),
            p(
                720,
                700,
                "chrome.exe",
                r"C:\Program Files\Google\Chrome\Application\chrome.exe",
                true,
            ),
            p(
                730,
                700,
                "Teams.exe",
                r"C:\Users\me\AppData\Local\Microsoft\Teams\ms-teams.exe",
                true,
            ),
            p(740, 700, "dwm.exe", r"C:\Windows\System32\dwm.exe", true),
            p(
                800,
                700,
                "memwise.exe",
                r"C:\Program Files\memwise\memwise.exe",
                true,
            ),
        ];
        let g = Guard::new(800, &procs);
        let apps = views(&procs, Os::Windows);
        assert_eq!(verdict(&apps, &g, "chrome"), Ok(()));
        assert_eq!(verdict(&apps, &g, "ms-teams"), Ok(()));
        assert!(verdict(&apps, &g, "explorer").is_err());
        assert_eq!(verdict(&apps, &g, "svchost"), Err(Blocked::CoreSystem));
        assert_eq!(verdict(&apps, &g, "dwm"), Err(Blocked::CoreSystem));
        assert_eq!(verdict(&apps, &g, "memwise"), Err(Blocked::Itself));
    }

    #[test]
    fn knowledge_can_only_add_caution() {
        // An own-user app marked `never` in processes.toml stays blocked.
        let procs = vec![p(
            50,
            1,
            "vmmem",
            r"C:\Users\me\AppData\Local\Something\vmmem.exe",
            true,
        )];
        let g = Guard::new(999, &procs);
        let apps = views(&procs, Os::Windows);
        assert_eq!(apps[0].quit, QuitPolicy::Never);
        assert_eq!(g.check_app(&apps[0]), Err(Blocked::Policy));
    }

    #[test]
    fn live_check_catches_restarts_and_identity_changes() {
        let procs = mac_world();
        let g = Guard::new(300, &procs);
        let apps = views(&procs, Os::Macos);
        let chrome = apps
            .iter()
            .find(|a| a.group.name == "Google Chrome")
            .unwrap();
        let live = procs.iter().find(|p| p.pid == 100).unwrap().clone();
        let start = chrome.group.main_start;
        assert_eq!(g.check_live(chrome, Some(&live), start, Os::Macos), Ok(()));
        assert_eq!(
            g.check_live(chrome, None, start, Os::Macos),
            Err(Blocked::Gone)
        );
        let mut restarted = live.clone();
        restarted.start_time += 50;
        assert_eq!(
            g.check_live(chrome, Some(&restarted), start, Os::Macos),
            Err(Blocked::Restarted)
        );
        // pid reused by a root-owned system program
        let mut swapped = live.clone();
        swapped.own_user = false;
        assert_eq!(
            g.check_live(chrome, Some(&swapped), start, Os::Macos),
            Err(Blocked::OtherUser)
        );
        let mut sys = live;
        sys.exe = Some(PathBuf::from("/usr/libexec/thing"));
        assert_eq!(
            g.check_live(chrome, Some(&sys), start, Os::Macos),
            Err(Blocked::SystemFolder)
        );
    }
}
