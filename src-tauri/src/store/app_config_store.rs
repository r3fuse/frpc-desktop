use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::{fs, io};

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Default)]
#[serde(rename_all = "camelCase")]
struct AppConfigData {
    #[serde(default = "default_is_auto_connect")]
    is_auto_connect: bool,
    #[serde(default = "default_hide_when_window_close")]
    hide_when_window_close: bool,
}

fn default_is_auto_connect() -> bool {
    false
}

fn default_hide_when_window_close() -> bool {
    true
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppConfigStore {
    path: PathBuf,
    data: AppConfigData,
}

impl AppConfigStore {
    pub fn new() -> Result<Self> {
        let dir = directories::ProjectDirs::from("com", "frp", "frpc-desktop")
            .ok_or_else(|| anyhow::anyhow!("Failed to get project dirs"))?;
        let config_dir = dir.config_dir();
        fs::create_dir_all(config_dir)?;
        let path = config_dir.join("app.toml");

        let data = if path.exists() {
            let content = fs::read_to_string(&path)?;
            match toml::from_str(&content) {
                Ok(d) => d,
                Err(e) => {
                    println!("config file corrupted {}:{}", path.display(), e);
                    AppConfigData::default()
                }
            }
        } else {
            AppConfigData::default()
        };
        Ok(Self { path, data })
    }

    pub fn auto_connect_is_enabled(&self) -> bool {
        self.data.is_auto_connect
    }

    pub fn switch_auto_connect(&mut self) -> Result<()> {
        self.data.is_auto_connect = !self.data.is_auto_connect;
        self.save()?;
        Ok(())
    }

    pub fn hide_when_window_close_is_enabled(&self) -> bool {
        self.data.hide_when_window_close
    }

    pub fn switch_hide_when_window_close(&mut self) -> Result<bool> {
        self.data.hide_when_window_close = !self.data.hide_when_window_close;
        match self.save() {
            Ok(_) => {
                self.save();
                Ok(true)
            }
            Err(e) => {
                self.data.hide_when_window_close = !self.data.hide_when_window_close;
                Err(e.into())
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        let content = toml::to_string_pretty(&self.data)?;
        fs::write(&self.path, content)?;
        Ok(())
    }
}
