mod config;

use std::str::FromStr;

use config::Config;
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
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
    let _ = app.global_shortcut().unregister_all();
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
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            toggle_main(app);
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let dir = app.path().app_config_dir().unwrap();
            let cfg = Config::load(&dir);
            let shortcut: Shortcut = cfg
                .shortcut
                .parse()
                .unwrap_or_else(|_| Shortcut::from_str("Ctrl+Alt+Q").unwrap());
            register_shortcut(app.handle(), shortcut);

            let toggle_item = MenuItem::with_id(app, "toggle", "显示/隐藏", true, None::<&str>)?;
            let settings_item = MenuItem::with_id(app, "settings", "设置快捷键...", true, None::<&str>)?;
            let autostart_item = CheckMenuItem::with_id(app, "autostart", "开机自启", true, false, None::<&str>)?;
            let autostart_enabled = {
                use tauri_plugin_autostart::ManagerExt;
                app.autolaunch().is_enabled().unwrap_or(false)
            };
            autostart_item.set_checked(autostart_enabled)?;
            app.manage(autostart_item.clone());
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&toggle_item, &settings_item, &autostart_item, &quit_item])?;
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "toggle" => toggle_main(app),
                    "settings" => {}
                    "autostart" => {
                        use tauri_plugin_autostart::ManagerExt;
                        let enabled = app.autolaunch().is_enabled().unwrap_or(false);
                        if enabled {
                            let _ = app.autolaunch().disable();
                        } else {
                            let _ = app.autolaunch().enable();
                        }
                        let item = app.state::<CheckMenuItem<tauri::Wry>>();
                        let _ = item.set_checked(!enabled);
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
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