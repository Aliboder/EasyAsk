mod config;

use std::str::FromStr;

use config::Config;
use tauri::{AppHandle, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

fn toggle_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.set_always_on_top(false);
            let _ = win.hide();
        } else {
            let _ = win.set_always_on_top(true);
            let _ = win.show();
            let _ = win.set_focus();
        }
    }
}

fn register_shortcut(app: &AppHandle, shortcut: Shortcut) {
    app.global_shortcut().unregister_all();
    let handler = |app: &AppHandle, _s: &Shortcut, e: ShortcutEvent| {
        if e.state == ShortcutState::Pressed {
            toggle_main(app);
        }
    };
    if let Err(e) = app.global_shortcut().on_shortcut(shortcut, handler) {
        eprintln!("热键注册失败: {e}");
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let dir = app.path().app_config_dir().unwrap();
            let cfg = Config::load(&dir);
            let shortcut: Shortcut = cfg
                .shortcut
                .parse()
                .unwrap_or_else(|_| Shortcut::from_str("Ctrl+Alt+Q").unwrap());
            register_shortcut(app.handle(), shortcut);
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}