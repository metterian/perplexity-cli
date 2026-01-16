use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "perplexity-cli",
    version,
    about = "CLI for Perplexity AI API",
    author
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,

    #[arg(long, env = "PERPLEXITY_API_KEY", global = true, hide_env_values = true)]
    pub api_key: Option<String>,

    #[arg(long, short, global = true)]
    pub config: Option<PathBuf>,

    #[arg(long, short, global = true, help = "Output as JSON")]
    pub json: bool,

    #[arg(long, short, global = true, help = "Enable verbose output")]
    pub verbose: bool,

    #[arg(long, global = true, help = "Stream response in real-time")]
    pub stream: bool,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(about = "Ask a question to Perplexity AI")]
    Ask {
        #[arg(help = "The question to ask")]
        query: String,

        #[arg(long, short, value_enum, default_value = "sonar")]
        model: Model,

        #[arg(long, help = "System prompt")]
        system: Option<String>,

        #[arg(long, value_enum, default_value = "web", help = "Search mode")]
        search_mode: SearchMode,

        #[arg(long, help = "Maximum tokens in response")]
        max_tokens: Option<u32>,

        #[arg(long, help = "Temperature (0.0-2.0)")]
        temperature: Option<f32>,
    },

    #[command(about = "Search the web using Perplexity")]
    Search {
        #[arg(help = "Search query")]
        query: String,

        #[arg(long, short, value_enum, default_value = "sonar")]
        model: Model,

        #[arg(long, help = "Return related questions")]
        related: bool,

        #[arg(long, help = "Return images")]
        images: bool,

        #[arg(long, value_delimiter = ',', help = "Domain filter (comma-separated)")]
        domains: Option<Vec<String>>,

        #[arg(long, value_enum, help = "Recency filter")]
        recency: Option<RecencyFilter>,
    },

    #[command(about = "Deep research using Perplexity")]
    Research {
        #[arg(help = "Research topic")]
        query: String,

        #[arg(long, value_enum, default_value = "medium", help = "Reasoning effort")]
        effort: ReasoningEffort,

        #[arg(long, help = "System prompt")]
        system: Option<String>,
    },

    #[command(about = "Reason through a problem using Perplexity")]
    Reason {
        #[arg(help = "Problem to reason about")]
        query: String,

        #[arg(long, help = "System prompt")]
        system: Option<String>,

        #[arg(long, help = "Maximum tokens in response")]
        max_tokens: Option<u32>,
    },

    #[command(about = "Configuration management")]
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

#[derive(Subcommand)]
pub enum ConfigAction {
    #[command(about = "Initialize configuration")]
    Init {
        #[arg(long)]
        api_key: Option<String>,
        #[arg(long)]
        force: bool,
    },

    #[command(about = "Show current configuration (API key masked)")]
    Show,

    #[command(about = "Show configuration file path")]
    Path,

    #[command(about = "Edit configuration with default editor")]
    Edit,
}

#[derive(ValueEnum, Clone, Copy, Debug, Default)]
pub enum Model {
    #[default]
    #[value(name = "sonar")]
    Sonar,
    #[value(name = "sonar-pro")]
    SonarPro,
    #[value(name = "sonar-reasoning-pro")]
    SonarReasoningPro,
    #[value(name = "sonar-deep-research")]
    SonarDeepResearch,
}

impl Model {
    pub fn as_str(&self) -> &'static str {
        match self {
            Model::Sonar => "sonar",
            Model::SonarPro => "sonar-pro",
            Model::SonarReasoningPro => "sonar-reasoning-pro",
            Model::SonarDeepResearch => "sonar-deep-research",
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug, Default)]
pub enum SearchMode {
    #[default]
    Web,
    Academic,
    Sec,
}

impl SearchMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            SearchMode::Web => "web",
            SearchMode::Academic => "academic",
            SearchMode::Sec => "sec",
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug, Default)]
pub enum ReasoningEffort {
    Low,
    #[default]
    Medium,
    High,
}

impl ReasoningEffort {
    pub fn as_str(&self) -> &'static str {
        match self {
            ReasoningEffort::Low => "low",
            ReasoningEffort::Medium => "medium",
            ReasoningEffort::High => "high",
        }
    }
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum RecencyFilter {
    Day,
    Week,
    Month,
    Year,
}

impl RecencyFilter {
    pub fn as_str(&self) -> &'static str {
        match self {
            RecencyFilter::Day => "day",
            RecencyFilter::Week => "week",
            RecencyFilter::Month => "month",
            RecencyFilter::Year => "year",
        }
    }
}
