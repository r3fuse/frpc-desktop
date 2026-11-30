use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::utils::tools::{get_app_base_directory, AppState};
use tauri::{Error, Manager};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
pub async fn open_data_dir(app_handle: tauri::AppHandle) {
    let state: tauri::State<'_, AppState> = app_handle.state::<AppState>();
    let config = state.config.lock().unwrap();
    let option_path = config.path().parent();
    let path = option_path.unwrap_or(Path::new("/"));
    let _ = app_handle
        .opener()
        .open_path(path.to_string_lossy().to_string(), None::<&str>);
}

#[tauri::command]
pub async fn check_app_auto_connect_is_enabled(
    app_handle: tauri::AppHandle,
) -> Result<bool, String> {
    let state: tauri::State<'_, AppState> = app_handle.state::<AppState>();
    let appconfig = state.app_config.lock().unwrap();
    Ok(appconfig.auto_connect_is_enabled())
}

#[tauri::command]
pub async fn switch_auto_connect(app_handle: tauri::AppHandle) {
    let state: tauri::State<'_, AppState> = app_handle.state::<AppState>();
    let mut appconfig = state.app_config.lock().unwrap();
    appconfig.switch_auto_connect();
}

#[tauri::command]
pub async fn app_base_directory(app_handle: tauri::AppHandle) -> Result<PathBuf, tauri::Error> {
    app_handle.path().resource_dir()
}

#[tauri::command]
pub async fn frp_log() -> Result<String, Error> {
    let path = get_app_base_directory()?;
    let log_path = path.join("frpc.log");
    println!("{:?}", log_path);
    let data = fs::read_to_string(log_path)?;
    println!("{:?}", data);
    Ok(data)
}

#[tauri::command]
pub async fn check_hide_when_window_close_is_enabled(
    app_handle: tauri::AppHandle,
) -> Result<bool, Error> {
    let state = app_handle.state::<AppState>();
    let app_config = state.app_config.lock().unwrap();
    Ok(app_config.hide_when_window_close_is_enabled())
}

#[tauri::command]
pub async fn switch_hide_when_window_close(app_handle: tauri::AppHandle) -> Result<bool, String> {
    let state = app_handle.state::<AppState>();
    let mut app_config = state.app_config.lock().unwrap();
    match app_config.switch_hide_when_window_close() {
        Ok(_) => Ok(true),
        Err(e) => Err(e.to_string()),
    }
}
