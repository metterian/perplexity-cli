use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,

    #[serde(default)]
    pub defaults: Defaults,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Defaults {
    #[serde(default = "default_model")]
    pub model: String,

    #[serde(default = "default_temperature")]
    pub temperature: f32,

    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,

    #[serde(default)]
    pub stream: bool,
}

impl Default for Defaults {
    fn default() -> Self {
        Self {
            model: default_model(),
            temperature: default_temperature(),
            max_tokens: default_max_tokens(),
            stream: false,
        }
    }
}

fn default_model() -> String {
    "sonar".to_string()
}

fn default_temperature() -> f32 {
    0.2
}

fn default_max_tokens() -> u32 {
    4096
}

impl Config {
    pub fn load(
        config_path: Option<PathBuf>,
        api_key_override: Option<String>,
    ) -> Result<Self> {
        let path = config_path.unwrap_or_else(|| {
            Self::default_config_path().unwrap_or_else(|| PathBuf::from("config.toml"))
        });

        let mut config = if path.exists() {
            let content = std::fs::read_to_string(&path)
                .with_context(|| format!("Failed to read config: {}", path.display()))?;
            toml::from_str(&content)
                .with_context(|| format!("Failed to parse config: {}", path.display()))?
        } else {
            Config::default()
        };

        if let Some(key) = api_key_override {
            config.api_key = Some(key);
        }

        if config.api_key.is_none() {
            config.api_key = std::env::var("PERPLEXITY_API_KEY").ok();
        }

        Ok(config)
    }

    pub fn default_config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|p| p.join("perplexity-cli").join("config.toml"))
    }

    pub fn show_masked(&self, as_json: bool) -> Result<()> {
        let masked = Config {
            api_key: self.api_key.as_ref().map(|k| mask_key(k)),
            defaults: self.defaults.clone(),
        };

        if as_json {
            println!("{}", serde_json::to_string_pretty(&masked)?);
        } else {
            println!("{}", toml::to_string_pretty(&masked)?);
        }
        Ok(())
    }

    pub fn edit_config() -> Result<()> {
        let path = Self::default_config_path().context("Cannot determine config path")?;

        if !path.exists() {
            anyhow::bail!("Config not found: {}\nRun 'perplexity-cli config init' first", path.display());
        }

        let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
        std::process::Command::new(&editor)
            .arg(&path)
            .status()
            .with_context(|| format!("Failed to open editor: {}", editor))?;

        Ok(())
    }

    pub fn get_api_key(&self) -> Result<&str> {
        self.api_key
            .as_deref()
            .context("API key not configured. Run 'perplexity-cli config init' or set PERPLEXITY_API_KEY")
    }
}

fn mask_key(key: &str) -> String {
    if key.len() <= 8 {
        "*".repeat(key.len())
    } else {
        format!("{}...{}", &key[..4], &key[key.len() - 4..])
    }
}
