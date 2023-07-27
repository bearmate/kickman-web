use kicker_core::Season;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub local: ServerConfig,
    pub remote: ServerConfig,
    pub scraper: ScraperConfig,
    #[serde(default = "Season::current")]
    pub season: Season,
}

impl Config {
    pub fn from_str(s: &str) -> Result<Config, toml::de::Error> {
        toml::from_str(s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub address: String,
    pub port: Option<u16>,
    pub username: String,
    pub password: String,
}

impl ServerConfig {
    pub fn address(&self) -> String {
        self.port
            .map(|port| format!("{}:{}", self.address, port))
            .unwrap_or_else(|| self.address.clone())
    }

    pub fn port(&self) -> u16 {
        self.port.unwrap_or(8000)
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn password(&self) -> &str {
        &self.password
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScraperConfig {
    pub user_agent: Option<String>,
}
