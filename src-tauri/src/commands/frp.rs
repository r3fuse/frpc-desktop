use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_shell::{process::CommandEvent, ShellExt};

use crate::{
    types::config::{Config, MessageType, MsgType, Proxies},
    utils::tools::{
        change_proxy, check_name_is_exist, delete_proxy, get_app_base_directory, has_frpc_process,
        write_frpc_log, AppState,
    },
};

//向前端页面发送通知
#[tauri::command]
pub fn send_notification(app_handle: &AppHandle, msg: MsgType) {
    app_handle.emit("notification", msg).unwrap();
}

//启动frpc进程
#[tauri::command]
pub fn start_frp(app_handle: AppHandle) {
    if has_frpc_process(&app_handle) {
        let title = "FRP is already running".to_string();
        let message = "Please stop the existing FRP process before starting a new one.".to_string();
        let msg = MsgType {
            msg_type: MessageType::Error,
            title,
            message,
        };
        send_notification(&app_handle, msg);
        return;
    }

    let state = app_handle.state::<AppState>();
    let config_store = state.config.lock().unwrap();
    let _ = config_store.save();
    let path = config_store.path().to_str().expect("fetch path failed");
    let sider_command = app_handle
        .shell()
        .sidecar("frpc")
        .expect("REASON")
        .args(&["-c", &path]);
    drop(config_store);

    let (mut rx, child) = sider_command.spawn().expect("Failed to spawn frpc process");

    // let state = app_handle.state::<AppState>();
    let mut frpc_process_lock = state.frpc_process.lock().unwrap();
    *frpc_process_lock = Some(child);
    drop(frpc_process_lock);

    tauri::async_runtime::spawn(async move {
        while let Some(event) = rx.recv().await {
            if let CommandEvent::Stdout(line_bytes) = event {
                let line = String::from_utf8_lossy(&line_bytes);
                let path = get_app_base_directory().unwrap();
                let log_path = path.join("frpc.log");
                write_frpc_log(&log_path, &line);
                println!("frpc output: {}", &line);
                app_handle.emit("frp-log", line.to_string()).unwrap();
            }
        }
    });
}

//终止frpc进程
#[tauri::command]
pub fn stop_frp(app_handle: tauri::AppHandle) {
    let state = app_handle.state::<AppState>();
    let mut process_guard = state.frpc_process.lock().unwrap();

    if let Some(child) = process_guard.take() {
        match child.kill() {
            Ok(_) => {
                println!("frpc process stopped successfully");
                let _ = app_handle.emit("frp-log", "frpc stopped".to_string());
            }
            Err(e) => {
                eprintln!("Failed to kill frpc process: {}", e);
                let _ = app_handle.emit("frp-log", format!("Failed to stop frpc: {}", e));
            }
        }
    } else {
        println!("No frpc process running");
        let _ = app_handle.emit("frp-log", "No frpc process is running".to_string());
    }
}

//修改服务器配置
#[tauri::command]
pub async fn change_server(app_handle: AppHandle, new_config: Config) -> Result<(), String> {
    let state = app_handle.state::<AppState>();
    let mut config_guard = state.config.lock().unwrap();
    println!("{:?}", new_config.clone());
    config_guard.change_server_config(
        new_config.server_addr,
        new_config.server_port,
        new_config.auth,
        new_config.transport,
    );
    println!("{:?}", config_guard.data());
    config_guard.save();
    Ok(())
}

//添加代理
#[tauri::command]
pub async fn add_proxy(app_handle: AppHandle, proxy: Proxies) -> Result<(), String> {
    println!("proxy:{:?}", proxy);
    let state = app_handle.state::<AppState>();
    let mut config_guard = state.config.lock().unwrap();
    if check_name_is_exist(proxy.name.clone(), config_guard.data()) {
        return Err("名称已存在，请修改配置名称".to_string());
    }
    config_guard.add_proxy(proxy);
    let _ = config_guard.save();
    Ok(())
}

//获取解析配置文件
#[tauri::command]
pub fn get_config(app_handle: AppHandle) -> Result<Config, String> {
    let state = app_handle.state::<AppState>();
    let config_guard = state.config.lock().unwrap();
    let config = config_guard.data().clone();
    app_handle.emit("get_config", &config).unwrap();
    Ok(config)
}

//刷新配置文件
#[tauri::command]
pub fn refresh_config(app_handle: AppHandle) -> Result<Config, String> {
    let state = app_handle.state::<AppState>();
    let mut config_guard = state.config.lock().unwrap();
    let cfg = config_guard.refresh_data();
    match cfg {
        Ok(d) => Ok(d),
        Err(e) => Err(e.to_string()),
    }
}

// 修改配置
#[tauri::command]
pub async fn change_config_by_name(
    app_handle: AppHandle,
    name: String,
    proxy: Proxies,
) -> Result<(), String> {
    match change_proxy(&app_handle, name, proxy) {
        Ok(()) => {
            let win = app_handle.get_webview_window("config");
            if let Some(win) = win {
                let _ = win.close();
                let _ = app_handle.emit("config_updated", {});
            }
        }
        Err(e) => {
            println!("修改失败:{}", e);
            return Err(e);
        }
    }
    Ok(())
}

//修改代理的启用状态
#[tauri::command]
pub async fn change_activation_status(app_handle: AppHandle, name: String) -> Result<(), String> {
    let state = app_handle.state::<AppState>();
    let mut config_guard = state.config.lock().unwrap();
    config_guard.change_proxy_activation_status(name);
    config_guard.save();
    Ok(())
}

//删除代理
#[tauri::command]
pub async fn delete_config(app_handle: AppHandle, proxy_name: String) -> Result<(), String> {
    println!("删除代理{:?}", proxy_name);
    let _result = delete_proxy(&app_handle, proxy_name);
    app_handle.emit("config_updated", {}).unwrap();
    Ok(())
}
