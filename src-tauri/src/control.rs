//! Asks apps to quit the polite way. memwise never force-kills.
//!
//! * macOS app bundles: AppleScript `quit`, exactly like the app's Quit menu,
//!   so it can ask to save. The bundle name is passed as an argument, never
//!   pasted into the script.
//! * Windows: `taskkill /PID … /T` without `/F`, which sends WM_CLOSE to the
//!   app's windows.
//! * Everything else on macOS and Linux: SIGTERM to the app's main process.

use crate::group::Os;
use crate::knowledge::AppView;
use crate::monitor::Monitor;
use std::process::Command;

const APPLESCRIPT: [&str; 6] = [
    "-e",
    "on run argv",
    "-e",
    "ignoring application responses\ntell application (item 1 of argv) to quit\nend ignoring",
    "-e",
    "end run",
];

/// `osascript` arguments that quit the app named `bundle`.
pub fn mac_quit_args(bundle: &str) -> Vec<String> {
    let mut v: Vec<String> = APPLESCRIPT.iter().map(|s| s.to_string()).collect();
    v.push(bundle.to_string());
    v
}

/// `taskkill` arguments that close the windows of `pid` and its children.
pub fn windows_quit_args(pid: u32) -> Vec<String> {
    vec!["/PID".into(), pid.to_string(), "/T".into()]
}

fn run(program: &str, args: &[String]) -> Result<(), String> {
    let mut cmd = Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Couldn't run {program}: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let msg = if msg.is_empty() {
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    } else {
        msg
    };
    Err(msg)
}

/// Map raw tool errors to something a person can act on.
pub fn explain(os: Os, raw: &str) -> String {
    let lower = raw.to_lowercase();
    match os {
        Os::Macos if raw.contains("-1743") || lower.contains("not authori") => {
            "macOS needs your permission first. Allow memwise under System Settings → Privacy & Security → Automation, then try again.".into()
        }
        Os::Windows if lower.contains("forcefully") || lower.contains("/f") => {
            "This app has no window to close. Quit it from its own menu or its icon near the clock.".into()
        }
        _ if raw.is_empty() => "The app didn't accept the request to quit.".into(),
        _ => format!("The app didn't accept the request to quit: {raw}"),
    }
}

/// Ask `app` to quit. The caller must have run the guard first.
pub fn quit(app: &AppView, monitor: &mut Monitor, os: Os) -> Result<String, String> {
    let name = &app.display_name;
    let polite = format!("Asked {name} to quit. If it has unsaved work, it will ask you first.");
    match os {
        Os::Macos if app.group.bundle.is_some() => {
            let bundle = app.group.bundle.as_deref().unwrap_or_default();
            run("/usr/bin/osascript", &mac_quit_args(bundle))
                .map(|_| polite)
                .map_err(|e| explain(os, &e))
        }
        Os::Windows => run("taskkill", &windows_quit_args(app.group.main_pid))
            .map(|_| polite)
            .map_err(|e| explain(os, &e)),
        _ => {
            #[cfg(unix)]
            {
                monitor
                    .terminate(app.group.main_pid)
                    .map(|_| format!("Asked {name} to quit."))
            }
            #[cfg(not(unix))]
            {
                let _ = monitor;
                Err("Quitting this kind of program isn't supported here.".into())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applescript_takes_the_name_as_an_argument() {
        let evil = "Foo\" to quit\ndo shell script \"rm -rf ~";
        let args = mac_quit_args(evil);
        // The script itself never contains the name…
        assert!(args[..args.len() - 1].iter().all(|a| !a.contains("Foo")));
        // …it arrives as the last argv item, untouched.
        assert_eq!(args.last().unwrap(), evil);
        assert!(args.iter().any(|a| a.contains("item 1 of argv")));
        assert!(
            args.iter()
                .any(|a| a.contains("ignoring application responses"))
        );
    }

    #[test]
    fn taskkill_never_forces() {
        let args = windows_quit_args(1234);
        assert_eq!(args, ["/PID", "1234", "/T"]);
        assert!(!args.iter().any(|a| a.eq_ignore_ascii_case("/F")));
    }

    #[test]
    fn errors_become_advice() {
        assert!(
            explain(
                Os::Macos,
                "execution error: Not authorized to send Apple events to Slack. (-1743)"
            )
            .contains("Automation")
        );
        assert!(explain(Os::Windows, "ERROR: The process with PID 12 could only be terminated forcefully (with /F option).").contains("no window"));
        assert!(explain(Os::Linux, "").contains("didn't accept"));
    }
}
