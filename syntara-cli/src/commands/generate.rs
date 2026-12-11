use std::fs;
use std::path::Path;

use console::style;

use crate::GenerateComponent;
use crate::templates::{TemplateEngine, ComponentData};
use super::{ensure_syntara_project, to_pascal_case, to_snake_case};

pub async fn execute(component: GenerateComponent) -> anyhow::Result<()> {
    ensure_syntara_project()?;
    let engine = TemplateEngine::new()?;

    match component {
        GenerateComponent::Controller { name, api } => {
            generate_file(&engine, "controller", &name, "src/app/http/controllers", Some(api))?;
        }
        GenerateComponent::Model { name, migration } => {
            generate_file(&engine, "model", &name, "src/app/models", None)?;
            if migration {
                let migration_name = format!("create_{}_table", to_snake_case(&name));
                generate_migration(&engine, &migration_name)?;
            }
        }
        GenerateComponent::Migration { name } => {
            generate_migration(&engine, &name)?;
        }
        GenerateComponent::Middleware { name } => {
            generate_file(&engine, "middleware", &name, "src/app/http/middleware", None)?;
        }
        GenerateComponent::Service { name } => {
            generate_file(&engine, "service", &name, "src/app/services", None)?;
        }
        GenerateComponent::Guard { name } => {
            generate_file(&engine, "guard", &name, "src/app/guards", None)?;
        }
        GenerateComponent::Module { name } => {
            println!(
                "\n  {} Generating module: {}\n",
                style("⚡").cyan().bold(),
                style(to_pascal_case(&name)).green().bold()
            );
            generate_file(&engine, "controller", &name, "src/app/http/controllers", Some(false))?;
            generate_file(&engine, "service", &name, "src/app/services", None)?;
            generate_file(&engine, "model", &name, "src/app/models", None)?;
            generate_file(&engine, "dto", &name, "src/app/http/requests", None)?;
            let migration_name = format!("create_{}_table", to_snake_case(&name));
            generate_migration(&engine, &migration_name)?;
            println!(
                "\n  {} Module {} generated!",
                style("✅").green().bold(),
                style(to_pascal_case(&name)).cyan()
            );
            println!("    - Controller:  src/app/http/controllers/{}.rs", to_snake_case(&name));
            println!("    - Service:     src/app/services/{}.rs", to_snake_case(&name));
            println!("    - Model:       src/app/models/{}.rs", to_snake_case(&name));
            println!("    - Request:     src/app/http/requests/{}.rs", to_snake_case(&name));
            println!("    - Migration:   database/migrations/.._{}.rs", to_snake_case(&migration_name));
            println!();
            return Ok(());
        }
        GenerateComponent::Seed { name } => {
            generate_file(&engine, "seed", &name, "database/seeders", None)?;
        }
        GenerateComponent::Test { name } => {
            generate_file(&engine, "test", &name, "tests/unit", None)?;
        }
        GenerateComponent::Resource { name, api } => {
            generate_resource(&engine, &name, api)?;
            return Ok(());
        }
        GenerateComponent::Dto { name } => {
            generate_file(&engine, "dto", &name, "src/app/http/requests", None)?;
        }
        GenerateComponent::Validator { name } => {
            generate_file(&engine, "validator", &name, "src/app/http/requests", None)?;
        }
        GenerateComponent::Event { name } => {
            generate_file(&engine, "event", &name, "src/app/events", None)?;
        }
        GenerateComponent::Listener { name, event } => {
            let data = ComponentData::new(&name).with_event(event);
            let content = engine.render("listener", &data)?;
            let dir = Path::new("src/app/listeners");
            fs::create_dir_all(dir)?;
            let file_path = dir.join(format!("{}.rs", to_snake_case(&name)));
            write_file(&file_path, &content, "listener", &name)?;
        }
        GenerateComponent::Job { name } => {
            generate_file(&engine, "job", &name, "src/app/jobs", None)?;
        }
        GenerateComponent::Mail { name } => {
            generate_file(&engine, "mail", &name, "src/app/mail", None)?;
        }
        GenerateComponent::Channel { name } => {
            generate_file(&engine, "channel", &name, "src/app/http/controllers", None)?;
        }
    }

    Ok(())
}

fn generate_file(
    engine: &TemplateEngine,
    template: &str,
    name: &str,
    dir: &str,
    api: Option<bool>,
) -> anyhow::Result<()> {
    let mut data = ComponentData::new(name);
    if let Some(api_flag) = api {
        data = data.with_api(api_flag);
    }

    let content = engine.render(template, &data)?;
    let dir_path = Path::new(dir);
    fs::create_dir_all(dir_path)?;

    let file_path = dir_path.join(format!("{}.rs", to_snake_case(name)));
    write_file(&file_path, &content, template, name)
}

fn generate_migration(engine: &TemplateEngine, name: &str) -> anyhow::Result<()> {
    let data = ComponentData::new(name);
    let content = engine.render("migration", &data)?;

    let dir = Path::new("database/migrations");
    fs::create_dir_all(dir)?;

    let filename = format!("{}_{}.rs", data.timestamp, to_snake_case(name));
    let file_path = dir.join(&filename);
    write_file(&file_path, &content, "migration", name)
}

fn generate_resource(engine: &TemplateEngine, name: &str, api: bool) -> anyhow::Result<()> {
    println!(
        "\n  {} Generating resource: {}\n",
        style("⚡").cyan().bold(),
        style(to_pascal_case(name)).green().bold()
    );

    generate_file(engine, "controller", name, "src/app/http/controllers", Some(api))?;
    generate_file(engine, "model", name, "src/app/models", None)?;
    generate_file(engine, "service", name, "src/app/services", None)?;
    generate_file(engine, "dto", name, "src/app/http/requests", None)?;

    let migration_name = format!("create_{}_table", to_snake_case(name));
    generate_migration(engine, &migration_name)?;

    generate_file(engine, "test", name, "tests/unit", None)?;

    println!(
        "\n  {} Resource {} generated successfully!\n",
        style("✅").green().bold(),
        style(to_pascal_case(name)).cyan()
    );
    println!("    {}  Files created:", style("📁").cyan());
    println!("    - Controller:  src/app/http/controllers/{}.rs", to_snake_case(name));
    println!("    - Model:       src/app/models/{}.rs", to_snake_case(name));
    println!("    - Service:     src/app/services/{}.rs", to_snake_case(name));
    println!("    - Request:     src/app/http/requests/{}.rs", to_snake_case(name));
    println!("    - Migration:   database/migrations/.._{}.rs", to_snake_case(&migration_name));
    println!("    - Test:        tests/unit/{}.rs", to_snake_case(name));
    println!();
    println!("    {}  Next steps:", style("→").cyan());
    println!("    1. Add routes in src/routes/api.rs");
    println!("    2. Register model in src/app/models/mod.rs");
    println!("    3. Run: syntara db migrate");
    println!();

    Ok(())
}

fn write_file(path: &Path, content: &str, kind: &str, name: &str) -> anyhow::Result<()> {
    if path.exists() {
        anyhow::bail!(
            "{} '{}' already exists at {}",
            kind,
            name,
            path.display()
        );
    }
    fs::write(path, content)?;
    println!(
        "  {} Created {} {}",
        style("✓").green().bold(),
        style(kind).cyan(),
        style(path.display()).dim()
    );
    Ok(())
}
