use std::fs;

use console::style;

use crate::KeyAction;
use super::ensure_syntara_project;

pub async fn execute(action: KeyAction) -> anyhow::Result<()> {
    match action {
        KeyAction::Generate { show, force } => generate(show, force).await,
        KeyAction::Rotate => rotate().await,
    }
}

async fn generate(show: bool, force: bool) -> anyhow::Result<()> {
    let key = generate_key();

    if show {
        println!("\n  {} {}\n", style("APP_KEY=").bold(), style(&key).green());
        return Ok(());
    }

    ensure_syntara_project()?;

    let env_path = ".env";
    let content = fs::read_to_string(env_path).unwrap_or_default();

    let has_key = content.lines().any(|l| l.starts_with("APP_KEY=") && l.len() > 10);

    if has_key && !force {
        anyhow::bail!(
            "APP_KEY already exists. Use --force to overwrite or --show to display a new key."
        );
    }

    let new_content = if content.lines().any(|l| l.starts_with("APP_KEY=")) {
        content
            .lines()
            .map(|line| {
                if line.starts_with("APP_KEY=") {
                    format!("APP_KEY={}", key)
                } else {
                    line.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    } else {
        format!("APP_KEY={}\n{}", key, content)
    };

    fs::write(env_path, new_content)?;

    println!(
        "\n  {} Application key set successfully.\n",
        style("✓").green().bold()
    );

    Ok(())
}

async fn rotate() -> anyhow::Result<()> {
    ensure_syntara_project()?;

    let old_key = get_current_key()?;
    let new_key = generate_key();

    let env_content = fs::read_to_string(".env")?;
    let updated = env_content
        .lines()
        .map(|line| {
            if line.starts_with("APP_KEY=") {
                format!("APP_KEY={}", new_key)
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    fs::write(".env", &updated)?;

    if !old_key.is_empty() {
        let backup = format!("APP_KEY_PREVIOUS={}", old_key);
        let final_content = if updated.contains("APP_KEY_PREVIOUS=") {
            updated
                .lines()
                .map(|line| {
                    if line.starts_with("APP_KEY_PREVIOUS=") {
                        backup.clone()
                    } else {
                        line.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            format!("{}\n{}", updated, backup)
        };
        fs::write(".env", final_content)?;
    }

    println!(
        "\n  {} Application key rotated. Previous key saved as APP_KEY_PREVIOUS.\n",
        style("✓").green().bold()
    );

    Ok(())
}

fn generate_key() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let key: Vec<u8> = (0..32).map(|_| rng.gen::<u8>()).collect();
    format!("base64:{}", base64_encode(&key))
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

fn get_current_key() -> anyhow::Result<String> {
    let content = fs::read_to_string(".env")?;
    for line in content.lines() {
        if let Some(val) = line.strip_prefix("APP_KEY=") {
            return Ok(val.trim().to_string());
        }
    }
    Ok(String::new())
}
