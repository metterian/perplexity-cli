mod cli;
mod config;
mod format;
mod perplexity;

use anyhow::{Context, Result};
use clap::Parser;
use cli::{Cli, Command, ConfigAction};
use std::io::{self, Write};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let level = if cli.verbose { "debug" } else { "warn" };
    tracing_subscriber::fmt()
        .with_env_filter(level)
        .with_writer(std::io::stderr)
        .compact()
        .with_target(false)
        .init();

    if let Command::Config { action } = &cli.command {
        return handle_config_action(action, cli.json);
    }

    dotenvy::dotenv().ok();

    let config = config::Config::load(cli.config, cli.api_key)?;
    let client = perplexity::PerplexityClient::new(&config)?;

    match cli.command {
        Command::Ask {
            query,
            model,
            system,
            search_mode,
            max_tokens,
            temperature,
        } => {
            let request = perplexity::PerplexityClient::build_ask_request(
                &query,
                model.as_str(),
                system.as_deref(),
                search_mode.as_str(),
                max_tokens,
                temperature,
            );

            if cli.stream {
                let response = client.chat_stream(request, |chunk| {
                    print!("{}", chunk);
                }).await?;
                format::print_stream_footer(&response);
            } else {
                let response = client.chat(request).await?;
                format::print_response(&response, cli.json);
            }
        }

        Command::Search {
            query,
            model,
            related,
            images,
            domains,
            recency,
        } => {
            let request = perplexity::PerplexityClient::build_search_request(
                &query,
                model.as_str(),
                images,
                related,
                domains,
                recency.map(|r| r.as_str()),
            );

            if cli.stream {
                let response = client.chat_stream(request, |chunk| {
                    print!("{}", chunk);
                }).await?;
                format::print_stream_footer(&response);
            } else {
                let response = client.chat(request).await?;
                format::print_response(&response, cli.json);
            }
        }

        Command::Research {
            query,
            effort,
            system,
        } => {
            let request = perplexity::PerplexityClient::build_research_request(
                &query,
                effort.as_str(),
                system.as_deref(),
            );

            if cli.stream {
                let response = client.chat_stream(request, |chunk| {
                    print!("{}", chunk);
                }).await?;
                format::print_stream_footer(&response);
            } else {
                let response = client.chat(request).await?;
                format::print_response(&response, cli.json);
            }
        }

        Command::Reason {
            query,
            system,
            max_tokens,
        } => {
            let request = perplexity::PerplexityClient::build_reason_request(
                &query,
                system.as_deref(),
                max_tokens,
            );

            if cli.stream {
                let response = client.chat_stream(request, |chunk| {
                    print!("{}", chunk);
                }).await?;
                format::print_stream_footer(&response);
            } else {
                let response = client.chat(request).await?;
                format::print_response(&response, cli.json);
            }
        }

        Command::Config { .. } => unreachable!(),
    }

    Ok(())
}

fn handle_config_action(action: &ConfigAction, as_json: bool) -> Result<()> {
    match action {
        ConfigAction::Init { api_key, force } => init_config(api_key.clone(), *force),

        ConfigAction::Show => {
            let config = config::Config::load(None, None)?;
            config.show_masked(as_json)
        }

        ConfigAction::Path => {
            let path = config::Config::default_config_path()
                .context("Cannot determine config path")?;
            println!("{}", path.display());
            Ok(())
        }

        ConfigAction::Edit => config::Config::edit_config(),
    }
}

fn init_config(api_key: Option<String>, force: bool) -> Result<()> {
    let path = config::Config::default_config_path()
        .context("Cannot determine config path")?;

    if path.exists() && !force {
        anyhow::bail!(
            "Config exists: {}\nUse --force to overwrite",
            path.display()
        );
    }

    let api_key = match api_key {
        Some(k) => k,
        None => {
            print!("API key (pplx-...): ");
            io::stdout().flush()?;
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            input.trim().to_string()
        }
    };

    if api_key.is_empty() {
        anyhow::bail!("API key cannot be empty");
    }

    let config = config::Config {
        api_key: Some(api_key),
        ..Default::default()
    };

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(&config)?;
    std::fs::write(&path, content)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(&path)?.permissions();
        perms.set_mode(0o600);
        std::fs::set_permissions(&path, perms)?;
    }

    println!("Config saved: {}", path.display());

    Ok(())
}
