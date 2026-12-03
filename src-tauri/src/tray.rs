//! Tray / menu bar icon showing how full memory is.

use std::time::Duration;
use sysinfo::System;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

/// "Memory 74% · 11.8 of 16.0 GB" style text, from bytes.
pub fn label(used: u64, total: u64) -> (String, String) {
    const GIB: f64 = 1_073_741_824.0;
    let pct = if total == 0 {
        0.0
    } else {
        used as f64 / total as f64 * 100.0
    };
    (
        format!("{pct:.0}%"),
        format!(
            "memwise: {:.1} of {:.1} GB memory in use",
            used as f64 / GIB,
            total as f64 / GIB
        ),
    )
}

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn install(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "Show memwise", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit memwise", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;
    let mut builder = TrayIconBuilder::with_id("memory")
        .tooltip("memwise")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    let tray = builder.build(app)?;

    // A small, separate reader: memory totals only, every 5 seconds.
    std::thread::spawn(move || {
        let Ok(mut sys) = System::new() else { return };
        loop {
            sys.refresh_memory();
            let (short, long) = label(sys.used_memory(), sys.total_memory());
            let _ = tray.set_tooltip(Some(&long));
            if cfg!(target_os = "macos") {
                let _ = tray.set_title(Some(&short));
            }
            std::thread::sleep(Duration::from_secs(5));
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels() {
        let gib = 1_073_741_824;
        let (s, l) = label(12 * gib, 16 * gib);
        assert_eq!(s, "75%");
        assert_eq!(l, "memwise: 12.0 of 16.0 GB memory in use");
        assert_eq!(label(0, 0).0, "0%");
    }
}
