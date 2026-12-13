use std::fs;
use std::process::Command;

use console::style;

pub async fn execute() -> anyhow::Result<()> {
    println!(
        "\n  {} Syntara Doctor - System Health Check\n",
        style("*").cyan().bold()
    );

    let mut issues = Vec::new();

    print_check("Rust toolchain", check_rust(), &mut issues);
    print_check("Cargo available", check_cargo(), &mut issues);
    print_check("Project structure", check_project_structure(), &mut issues);
    print_check(".env file exists", check_env_file(), &mut issues);
    print_check("APP_KEY configured", check_app_key(), &mut issues);
    print_check("Database configuration", check_db_config(), &mut issues);
    print_check("Crypto configuration", check_crypto_config(), &mut issues);
    print_check("Migrations directory", check_dir("migrations"), &mut issues);
    print_check(
        "Controllers directory",
        check_dir("src/controllers"),
        &mut issues,
    );
    print_check("Models directory", check_dir("src/models"), &mut issues);
    print_check("Git repository", check_git(), &mut issues);
    print_check("Cargo.toml valid", check_cargo_toml(), &mut issues);

    println!();

    if issues.is_empty() {
        println!(
            "  {} All checks passed! Your Syntara project is healthy.\n",
            style("✓").green().bold()
        );
    } else {
        println!(
            "  {} {} issue(s) found:\n",
            style("⚠").yellow().bold(),
            issues.len()
        );
        for (i, issue) in issues.iter().enumerate() {
            println!("  {}. {}", i + 1, issue);
        }
        println!();
    }

    Ok(())
}

fn print_check(name: &str, result: CheckResult, issues: &mut Vec<String>) {
    match result {
        CheckResult::Pass(msg) => {
            println!(
                "  {} {} {}",
                style("✓").green().bold(),
                name,
                style(msg).dim()
            );
        }
        CheckResult::Warn(msg) => {
            println!(
                "  {} {} {}",
                style("⚠").yellow().bold(),
                name,
                style(&msg).yellow()
            );
            issues.push(format!("{}: {}", name, msg));
        }
        CheckResult::Fail(msg) => {
            println!(
                "  {} {} {}",
                style("✗").red().bold(),
                name,
                style(&msg).red()
            );
            issues.push(format!("{}: {}", name, msg));
        }
    }
}

enum CheckResult {
    Pass(String),
    Warn(String),
    Fail(String),
}

fn check_rust() -> CheckResult {
    match Command::new("rustc").arg("--version").output() {
        Ok(output) => {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            CheckResult::Pass(format!("({})", version))
        }
        Err(_) => CheckResult::Fail("Rust not installed. Visit https://rustup.rs".into()),
    }
}

fn check_cargo() -> CheckResult {
    match Command::new("cargo").arg("--version").output() {
        Ok(_) => CheckResult::Pass(String::new()),
        Err(_) => CheckResult::Fail("Cargo not found".into()),
    }
}

fn check_project_structure() -> CheckResult {
    if !std::path::Path::new("syntara.toml").exists() {
        return CheckResult::Fail("syntara.toml not found. Not a Syntara project.".into());
    }
    CheckResult::Pass(String::new())
}

fn check_env_file() -> CheckResult {
    if !std::path::Path::new(".env").exists() {
        return CheckResult::Warn("Run 'syntara env setup' to create from .env.example".into());
    }
    CheckResult::Pass(String::new())
}

fn check_app_key() -> CheckResult {
    match fs::read_to_string(".env") {
        Ok(content) => {
            if content
                .lines()
                .any(|l| l.starts_with("APP_KEY=") && l.len() > 12)
            {
                CheckResult::Pass(String::new())
            } else {
                CheckResult::Warn("Run 'syntara key generate' to set an application key".into())
            }
        }
        Err(_) => CheckResult::Warn("No .env file".into()),
    }
}

fn check_db_config() -> CheckResult {
    match fs::read_to_string(".env") {
        Ok(content) => {
            if content
                .lines()
                .any(|l| l.starts_with("DB_DRIVER=") || l.starts_with("DB_CONNECTION="))
            {
                CheckResult::Pass(String::new())
            } else {
                CheckResult::Warn("No database driver configured in .env".into())
            }
        }
        Err(_) => CheckResult::Warn("No .env file".into()),
    }
}

fn check_crypto_config() -> CheckResult {
    match fs::read_to_string("syntara.toml") {
        Ok(content) => {
            if content.contains("[crypto]") {
                CheckResult::Pass(String::new())
            } else {
                CheckResult::Warn("No [crypto] section in syntara.toml".into())
            }
        }
        Err(_) => CheckResult::Warn("syntara.toml not readable".into()),
    }
}

fn check_dir(path: &str) -> CheckResult {
    if std::path::Path::new(path).exists() {
        CheckResult::Pass(String::new())
    } else {
        CheckResult::Warn(format!("Directory '{}' not found", path))
    }
}

fn check_git() -> CheckResult {
    if std::path::Path::new(".git").exists() {
        CheckResult::Pass(String::new())
    } else {
        CheckResult::Warn("Not a git repository. Run 'git init'".into())
    }
}

fn check_cargo_toml() -> CheckResult {
    match fs::read_to_string("Cargo.toml") {
        Ok(content) => {
            if content.contains("[package]") && content.contains("syntara-core") {
                CheckResult::Pass(String::new())
            } else if content.contains("[package]") {
                CheckResult::Warn("Cargo.toml exists but syntara-core dependency not found".into())
            } else {
                CheckResult::Fail("Invalid Cargo.toml".into())
            }
        }
        Err(_) => CheckResult::Fail("Cargo.toml not found".into()),
    }
}
