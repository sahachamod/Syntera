use std::fs;

use console::style;

use crate::EnvAction;
use super::ensure_syntara_project;

pub async fn execute(action: EnvAction) -> anyhow::Result<()> {
    match action {
        EnvAction::Show => show().await,
        EnvAction::Set { key, value } => set(&key, &value).await,
        EnvAction::Unset { key } => unset(&key).await,
        EnvAction::Validate => validate().await,
        EnvAction::Setup => setup().await,
    }
}

async fn show() -> anyhow::Result<()> {
    ensure_syntara_project()?;

    println!(
        "\n  {} Environment Variables\n",
        style("*").cyan().bold()
    );

    let content = fs::read_to_string(".env")?;
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let display_value = if is_sensitive(key.trim()) {
                mask_value(value.trim())
            } else {
                value.trim().to_string()
            };
            println!("  {:<30} {}", style(key.trim()).bold(), display_value);
        }
    }

    println!();
    Ok(())
}

async fn set(key: &str, value: &str) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    let env_path = ".env";
    let content = fs::read_to_string(env_path).unwrap_or_default();

    let mut found = false;
    let updated: Vec<String> = content
        .lines()
        .map(|line| {
            if line.starts_with(&format!("{}=", key)) {
                found = true;
                format!("{}={}", key, value)
            } else {
                line.to_string()
            }
        })
        .collect();

    let final_content = if found {
        updated.join("\n")
    } else {
        format!("{}\n{}={}", content.trim_end(), key, value)
    };

    fs::write(env_path, format!("{}\n", final_content.trim()))?;

    println!(
        "  {} Set {}={}",
        style("✓").green().bold(),
        style(key).cyan(),
        if is_sensitive(key) {
            mask_value(value)
        } else {
            value.to_string()
        }
    );

    Ok(())
}

async fn unset(key: &str) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    let env_path = ".env";
    let content = fs::read_to_string(env_path)?;

    let updated: Vec<&str> = content
        .lines()
        .filter(|line| !line.starts_with(&format!("{}=", key)))
        .collect();

    fs::write(env_path, format!("{}\n", updated.join("\n").trim()))?;

    println!(
        "  {} Removed {}",
        style("✓").green().bold(),
        style(key).cyan()
    );

    Ok(())
}

async fn validate() -> anyhow::Result<()> {
    ensure_syntara_project()?;

    println!(
        "\n  {} Validating .env file\n",
        style("*").cyan().bold()
    );

    let required_keys = vec![
        "APP_NAME",
        "APP_ENV",
        "APP_KEY",
        "APP_PORT",
        "DB_DRIVER",
        "DB_HOST",
        "DB_PORT",
        "DB_DATABASE",
    ];

    let content = fs::read_to_string(".env")?;
    let mut missing = Vec::new();
    let mut empty = Vec::new();

    for key in &required_keys {
        let found = content.lines().find(|l| l.starts_with(&format!("{}=", key)));
        match found {
            Some(line) => {
                let value = line.split_once('=').map(|(_, v)| v.trim()).unwrap_or("");
                if value.is_empty() {
                    empty.push(*key);
                    println!("  {} {} is empty", style("⚠").yellow().bold(), key);
                } else {
                    println!("  {} {}", style("✓").green().bold(), key);
                }
            }
            None => {
                missing.push(*key);
                println!("  {} {} is missing", style("✗").red().bold(), key);
            }
        }
    }

    println!();
    if missing.is_empty() && empty.is_empty() {
        println!(
            "  {} All required variables are set.\n",
            style("✓").green().bold()
        );
    } else {
        if !missing.is_empty() {
            println!(
                "  {} Missing: {}\n",
                style("✗").red().bold(),
                missing.join(", ")
            );
        }
        if !empty.is_empty() {
            println!(
                "  {} Empty: {}\n",
                style("⚠").yellow().bold(),
                empty.join(", ")
            );
        }
    }

    Ok(())
}

async fn setup() -> anyhow::Result<()> {
    ensure_syntara_project()?;

    let example_path = ".env.example";
    let env_path = ".env";

    if !std::path::Path::new(example_path).exists() {
        anyhow::bail!(".env.example not found");
    }

    if std::path::Path::new(env_path).exists() {
        use dialoguer::Confirm;
        let overwrite = Confirm::new()
            .with_prompt(".env already exists. Overwrite?")
            .default(false)
            .interact()?;

        if !overwrite {
            println!("  {} Cancelled.", style("→").dim());
            return Ok(());
        }
    }

    fs::copy(example_path, env_path)?;
    println!(
        "  {} Created .env from .env.example\n",
        style("✓").green().bold()
    );

    Ok(())
}

fn is_sensitive(key: &str) -> bool {
    let sensitive = ["KEY", "SECRET", "PASSWORD", "TOKEN", "PRIVATE"];
    sensitive.iter().any(|s| key.to_uppercase().contains(s))
}

fn mask_value(value: &str) -> String {
    if value.len() <= 4 {
        "****".to_string()
    } else {
        format!("{}****{}", &value[..2], &value[value.len() - 2..])
    }
}
