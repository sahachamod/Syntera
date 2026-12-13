use std::fs;
use std::process::Command;

use console::style;

pub async fn execute() -> anyhow::Result<()> {
    println!(
        "\n  {} Syntara Framework Information\n",
        style("*").cyan().bold()
    );

    println!(
        "  {:<20} {}",
        style("Syntara Version:").bold(),
        env!("CARGO_PKG_VERSION")
    );

    let rust_version = Command::new("rustc")
        .arg("--version")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "not found".to_string());
    println!("  {:<20} {}", style("Rust:").bold(), rust_version);

    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    println!("  {:<20} {} ({})", style("Platform:").bold(), os, arch);

    println!();

    if let Ok(syntara_toml) = fs::read_to_string("syntara.toml") {
        println!("  {} Project Configuration\n", style("*").cyan().bold());

        for line in syntara_toml.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                println!(
                    "  {:<20} {}",
                    style(format!("{}:", key.trim())).bold(),
                    value.trim().trim_matches('"')
                );
            }
        }

        println!();
    }

    if let Ok(env) = fs::read_to_string(".env") {
        let db_type = env
            .lines()
            .find(|l| l.starts_with("DB_DRIVER=") || l.starts_with("DB_CONNECTION="))
            .and_then(|l| l.split_once('='))
            .map(|(_, v)| v.to_string())
            .unwrap_or_else(|| "not configured".into());

        let crypto_mode = env
            .lines()
            .find(|l| l.starts_with("CRYPTO_HASHER="))
            .and_then(|l| l.split_once('='))
            .map(|(_, v)| v.to_string())
            .unwrap_or_else(|| "default".into());

        let app_env = env
            .lines()
            .find(|l| l.starts_with("APP_ENV="))
            .and_then(|l| l.split_once('='))
            .map(|(_, v)| v.to_string())
            .unwrap_or_else(|| "development".into());

        println!("  {} Runtime\n", style("*").cyan().bold());
        println!("  {:<20} {}", style("Environment:").bold(), app_env);
        println!("  {:<20} {}", style("Database:").bold(), db_type);
        println!("  {:<20} {}", style("Crypto:").bold(), crypto_mode);

        let has_key = env
            .lines()
            .any(|l| l.starts_with("APP_KEY=") && l.len() > 10);
        println!(
            "  {:<20} {}",
            style("APP_KEY:").bold(),
            if has_key {
                style("set").green()
            } else {
                style("NOT SET").red()
            }
        );
    }

    println!();
    Ok(())
}
