# Security policy

memwise can ask apps to quit. A bug that makes it offer to quit the wrong thing is a security issue.

## Please report privately

- memwise offers **Quit** for an operating-system process, another user's process, or something whose quitting loses data without asking
- a way to make memwise quit a different process than the one shown, such as a reused PID or a renamed executable
- anything that makes memwise force-kill instead of asking politely
- a `processes.toml` entry that's misleading in a way that could lead someone to lose work

Report through GitHub's **Report a vulnerability** button (Security tab → Advisories). Please include your OS and version, the memwise version and what you saw.

We aim to reply within 3 days and ship a fix within 14 days.

## Supported versions

Only the latest release gets fixes.

## How memwise protects you

- It only reads, until you confirm a Quit.
- Quitting is always the polite kind: AppleScript `quit`, WM_CLOSE or SIGTERM. It never force-kills.
- The hard list of untouchable processes is in Rust, and the UI and the data file can't change it.
- PID and start time are checked again right before quitting.
- No network requests and no telemetry.
