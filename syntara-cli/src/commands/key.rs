use std::fs;

use console::style;

use crate::KeyAction;
use super::ensure_syntara_project;

pub async fn execute(action: KeyAction) -> anyhow::Result<()> {
    match action {
        KeyAction::Generate { show, force } => generate_secret("APP_KEY", "Application key", "syntara:", 32, show, force).await,
        KeyAction::Rotate => rotate().await,
        KeyAction::Jwt { show, force } => generate_secret("JWT_SECRET", "JWT secret", "", 64, show, force).await,
        KeyAction::Session { show, force } => generate_secret("SESSION_SECRET", "Session secret", "", 48, show, force).await,
        KeyAction::Csrf { show, force } => generate_secret("CSRF_SECRET", "CSRF secret", "", 32, show, force).await,
        KeyAction::All { force } => generate_all(force).await,
    }
}

async fn generate_secret(env_key: &str, label: &str, prefix: &str, bytes: usize, show: bool, force: bool) -> anyhow::Result<()> {
    let key = generate_key(prefix, bytes);

    if show {
        println!("\n  {} {}\n", style(format!("{}=", env_key)).bold(), style(&key).green());
        return Ok(());
    }

    ensure_syntara_project()?;
    write_env_key(env_key, &key, force)?;

    println!(
        "\n  {} {} set successfully.\n",
        style("✓").green().bold(),
        label
    );

    Ok(())
}

async fn generate_all(force: bool) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    let keys = [
        ("APP_KEY", "Application key", "syntara:", 32),
        ("JWT_SECRET", "JWT secret", "", 64),
        ("SESSION_SECRET", "Session secret", "", 48),
        ("CSRF_SECRET", "CSRF secret", "", 32),
    ];

    println!("\n  {} Generating all security keys...\n", style("🔐").bold());

    for (env_key, label, prefix, bytes) in keys {
        let key = generate_key(prefix, bytes);
        match write_env_key(env_key, &key, force) {
            Ok(()) => {
                println!(
                    "  {} {} configured",
                    style("✓").green().bold(),
                    label
                );
            }
            Err(e) => {
                println!(
                    "  {} {} — {}",
                    style("⚠").yellow().bold(),
                    label,
                    e
                );
            }
        }
    }

    println!(
        "\n  {} All security keys configured.\n",
        style("✓").green().bold()
    );

    Ok(())
}

async fn rotate() -> anyhow::Result<()> {
    ensure_syntara_project()?;

    let old_key = read_env_key("APP_KEY")?;
    let new_key = generate_key("syntara:", 32);

    write_env_key("APP_KEY", &new_key, true)?;

    if !old_key.is_empty() {
        write_env_key("APP_KEY_PREVIOUS", &old_key, true)?;
    }

    println!(
        "\n  {} Application key rotated. Previous key saved as APP_KEY_PREVIOUS.\n",
        style("✓").green().bold()
    );

    Ok(())
}

fn generate_key(prefix: &str, bytes: usize) -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let key: Vec<u8> = (0..bytes).map(|_| rng.gen::<u8>()).collect();
    format!("{}{}", prefix, base64_encode(&key))
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

fn read_env_key(key: &str) -> anyhow::Result<String> {
    let content = fs::read_to_string(".env").unwrap_or_default();
    for line in content.lines() {
        if let Some(val) = line.strip_prefix(&format!("{}=", key)) {
            return Ok(val.trim().to_string());
        }
    }
    Ok(String::new())
}

fn write_env_key(key: &str, value: &str, force: bool) -> anyhow::Result<()> {
    let env_path = ".env";
    let content = fs::read_to_string(env_path).unwrap_or_default();
    let prefix = format!("{}=", key);

    let has_key = content.lines().any(|l| l.starts_with(&prefix) && l.len() > prefix.len() + 2);

    if has_key && !force {
        anyhow::bail!("{} already exists. Use --force to overwrite.", key);
    }

    let new_content = if content.lines().any(|l| l.starts_with(&prefix)) {
        content
            .lines()
            .map(|line| {
                if line.starts_with(&prefix) {
                    format!("{}{}", prefix, value)
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        if content.is_empty() {
            format!("{}{}", prefix, value)
        } else {
            format!("{}\n{}{}", content.trim_end(), prefix, value)
        }
    };

    fs::write(env_path, format!("{}\n", new_content.trim_end()))?;
    Ok(())
}

pub fn generate_secret_value(prefix: &str, bytes: usize) -> String {
    generate_key(prefix, bytes)
}
