mod config;

use std::str::FromStr;

use config::Config;
use tauri::menu::{CheckMenuItem, Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

fn unload_delay(app: &AppHandle) -> u64 {
    let cfg = Config::load(&app.path().app_config_dir().unwrap());
    cfg.unload_delay_secs.max(10)
}

fn schedule_unload(app: &AppHandle) {
    let handle = app.clone();
    let delay = unload_delay(app);
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
        if let Some(win) = handle.get_webview_window("main") {
            if !win.is_visible().unwrap_or(false) {
                let _ = win.navigate("about:blank".parse().unwrap());
            }
        }
    });
}

fn toggle_main(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.set_always_on_top(false);
            let _ = win.hide();
            schedule_unload(app);
        } else {
            let _ = win.set_always_on_top(true);
            let _ = win.show();
            let is_blank = win
                .url()
                .map(|u| u.as_str() == "about:blank")
                .unwrap_or(false);
            if is_blank {
                load_main(&win);
            }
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

#[tauri::command]
fn get_shortcut(app: AppHandle) -> String {
    let cfg = Config::load(&app.path().app_config_dir().unwrap());
    cfg.shortcut
}

#[tauri::command]
fn save_shortcut(app: AppHandle, shortcut: String) -> Result<String, String> {
    let s: Shortcut = shortcut
        .parse()
        .map_err(|e| format!("快捷键格式无效: {e}，请用 Ctrl+Alt+X 形式"))?;
    let dir = app.path().app_config_dir().unwrap();
    let mut cfg = Config::load(&dir);
    cfg.shortcut = shortcut;
    cfg.save(&dir);
    register_shortcut(&app, s);
    Ok("已保存".into())
}

#[tauri::command]
fn get_delay(app: AppHandle) -> u64 {
    let cfg = Config::load(&app.path().app_config_dir().unwrap());
    cfg.unload_delay_secs / 60
}

#[tauri::command]
fn save_delay(app: AppHandle, minutes: u64) -> Result<String, String> {
    if !(1..=120).contains(&minutes) {
        return Err("延迟需在 1~120 分钟之间".into());
    }
    let dir = app.path().app_config_dir().unwrap();
    let mut cfg = Config::load(&dir);
    cfg.unload_delay_secs = minutes * 60;
    cfg.save(&dir);
    Ok("已保存".into())
}

#[tauri::command]
fn retry_load(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        load_main(&win);
    }
}

fn net_ok() -> bool {
    use std::net::{TcpStream, ToSocketAddrs};
    use std::time::Duration;
    if let Ok(addrs) = ("chat.deepseek.com", 443).to_socket_addrs() {
        for addr in addrs {
            if TcpStream::connect_timeout(&addr, Duration::from_secs(3)).is_ok() {
                return true;
            }
        }
    }
    false
}

fn load_main(win: &tauri::WebviewWindow) {
    if net_ok() {
        let _ = win.navigate("https://chat.deepseek.com".parse().unwrap());
    } else {
        let _ = win.navigate("tauri://localhost/error.html".parse().unwrap());
    }
}

fn debug_log(app: &AppHandle, msg: &str) {
    use std::io::Write;
    if let Ok(dir) = app.path().app_log_dir() {
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("easyask-debug.log"))
        {
            let _ = writeln!(f, "{}", msg);
        }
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

            if let Some(win) = app.get_webview_window("main") {
                load_main(&win);
            }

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
                    "settings" => {
                        use tauri::{WebviewUrl, WebviewWindowBuilder};
                        debug_log(app, "settings: menu clicked");
                        if app.get_webview_window("settings").is_none() {
                            debug_log(app, "settings: creating new window");
                            match WebviewWindowBuilder::new(
                                app,
                                "settings",
                                WebviewUrl::App("settings.html".into()),
                            )
                            .title("EasyAsk 设置")
                            .inner_size(420.0, 280.0)
                            .always_on_top(true)
                            .build()
                            {
                                Ok(w) => {
                                    debug_log(app, "settings: window created OK");
                                    let _ = w.set_focus();
                                }
                                Err(e) => debug_log(app, &format!("settings: create FAIL: {e}")),
                            }
                        } else {
                            debug_log(app, "settings: window exists, showing");
                            let w = app.get_webview_window("settings").unwrap();
                            let _ = w.set_always_on_top(true);
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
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
                    schedule_unload(window.app_handle());
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_shortcut,
            save_shortcut,
            get_delay,
            save_delay,
            retry_load
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}