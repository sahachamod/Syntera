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
        style("✨").cyan().bold(),
        style(name).green().bold()
    );

    let (db_type, crypto_mode, infra_mode) = if defaults {
        ("postgres".to_string(), "pqc".to_string(), "fullstack".to_string())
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

    let total_steps: u64 = if infra_mode == "manual" { 12 } else { 15 };
    let pb = ProgressBar::new(total_steps);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.cyan} [{bar:30.cyan/dim}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("█▓░"),
    );

    // ── Step 1: Create Laravel-style directory structure ──
    pb.set_message("Creating directory structure...");
    let dirs = [
        // Backend: src/app/ (Laravel's app/)
        "src/app/http/controllers",
        "src/app/http/middleware",
        "src/app/http/requests",
        "src/app/models",
        "src/app/services",
        "src/app/events",
        "src/app/listeners",
        "src/app/jobs",
        "src/app/mail",
        "src/app/guards",
        "src/app/policies",
        "src/app/providers",
        // Config
        "src/config",
        // Routes
        "src/routes",
        // Bootstrap
        "src/bootstrap",
        // Database (Laravel's database/)
        "database/migrations",
        "database/seeders",
        "database/factories",
        // Resources (Laravel's resources/)
        "resources/views",
        "resources/css",
        "resources/js",
        "resources/lang",
        // Public (Laravel's public/)
        "public/css",
        "public/js",
        "public/images",
        // Storage (Laravel's storage/)
        "storage/app/uploads",
        "storage/logs",
        "storage/cache",
        "storage/framework/sessions",
        "storage/framework/views",
        // Tests
        "tests/unit",
        "tests/integration",
        "tests/e2e",
        // Frontend SPA
        "frontend/src/components",
        "frontend/src/pages",
        "frontend/src/layouts",
        "frontend/src/stores",
        "frontend/src/hooks",
        "frontend/src/utils",
        "frontend/src/types",
        "frontend/src/assets/css",
        "frontend/public",
    ];
    for dir in &dirs {
        fs::create_dir_all(project_path.join(dir))?;
    }
    pb.inc(1);

    // ── Step 2: Generate application key ──
    pb.set_message("Generating application key...");
    let app_key = generate_app_key();
    pb.inc(1);

    let data = ProjectData {
        project_name: name.to_string(),
        crate_name: name.replace('-', "_"),
        db_type: db_type.clone(),
        crypto_mode: crypto_mode.clone(),
        app_key,
        infra_mode: infra_mode.clone(),
        app_port: 3000,
    };

    // ── Step 3: Initialize template engine ──
    pb.set_message("Initializing template engine...");
    let engine = TemplateEngine::new()?;
    pb.inc(1);

    // ── Step 4: Write core project files ──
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

    // ── Step 5: Write backend app structure ──
    pb.set_message("Scaffolding backend architecture...");
    for (template, output) in TemplateEngine::backend_templates() {
        let content = engine.render(template, &data)?;
        let out_path = project_path.join(output);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&out_path, content)?;
    }
    pb.inc(2);

    // ── Step 6: Write frontend structure ──
    pb.set_message("Scaffolding frontend architecture...");
    for (template, output) in TemplateEngine::frontend_templates() {
        let content = engine.render(template, &data)?;
        let out_path = project_path.join(output);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&out_path, content)?;
    }
    pb.inc(1);

    // ── Step 7: Write resources & storage ──
    pb.set_message("Setting up resources & storage...");
    for (template, output) in TemplateEngine::resource_templates() {
        let content = engine.render(template, &data)?;
        let out_path = project_path.join(output);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&out_path, content)?;
    }
    // Create .gitkeep files for empty directories
    for dir in &[
        "storage/app/uploads", "storage/logs", "storage/cache",
        "storage/framework/sessions", "storage/framework/views",
        "database/factories",
    ] {
        fs::write(project_path.join(dir).join(".gitkeep"), "")?;
    }
    pb.inc(1);

    // ── Step 8: Docker infrastructure ──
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
            // Terraform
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

            // Ansible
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

    // ── Step 9: Initialize git ──
    pb.set_message("Initializing git repository...");
    let _ = Command::new("git")
        .arg("init")
        .current_dir(project_path)
        .output();
    pb.inc(1);

    // ── Step 10: Finalize ──
    pb.set_message("Finalizing...");
    fs::write(
        project_path.join(".env.example"),
        fs::read_to_string(project_path.join(".env"))?,
    )?;
    pb.inc(1);

    pb.finish_and_clear();

    // ── Success output ──
    println!();
    println!(
        "  {} Project {} created successfully!\n",
        style("✅").green().bold(),
        style(name).green().bold()
    );
    println!("  {}  Configuration:", style("⚙").cyan());
    println!("     Database:       {}", style(&db_type).cyan());
    println!("     Crypto:         {}", style(&crypto_mode).cyan());
    println!("     Infrastructure: {}", style(&infra_mode).cyan());
    println!();
    println!("  {}  Project Structure:", style("📁").cyan());
    println!("     src/app/           Application code (controllers, models, services)");
    println!("     src/config/        Configuration files");
    println!("     src/routes/        Route definitions (web.rs, api.rs)");
    println!("     src/bootstrap/     Application bootstrapping");
    println!("     database/          Migrations, seeders, factories");
    println!("     resources/         Views, CSS, JS, translations");
    println!("     public/            Static assets served directly");
    println!("     storage/           Logs, cache, uploads");
    println!("     tests/             Unit, integration, e2e tests");
    println!("     frontend/          SPA frontend (Vite-powered)");
    if infra_mode != "manual" {
        println!("     docker/            Docker configuration");
    }
    if infra_mode == "fullstack" {
        println!("     infra/terraform/   AWS infrastructure");
        println!("     infra/ansible/     Server provisioning");
    }
    println!();
    println!("  {}  Get started:", style("🚀").cyan());
    println!("     cd {}", name);
    if infra_mode != "manual" {
        println!("     make dev                              Start with Docker (hot reload)");
    }
    println!("     syntara serve                         Start dev server");
    println!("     cd frontend && npm install && npm run dev   Start frontend");
    println!();
    println!("  {}  Generate code:", style("🔧").cyan());
    println!("     syntara generate controller <name>    app/http/controllers/");
    println!("     syntara generate model <name>         app/models/");
    println!("     syntara generate service <name>       app/services/");
    println!("     syntara generate resource <name>      Full CRUD (6 files)");
    println!("     syntara generate migration <name>     database/migrations/");
    println!();

    Ok(())
}

fn generate_app_key() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let key: Vec<u8> = (0..32).map(|_| rng.gen()).collect();
    format!("syntara:{}", base64_encode(&key))
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}
