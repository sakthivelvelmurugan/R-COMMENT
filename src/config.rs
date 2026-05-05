use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    pub api_key: String,
}

pub fn get_config_path() -> Result<PathBuf, String> {
    let config_dir = dirs::config_dir()
        .ok_or_else(|| "Could not determine config directory".to_string())?
        .join("r-comment");

    Ok(config_dir)
}

pub fn get_config_file() -> Result<PathBuf, String> {
    let config_dir = get_config_path()?;
    Ok(config_dir.join("config.json"))
}

pub fn ensure_config_dir() -> Result<(), String> {
    let config_dir = get_config_path()?;
    if !config_dir.exists() {
        fs::create_dir_all(&config_dir)
            .map_err(|e| format!("Failed to create config directory: {}", e))?;
    }
    Ok(())
}

pub fn load_api_key() -> Result<Option<String>, String> {
    let config_file = get_config_file()?;
    if !config_file.exists() {
        return Ok(None);
    }

    let contents = fs::read_to_string(&config_file)
        .map_err(|e| format!("Failed to read config file: {}", e))?;

    match serde_json::from_str::<Config>(&contents) {
        Ok(config) => {
            if config.api_key.is_empty() {
                Ok(None)
            } else {
                Ok(Some(config.api_key))
            }
        }
        Err(e) => Err(format!("Failed to parse config file: {}", e)),
    }
}

pub fn save_api_key(api_key: &str) -> Result<(), String> {
    ensure_config_dir()?;

    let config = Config {
        api_key: api_key.to_string(),
    };

    let config_file = get_config_file()?;
    let json = serde_json::to_string_pretty(&config)
        .map_err(|e| format!("Failed to serialize config: {}", e))?;

    fs::write(&config_file, json)
        .map_err(|e| format!("Failed to write config file: {}", e))?;

    Ok(())
}

pub fn clear_api_key() -> Result<(), String> {
    let config_file = get_config_file()?;
    if config_file.exists() {
        fs::remove_file(&config_file)
            .map_err(|e| format!("Failed to delete config file: {}", e))?;
    }
    Ok(())
}
