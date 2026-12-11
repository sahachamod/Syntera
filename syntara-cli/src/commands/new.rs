use std::fs;
use std::path::Path;
use std::process::Command;

use console::style;
use dialoguer::{Select, theme::ColorfulTheme};
use indicatif::{ProgressBar, ProgressStyle};

use crate::templates::{TemplateEngine, ProjectData};

pub async fn execute(name: &str, defaults: bool) -> anyhow::Result<()> {
    let project_path = Path::new(name);

    if project_path.exists() {
        anyhow::bail!("Directory '{}' already exists", name);
    }

    println!(
        "\n{} Creating new Syntara project: {}\n",
        style("*").cyan().bold(),
        style(name).green().bold()
    );

    let (db_type, crypto_mode, infra_mode) = if defaults {
        ("postgres".to_string(), "argon2".to_string(), "fullstack".to_string())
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
        };

        let crypto_options = vec![
            "Post-Quantum (Kyber + Dilithium) [Recommended]",
            "Argon2id",
            "Bcrypt",
            "Scrypt",
        ];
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
        };

        let infra_options = vec![
            "Full Stack (Docker + Terraform + Ansible) [Recommended]",
            "Docker Only",
            "Manual (no containers)",
        ];
        let infra_idx = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select infrastructure mode")
            .items(&infra_options)
            .default(0)
            .interact()?;
        let infra_mode = match infra_idx {
            0 => "fullstack",
            1 => "docker",
            2 => "manual",
            _ => "fullstack",
        };

        (db_type.to_string(), crypto_mode.to_string(), infra_mode.to_string())
    };

    let total_steps = if infra_mode == "manual" { 10 } else { 13 };
    let pb = ProgressBar::new(total_steps);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.cyan} [{bar:30.cyan/dim}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("=> "),
    );

    pb.set_message("Creating directory structure...");
    let dirs = [
        "src/controllers",
        "src/models",
        "src/middleware",
        "src/routes",
        "src/config",
        "src/services",
        "src/guards",
        "src/events",
        "src/listeners",
        "src/jobs",
        "src/mail",
        "src/channels",
        "src/dto",
        "src/validators",
        "migrations",
        "seeds",
        "tests",
        "static",
        "views",
    ];
    for dir in &dirs {
        fs::create_dir_all(project_path.join(dir))?;
    }
    pb.inc(1);

    pb.set_message("Generating application key...");
    let app_key = generate_app_key();
    pb.inc(1);

    let data = ProjectData {
        project_name: name.to_string(),
        db_type: db_type.clone(),
        crypto_mode: crypto_mode.clone(),
        app_key,
        infra_mode: infra_mode.clone(),
        app_port: 3000,
    };

    pb.set_message("Rendering templates...");
    let engine = TemplateEngine::new()?;
    pb.inc(1);

    pb.set_message("Writing project files...");
    for (template, output) in TemplateEngine::project_templates() {
        let content = engine.render(template, &data)?;
        let out_path = project_path.join(output);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&out_path, content)?;
    }
    pb.inc(2);

    if infra_mode != "manual" {
        pb.set_message("Generating Docker configuration...");
        fs::create_dir_all(project_path.join("docker"))?;
        for (template, output) in TemplateEngine::docker_templates() {
            let content = engine.render(template, &data)?;
            let out_path = project_path.join(output);
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&out_path, content)?;
        }
        pb.inc(1);

        if infra_mode == "fullstack" {
            pb.set_message("Generating Terraform infrastructure...");
            let tf_dirs = [
                "infra/terraform/modules/networking",
                "infra/terraform/modules/database",
                "infra/terraform/modules/app",
            ];
            for d in &tf_dirs {
                fs::create_dir_all(project_path.join(d))?;
            }
            for (template, output) in TemplateEngine::terraform_templates() {
                let content = engine.render(template, &data)?;
                let out_path = project_path.join(output);
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&out_path, content)?;
            }
            pb.inc(1);

            pb.set_message("Generating Ansible playbooks...");
            let ansible_dirs = [
                "infra/ansible/inventory",
                "infra/ansible/group_vars",
                "infra/ansible/roles/security/tasks",
                "infra/ansible/roles/app/tasks",
                "infra/ansible/roles/database/tasks",
                "infra/ansible/roles/monitoring/tasks",
            ];
            for d in &ansible_dirs {
                fs::create_dir_all(project_path.join(d))?;
            }
            for (template, output) in TemplateEngine::ansible_templates() {
                let content = engine.render(template, &data)?;
                let out_path = project_path.join(output);
                if let Some(parent) = out_path.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(&out_path, content)?;
            }
            pb.inc(1);
        }
    }

    pb.set_message("Creating configuration files...");
    fs::write(
        project_path.join("src/config/mod.rs"),
        "pub mod database;\npub mod crypto;\npub mod app;\n",
    )?;
    fs::write(
        project_path.join("src/config/database.rs"),
        generate_db_config(&db_type),
    )?;
    fs::write(
        project_path.join("src/config/crypto.rs"),
        generate_crypto_config(&crypto_mode),
    )?;
    fs::write(
        project_path.join("src/config/app.rs"),
        generate_app_config(),
    )?;
    pb.inc(2);

    pb.set_message("Initializing git repository...");
    let _ = Command::new("git")
        .arg("init")
        .current_dir(project_path)
        .output();
    pb.inc(1);

    pb.set_message("Finalizing...");
    fs::write(project_path.join(".env.example"), fs::read_to_string(project_path.join(".env"))?)?;
    pb.inc(1);

    pb.finish_and_clear();

    println!("\n{} Project {} created successfully!\n", style("✓").green().bold(), style(name).green().bold());
    println!("  Database:       {}", style(&db_type).cyan());
    println!("  Crypto:         {}", style(&crypto_mode).cyan());
    println!("  Infrastructure: {}", style(&infra_mode).cyan());
    println!();
    println!("  {} Get started:", style("→").cyan());
    println!("    cd {}", name);
    println!("    syntara key generate");
    if infra_mode != "manual" {
        println!("    make dev                              Start with Docker (hot reload)");
    }
    println!("    syntara serve                         Start without Docker");
    println!();
    println!("  {} Useful commands:", style("→").cyan());
    println!("    syntara generate controller <name>    Create a controller");
    println!("    syntara generate model <name>          Create a model");
    println!("    syntara generate resource <name>       Create full CRUD resource");
    println!("    syntara db migrate                     Run migrations");
    if infra_mode == "fullstack" {
        println!("    syntara infra status                   Check infrastructure");
        println!("    make tf-plan                           Preview Terraform changes");
        println!("    make ansible-deploy                    Deploy with Ansible");
    }
    println!("    syntara doctor                         Check system health");
    println!();

    Ok(())
}

fn generate_app_key() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let key: Vec<u8> = (0..32).map(|_| rng.gen()).collect();
    base64_encode(&key)
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

fn generate_db_config(db_type: &str) -> String {
    format!(
        r#"use syntara_core::config::Config;

pub fn database_config(config: &Config) -> syntara_orm::ConnectionConfig {{
    syntara_orm::ConnectionConfig {{
        driver: "{}".to_string(),
        host: config.get_string("DB_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
        port: config.get::<u16>("DB_PORT").unwrap_or({}),
        database: config.get_string("DB_DATABASE").unwrap_or_else(|_| "syntara".into()),
        username: config.get_string("DB_USERNAME").unwrap_or_else(|_| "syntara".into()),
        password: config.get_string("DB_PASSWORD").unwrap_or_default(),
        pool_size: config.get::<u32>("DB_POOL_SIZE").unwrap_or(10),
        ssl_mode: config.get_string("DB_SSL_MODE").unwrap_or_else(|_| "prefer".into()),
    }}
}}
"#,
        db_type,
        match db_type {
            "postgres" => 5432,
            "mysql" => 3306,
            "sqlite" => 0,
            "mongodb" => 27017,
            _ => 5432,
        }
    )
}

fn generate_crypto_config(crypto_mode: &str) -> String {
    format!(
        r#"use syntara_crypto::config::CryptoConfig;

pub fn crypto_config() -> CryptoConfig {{
    CryptoConfig {{
        default_hasher: "{}".to_string(),
        pqc_enabled: {},
        encryption_algorithm: "aes-256-gcm".to_string(),
        pqc_kem: "kyber1024".to_string(),
        pqc_sign: "dilithium5".to_string(),
        key_rotation_days: 90,
    }}
}}
"#,
        match crypto_mode {
            "pqc" => "argon2",
            other => other,
        },
        crypto_mode == "pqc"
    )
}

fn generate_app_config() -> String {
    r#"use syntara_core::config::Config;

pub struct AppConfig {
    pub name: String,
    pub env: String,
    pub debug: bool,
    pub host: String,
    pub port: u16,
    pub log_level: String,
}

impl AppConfig {
    pub fn from_config(config: &Config) -> Self {
        Self {
            name: config.get_string("APP_NAME").unwrap_or_else(|_| "Syntara App".into()),
            env: config.get_string("APP_ENV").unwrap_or_else(|_| "development".into()),
            debug: config.get::<bool>("APP_DEBUG").unwrap_or(true),
            host: config.get_string("APP_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            port: config.get::<u16>("APP_PORT").unwrap_or(3000),
            log_level: config.get_string("LOG_LEVEL").unwrap_or_else(|_| "info".into()),
        }
    }
}
"#
    .to_string()
}
