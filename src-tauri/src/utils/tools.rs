use crate::store::{app_config_store, config_store};
use crate::types::config::{Config, Proxies};
use anyhow::{anyhow, Result};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::AppHandle;
use tauri::Manager;
use tauri_plugin_shell::process::CommandChild;

pub struct AppState {
    pub frpc_process: Mutex<Option<CommandChild>>,
    pub config: Mutex<config_store::ConfigStore>,
    pub app_config: Mutex<app_config_store::AppConfigStore>,
}

pub fn has_frpc_process(app_handle: &AppHandle) -> bool {
    let state = app_handle.state::<AppState>();
    let process_guard = state.frpc_process.lock().unwrap();
    println!("frpc process exists: {}", process_guard.is_some());
    process_guard.is_some()
}

//删除配置
pub fn delete_proxy(app_handle: &AppHandle, name: String) -> Result<(), String> {
    let state = app_handle.state::<AppState>();
    let mut data = state.config.lock().unwrap();
    data.delect_proxy(name);
    let _ = data.save();
    Ok(())
}

//修改配置
pub fn change_proxy(
    app_handle: &AppHandle,
    name: String,
    new_proxy: Proxies,
) -> Result<(), String> {
    let state = app_handle.state::<AppState>();
    let mut data = state.config.lock().unwrap();
    data.change_proxy(name, new_proxy);
    let _ = data.save();
    Ok(())
}

pub fn check_name_is_exist(name: String, config: &Config) -> bool {
    config
        .proxies
        .as_ref()
        .is_some_and(|proxies| proxies.iter().any(|p| p.name == name))
}

pub fn get_app_base_directory() -> Result<PathBuf> {
    let dir = directories::ProjectDirs::from("com", "frp", "frpc-desktop")
        .ok_or_else(|| anyhow!("get directory Failed"))?;
    let config_dir = dir.config_dir().to_path_buf();
    Ok(config_dir)
}

pub fn write_frpc_log(path: &PathBuf, data: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("log->log file create failed");
    file.write_all(data.as_bytes()).expect("log write failed");
}
