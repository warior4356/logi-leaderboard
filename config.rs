use std::{fs, path::PathBuf};
use serde::{Deserialize, Serialize};
use toml;
use chrono::{DateTime, Utc};

// Base program settings struct
#[derive(Debug, Deserialize, Serialize)]
pub struct GlobalSettings {
    pub corporation_id: i64,
}

// Settings for ESI connection
#[derive(Debug, Deserialize, Serialize)]
pub struct ESISettings {
    pub user_agent: String,
    pub auth_code: String,
    pub client_id: String,
    pub client_secret: String,
    pub refresh_token: String,
    pub callback_url: String,
}

// Struct for leaderboard settings
#[derive(Debug, Deserialize, Serialize)]
pub struct LeaderboardSettings {
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
}

// Struct for materials
#[derive(Debug, Deserialize, Serialize)]
pub struct Material {
    pub name: String,
    pub id: i32,
}

// Struct for all settings combined
#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub global_settings: GlobalSettings,
    pub esi_settings: ESISettings,
    pub leaderboard_settings: LeaderboardSettings,
    pub target_materials: Vec<Material>
}

// Read config file into struct and return it
pub fn read_config(config_path: PathBuf) -> Config { // Make return a result instead of exiting???
    let toml_string = match fs::read_to_string(&config_path) { 
        Ok(c) => c,

        Err(e) => {
            eprintln!("Could not read file `{:?}`", config_path.to_str());
            eprintln!("ERROR: {:?}", e);
            std::process::exit(1);
        }
    };
    
    let config: Config = match toml::from_str(&toml_string) {
        Ok(c) => c,

        Err(e) => {
            eprintln!("Could not parse toml string from `{:?}`", config_path.to_str());
            eprintln!("ERROR: {:?}", e);
            std::process::exit(1);
        }
    };
    return config;
}