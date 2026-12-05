#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::menu::MenuBuilder;
use tauri::tray::MouseButton;
use tauri::tray::MouseButtonState;
use tauri::tray::TrayIconEvent;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
mod commands;
mod store;
mod types;
mod utils;

use crate::commands::app_command;
use crate::commands::frp;
use config_store::ConfigStore;
use std::sync::Mutex;
use tauri::Manager;
use utils::tools::AppState;
// use sysinfo::{
//     Components, Disks, Networks, Pid
// };

use crate::store::app_config_store::AppConfigStore;
use crate::store::config_store;

use tauri::tray::TrayIconBuilder;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let menu = MenuBuilder::new(app)
                .text("show", "显示主界面")
                .text("quit", "退出")
                .build()?;
            app.set_menu(menu.clone())?;
            app.on_menu_event(move |app_handle: &tauri::AppHandle, event| {
                println!("menu event: {:?}", event.id());

                match event.id().0.as_str() {
                    "show" => {
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.show();
                        }
                    }
                    "quit" => {
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.close();
                        }
                    }
                    _ => {
                        println!("unexpected menu event");
                    }
                }
            });
            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();

                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.unminimize();
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            let config = ConfigStore::new().expect("config init error!");
            let appconfig: AppConfigStore = AppConfigStore::new().expect("appconfig init error");

            app.manage(AppState {
                frpc_process: Mutex::new(None),
                config: Mutex::new(config),
                app_config: Mutex::new(appconfig),
            });
            Ok(())
        })
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            frp::start_frp,
            frp::stop_frp,
            frp::change_server,
            frp::add_proxy,
            frp::get_config,
            frp::refresh_config,
            frp::change_config_by_name,
            frp::change_activation_status,
            frp::delete_config,
            app_command::open_data_dir,
            app_command::check_app_auto_connect_is_enabled,
            app_command::switch_auto_connect,
            app_command::app_base_directory,
            app_command::frp_log,
            app_command::check_hide_when_window_close_is_enabled,
            app_command::switch_hide_when_window_close,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
