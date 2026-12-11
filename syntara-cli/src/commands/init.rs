use std::fs;
use std::path::Path;

use console::style;
use dialoguer::{Select, theme::ColorfulTheme};

pub async fn execute(defaults: bool) -> anyhow::Result<()> {
    if Path::new("syntara.toml").exists() {
        anyhow::bail!("syntara.toml already exists. This is already a Syntara project.");
    }

    println!(
        "\n  {} Initializing Syntara in existing project...\n",
        style("*").cyan().bold()
    );

    let (db_type, crypto_mode) = if defaults {
        ("postgres".to_string(), "argon2".to_string())
    } else {
        let db_options = vec!["PostgreSQL", "MySQL", "SQLite", "MongoDB"];
        let db_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select database")
            .items(&db_options)
            .default(0)
            .interact()?;
        let db_type = match db_idx {
            0 => "postgres",
            1 => "mysql",
            2 => "sqlite",
            3 => "mongodb",
            _ => "postgres",
        }
        .to_string();

        let crypto_options = vec!["Post-Quantum (Kyber + Dilithium)", "Argon2id", "Bcrypt", "Scrypt"];
        let crypto_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select default password hashing")
            .items(&crypto_options)
            .default(0)
            .interact()?;
        let crypto_mode = match crypto_idx {
            0 => "pqc",
            1 => "argon2",
            2 => "bcrypt",
            3 => "scrypt",
            _ => "pqc",
        }
        .to_string();

        (db_type, crypto_mode)
    };

    let dirs = [
        "src/controllers", "src/models", "src/middleware", "src/routes",
        "src/config", "src/services", "src/guards", "src/events",
        "src/jobs", "migrations", "seeds", "tests", "static", "views",
    ];

    for dir in &dirs {
        fs::create_dir_all(dir)?;
    }

    let syntara_toml = format!(
        r#"[app]
name = "syntara-app"
version = "0.1.0"

[database]
driver = "{db_type}"

[crypto]
default_hasher = "{hasher}"
pqc_enabled = {pqc}
"#,
        db_type = db_type,
        hasher = if crypto_mode == "pqc" { "argon2" } else { &crypto_mode },
        pqc = crypto_mode == "pqc",
    );

    fs::write("syntara.toml", syntara_toml)?;

    if !Path::new(".env").exists() {
        let env = format!(
            "APP_NAME=syntara-app\nAPP_ENV=development\nAPP_KEY=\nAPP_PORT=3000\n\nDB_DRIVER={}\nDB_HOST=127.0.0.1\nDB_PORT={}\nDB_DATABASE=syntara\nDB_USERNAME=syntara\nDB_PASSWORD=\n",
            db_type,
            match db_type.as_str() {
                "postgres" => "5432",
                "mysql" => "3306",
                "mongodb" => "27017",
                _ => "0",
            }
        );
        fs::write(".env", env)?;
    }

    println!("  {} Created syntara.toml", style("✓").green().bold());
    println!("  {} Created directory structure", style("✓").green().bold());
    println!("  {} Created .env", style("✓").green().bold());
    println!(
        "\n  {} Syntara initialized. Run 'syntara key generate' next.\n",
        style("✓").green().bold()
    );

    Ok(())
}
