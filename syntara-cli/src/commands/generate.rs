use std::fs;
use std::path::Path;

use console::style;

use crate::GenerateComponent;
use crate::templates::{TemplateEngine, ComponentData};
use super::{ensure_syntara_project, to_pascal_case, to_snake_case};

fn read_css_framework() -> String {
    let content = fs::read_to_string("syntara.toml").unwrap_or_default();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("css_framework") {
            if let Some(val) = trimmed.split('=').nth(1) {
                return val.trim().trim_matches('"').to_string();
            }
        }
    }
    "none".to_string()
}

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
        GenerateComponent::Navbar { name } => {
            let n = name.unwrap_or_else(|| "Navbar".into());
            generate_frontend_component(&engine, "navbar", &n, true)?;
        }
        GenerateComponent::Sidebar { name } => {
            let n = name.unwrap_or_else(|| "Sidebar".into());
            generate_frontend_component(&engine, "sidebar", &n, true)?;
        }
        GenerateComponent::Header { name } => {
            let n = name.unwrap_or_else(|| "Header".into());
            generate_frontend_component(&engine, "header", &n, true)?;
        }
        GenerateComponent::Footer { name } => {
            let n = name.unwrap_or_else(|| "Footer".into());
            generate_frontend_component(&engine, "footer", &n, true)?;
        }
        GenerateComponent::Signin { name } => {
            let n = name.unwrap_or_else(|| "SignIn".into());
            generate_frontend_page(&engine, "signin", &n)?;
        }
        GenerateComponent::Signup { name } => {
            let n = name.unwrap_or_else(|| "SignUp".into());
            generate_frontend_page(&engine, "signup", &n)?;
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

fn generate_frontend_component(
    engine: &TemplateEngine,
    template: &str,
    name: &str,
    has_css: bool,
) -> anyhow::Result<()> {
    let css = read_css_framework();
    let data = ComponentData::new(name).with_css(css.clone());

    let js_content = engine.render(&format!("frontend/{}.js", template), &data)?;
    let comp_dir = Path::new("frontend/src/components");
    fs::create_dir_all(comp_dir)?;

    let js_path = comp_dir.join(format!("{}.js", to_snake_case(name)));
    write_file(&js_path, &js_content, template, name)?;

    if has_css {
        let css_template = if template == "signin" || template == "signup" {
            "frontend/auth.css".to_string()
        } else {
            format!("frontend/{}.css", template)
        };
        let css_content = engine.render(&css_template, &data)?;
        let trimmed = css_content.trim();
        if !trimmed.is_empty() {
            let css_dir = Path::new("frontend/src/assets/css/components");
            fs::create_dir_all(css_dir)?;
            let css_path = css_dir.join(format!("{}.css", to_snake_case(name)));
            write_file(&css_path, &css_content, &format!("{} styles", template), name)?;
        }
    }

    println!(
        "\n  {} Frontend component {} generated!",
        style("✅").green().bold(),
        style(to_pascal_case(name)).cyan()
    );
    println!("    CSS framework: {}\n", style(&css).dim());
    println!("    {}  Import in your app:", style("→").cyan());
    println!("    import {{ create{} }} from './components/{}.js';", to_pascal_case(name), to_snake_case(name));
    println!();

    Ok(())
}

fn generate_frontend_page(
    engine: &TemplateEngine,
    template: &str,
    name: &str,
) -> anyhow::Result<()> {
    let css = read_css_framework();
    let data = ComponentData::new(name).with_css(css.clone());

    let js_content = engine.render(&format!("frontend/{}.js", template), &data)?;
    let page_dir = Path::new("frontend/src/pages");
    fs::create_dir_all(page_dir)?;

    let js_path = page_dir.join(format!("{}.js", to_snake_case(name)));
    write_file(&js_path, &js_content, template, name)?;

    let css_content = engine.render("frontend/auth.css", &data)?;
    let trimmed = css_content.trim();
    if !trimmed.is_empty() {
        let css_dir = Path::new("frontend/src/assets/css/pages");
        fs::create_dir_all(css_dir)?;
        let css_path = css_dir.join("auth.css");
        if !css_path.exists() {
            write_file(&css_path, &css_content, "auth styles", name)?;
        }
    }

    let fn_name = if template == "signin" { "renderSignIn" } else { "renderSignUp" };
    println!(
        "\n  {} Frontend page {} generated!",
        style("✅").green().bold(),
        style(to_pascal_case(name)).cyan()
    );
    println!("    CSS framework: {}\n", style(&css).dim());
    println!("    {}  Import in your router:", style("→").cyan());
    println!("    import {{ {} }} from './pages/{}.js';", fn_name, to_snake_case(name));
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
