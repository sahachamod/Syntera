use std::fs;
use std::path::Path;

use console::style;

use super::{ensure_syntara_project, to_pascal_case, to_snake_case, to_table_name};
use crate::templates::{ComponentData, TemplateEngine};
use crate::GenerateComponent;

/// The migration that creates a model's table, named like Laravel's
/// (`create_posts_table`).
fn create_table_migration_name(model: &str) -> String {
    format!("create_{}_table", to_table_name(model))
}

/// Adds `pub mod <module>;` to `dir/mod.rs` when that file exists, so the
/// generated file is compiled with the app. Directories without a `mod.rs`
/// (such as `tests/`) are left alone.
fn register_module(dir: &Path, module: &str) -> anyhow::Result<()> {
    let mod_rs = dir.join("mod.rs");
    if !mod_rs.exists() {
        return Ok(());
    }
    let content = fs::read_to_string(&mod_rs)?;
    let declaration = format!("pub mod {module};");
    if content.lines().any(|l| l.trim() == declaration) {
        return Ok(());
    }
    let mut updated = content.trim_end().to_string();
    if !updated.is_empty() {
        updated.push('\n');
    }
    updated.push_str(&declaration);
    updated.push('\n');
    fs::write(&mod_rs, updated)?;
    println!(
        "  {} Registered {} in {}",
        style("✓").green().bold(),
        style(module).cyan(),
        style(mod_rs.display()).dim()
    );
    Ok(())
}

fn read_toml_value(key: &str) -> String {
    let content = fs::read_to_string("syntara.toml").unwrap_or_default();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(key) {
            if let Some(val) = trimmed.split('=').nth(1) {
                return val.trim().trim_matches('"').to_string();
            }
        }
    }
    String::new()
}

fn read_css_framework() -> String {
    let v = read_toml_value("css_framework");
    if v.is_empty() {
        "none".to_string()
    } else {
        v
    }
}

fn read_db_driver() -> String {
    let v = read_toml_value("driver");
    if v.is_empty() {
        "postgres".to_string()
    } else {
        v
    }
}

/// The project's own package name, read from `Cargo.toml` — integration
/// tests under `tests/` need it to refer back into the crate they're testing
/// (`crate::` there means the test binary itself, not the project).
fn read_crate_name() -> String {
    let content = fs::read_to_string("Cargo.toml").unwrap_or_default();
    let mut in_package = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == "[package]" {
            in_package = true;
            continue;
        }
        if trimmed.starts_with('[') {
            in_package = false;
        }
        if in_package && trimmed.starts_with("name") {
            if let Some(val) = trimmed.split('=').nth(1) {
                // Cargo accepts hyphens in a package name but a `use` path needs
                // the identifier form, where rustc treats them as underscores.
                return val.trim().trim_matches('"').replace('-', "_");
            }
        }
    }
    String::new()
}

pub async fn execute(component: GenerateComponent) -> anyhow::Result<()> {
    ensure_syntara_project()?;
    let engine = TemplateEngine::new()?;

    match component {
        GenerateComponent::Controller { name, api } => {
            generate_file(
                &engine,
                "controller",
                &name,
                "src/app/http/controllers",
                Some(api),
            )?;
        }
        GenerateComponent::Model { name, migration } => {
            generate_file(&engine, "model", &name, "src/app/models", None)?;
            if migration {
                generate_migration(&engine, &create_table_migration_name(&name))?;
            }
        }
        GenerateComponent::Migration { name } => {
            generate_migration(&engine, &name)?;
        }
        GenerateComponent::Middleware { name } => {
            generate_file(
                &engine,
                "middleware",
                &name,
                "src/app/http/middleware",
                None,
            )?;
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
            generate_file(
                &engine,
                "controller",
                &name,
                "src/app/http/controllers",
                Some(false),
            )?;
            generate_file(&engine, "service", &name, "src/app/services", None)?;
            generate_file(&engine, "model", &name, "src/app/models", None)?;
            generate_file(&engine, "dto", &name, "src/app/http/requests", None)?;
            let migration_name = create_table_migration_name(&name);
            generate_migration(&engine, &migration_name)?;
            println!(
                "\n  {} Module {} generated!",
                style("✅").green().bold(),
                style(to_pascal_case(&name)).cyan()
            );
            println!(
                "    - Controller:  src/app/http/controllers/{}.rs",
                to_snake_case(&name)
            );
            println!(
                "    - Service:     src/app/services/{}.rs",
                to_snake_case(&name)
            );
            println!(
                "    - Model:       src/app/models/{}.rs",
                to_snake_case(&name)
            );
            println!(
                "    - Request:     src/app/http/requests/{}.rs",
                to_snake_case(&name)
            );
            println!(
                "    - Migration:   migrations/.._{}.sql",
                to_snake_case(&migration_name)
            );
            println!();
            return Ok(());
        }
        GenerateComponent::Seed { name } => {
            generate_file(&engine, "seed", &name, "src/database/seeders", None)?;
            println!(
                "  Add it to DatabaseSeeder::runner in src/database/seeders/mod.rs: \
                 .add_seeder(Box::new({}::{}Seeder))",
                to_snake_case(&name),
                to_pascal_case(&name)
            );
        }
        GenerateComponent::Factory { name } => {
            generate_file(&engine, "factory", &name, "src/database/factories", None)?;
        }
        GenerateComponent::Test { name } => {
            generate_file(&engine, "test", &name, "tests", None)?;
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
            let data = ComponentData::new(&name)
                .with_event(event)
                .with_crate_name(read_crate_name());
            let content = engine.render("listener", &data)?;
            let dir = Path::new("src/app/listeners");
            fs::create_dir_all(dir)?;
            let module = to_snake_case(&name);
            let file_path = dir.join(format!("{module}.rs"));
            write_file(&file_path, &content, "listener", &name)?;
            register_module(dir, &module)?;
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
        GenerateComponent::Button => generate_ui_component(&engine, "button", "createButton")?,
        GenerateComponent::Input => generate_ui_component(&engine, "input", "createInput")?,
        GenerateComponent::Textarea => {
            generate_ui_component(&engine, "textarea", "createTextarea")?
        }
        GenerateComponent::Select => generate_ui_component(&engine, "select", "createSelect")?,
        GenerateComponent::Checkbox => {
            generate_ui_component(&engine, "checkbox", "createCheckbox")?
        }
        GenerateComponent::Radio => generate_ui_component(&engine, "radio", "createRadioGroup")?,
        GenerateComponent::Switch => generate_ui_component(&engine, "switch", "createSwitch")?,
        GenerateComponent::Slider => generate_ui_component(&engine, "slider", "createSlider")?,
        GenerateComponent::Datepicker => {
            generate_ui_component(&engine, "datepicker", "createDatePicker")?
        }
        GenerateComponent::Timepicker => {
            generate_ui_component(&engine, "timepicker", "createTimePicker")?
        }
        GenerateComponent::Fileupload => {
            generate_ui_component(&engine, "fileupload", "createFileUpload")?
        }
        GenerateComponent::Search => generate_ui_component(&engine, "search", "createSearchInput")?,
        GenerateComponent::Label => generate_ui_component(&engine, "label", "createLabel")?,
        GenerateComponent::Tooltip => generate_ui_component(&engine, "tooltip", "createTooltip")?,
        GenerateComponent::Badge => generate_ui_component(&engine, "badge", "createBadge")?,
        GenerateComponent::Avatar => generate_ui_component(&engine, "avatar", "createAvatar")?,
        GenerateComponent::Spinner => generate_ui_component(&engine, "spinner", "createSpinner")?,
        GenerateComponent::Progress => {
            generate_ui_component(&engine, "progress", "createProgressBar")?
        }
        GenerateComponent::Skeleton => {
            generate_ui_component(&engine, "skeleton", "createSkeleton")?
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
    let mut data = ComponentData::new(name).with_crate_name(read_crate_name());
    if let Some(api_flag) = api {
        data = data.with_api(api_flag);
    }

    let content = engine.render(template, &data)?;
    let dir_path = Path::new(dir);
    fs::create_dir_all(dir_path)?;

    let module = to_snake_case(name);
    let file_path = dir_path.join(format!("{module}.rs"));
    write_file(&file_path, &content, template, name)?;
    register_module(dir_path, &module)
}

fn generate_migration(engine: &TemplateEngine, name: &str) -> anyhow::Result<()> {
    let mut data = ComponentData::new(name);
    data.db_driver = read_db_driver();
    // Migration names conventionally read like "create_posts_table" — pull the
    // subject out so the generated SQL targets "posts", not the literal name
    // (which `ComponentData::new` would otherwise pluralize into "create_posts_tables").
    if let Some(subject) = to_snake_case(name).strip_prefix("create_").and_then(|s| {
        s.strip_suffix("_table")
            .or_else(|| s.strip_suffix("_tables"))
    }) {
        // `to_table_name` pluralizes, but is idempotent on an already-plural
        // subject ("posts" stays "posts"), so this is correct whether the
        // migration name came from a singular resource name ("create_post_table",
        // from `generate resource post`) or a human-written plural one
        // ("create_posts_table") — and it matches what ComponentData::new(name)
        // computed for the model this migration's table belongs to.
        data.table_name = to_table_name(subject);
    }
    let content = engine.render("migration", &data)?;

    let dir = Path::new("migrations");
    fs::create_dir_all(dir)?;

    let filename = format!("{}_{}.sql", data.timestamp, to_snake_case(name));
    let file_path = dir.join(&filename);
    write_file(&file_path, &content, "migration", name)
}

fn generate_resource(engine: &TemplateEngine, name: &str, api: bool) -> anyhow::Result<()> {
    println!(
        "\n  {} Generating resource: {}\n",
        style("⚡").cyan().bold(),
        style(to_pascal_case(name)).green().bold()
    );

    generate_file(
        engine,
        "controller",
        name,
        "src/app/http/controllers",
        Some(api),
    )?;
    generate_file(engine, "model", name, "src/app/models", None)?;
    generate_file(engine, "service", name, "src/app/services", None)?;
    generate_file(engine, "dto", name, "src/app/http/requests", None)?;

    let migration_name = create_table_migration_name(name);
    generate_migration(engine, &migration_name)?;

    generate_file(engine, "test", name, "tests", None)?;

    println!(
        "\n  {} Resource {} generated successfully!\n",
        style("✅").green().bold(),
        style(to_pascal_case(name)).cyan()
    );
    println!("    {}  Files created:", style("📁").cyan());
    println!(
        "    - Controller:  src/app/http/controllers/{}.rs",
        to_snake_case(name)
    );
    println!(
        "    - Model:       src/app/models/{}.rs",
        to_snake_case(name)
    );
    println!(
        "    - Service:     src/app/services/{}.rs",
        to_snake_case(name)
    );
    println!(
        "    - Request:     src/app/http/requests/{}.rs",
        to_snake_case(name)
    );
    println!(
        "    - Migration:   migrations/.._{}.sql",
        to_snake_case(&migration_name)
    );
    println!("    - Test:        tests/{}.rs", to_snake_case(name));
    println!();
    println!("    {}  Next steps:", style("→").cyan());
    let (module, table) = (to_snake_case(name), to_table_name(name));
    println!("    1. Add routes in src/routes/api.rs (served under /api/v1):");
    println!("         use crate::app::http::controllers::{module};");
    println!("         .get(\"/{table}\", {module}::index)");
    println!("         .post(\"/{table}\", {module}::store)");
    println!("         .get(\"/{table}/:id\", {module}::show)");
    println!("         .put(\"/{table}/:id\", {module}::update)");
    println!("         .delete(\"/{table}/:id\", {module}::destroy)");
    println!("    2. Run: syntara db migrate");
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
            write_file(
                &css_path,
                &css_content,
                &format!("{} styles", template),
                name,
            )?;
        }
    }

    println!(
        "\n  {} Frontend component {} generated!",
        style("✅").green().bold(),
        style(to_pascal_case(name)).cyan()
    );
    println!("    CSS framework: {}\n", style(&css).dim());
    println!("    {}  Import in your app:", style("→").cyan());
    println!(
        "    import {{ create{} }} from './components/{}.js';",
        to_pascal_case(name),
        to_snake_case(name)
    );
    println!();

    Ok(())
}

fn generate_ui_component(
    engine: &TemplateEngine,
    component: &str,
    export_fn: &str,
) -> anyhow::Result<()> {
    let css = read_css_framework();
    let data = ComponentData::new(component).with_css(css.clone());

    let js_content = engine.render(&format!("frontend/components/{}.js", component), &data)?;
    let ui_dir = Path::new("frontend/src/components/ui");
    fs::create_dir_all(ui_dir)?;

    let js_path = ui_dir.join(format!("{}.js", component));
    write_file(&js_path, &js_content, component, component)?;

    println!(
        "\n  {} UI component {} generated!",
        style("✅").green().bold(),
        style(component).cyan()
    );
    println!("    CSS framework: {}\n", style(&css).dim());
    println!("    {}  Import:", style("→").cyan());
    println!(
        "    import {{ {} }} from './components/ui/{}.js';",
        export_fn, component
    );
    println!();

    Ok(())
}

fn generate_frontend_page(
    engine: &TemplateEngine,
    template: &str,
    name: &str,
) -> anyhow::Result<()> {
    let css = read_css_framework();
    let db = read_db_driver();
    let data = ComponentData::new(name)
        .with_css(css.clone())
        .with_db(db.clone());

    // ── Frontend page ──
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

    // ── Backend auth (only once, shared by signin+signup) ──
    let auth_ctrl_path = Path::new("src/app/http/controllers/auth_controller.rs");
    if !auth_ctrl_path.exists() {
        // Auth controller
        let ctrl_content = engine.render("frontend/auth_controller.rs", &data)?;
        let ctrl_dir = Path::new("src/app/http/controllers");
        fs::create_dir_all(ctrl_dir)?;
        write_file(auth_ctrl_path, &ctrl_content, "auth controller", "auth")?;

        // Register auth_controller module
        let mod_path = Path::new("src/app/http/controllers/mod.rs");
        if mod_path.exists() {
            let mod_content = fs::read_to_string(mod_path)?;
            if !mod_content.contains("auth_controller") {
                let new_content = format!("pub mod auth_controller;\n{}", mod_content);
                fs::write(mod_path, new_content)?;
                println!(
                    "  {} Registered {} in controllers/mod.rs",
                    style("✓").green().bold(),
                    style("auth_controller").cyan()
                );
            }
        }

        // SQL migration
        let migration_content = engine.render("frontend/create_users_migration.sql", &data)?;
        let mig_dir = Path::new("migrations");
        fs::create_dir_all(mig_dir)?;
        let ts = chrono::Utc::now().format("%Y%m%d%H%M%S").to_string();
        let mig_path = mig_dir.join(format!("{}_create_users_table.sql", ts));
        write_file(
            &mig_path,
            &migration_content,
            "migration",
            "create_users_table",
        )?;

        // Wire auth routes into api.rs
        let api_path = Path::new("src/routes/api.rs");
        if api_path.exists() {
            let api_content = fs::read_to_string(api_path)?;
            if !api_content.contains("auth_controller") {
                let auth_import = "use crate::app::http::controllers::auth_controller;\n";
                let route_lines = "        .post(\"/auth/register\", auth_controller::register)\n        .post(\"/auth/login\", auth_controller::login)\n        .get(\"/auth/me\", auth_controller::me)\n";

                let mut new_api = format!("{}{}", auth_import, api_content);
                if let Some(pos) = new_api.find("    router\n") {
                    let insert_at = pos + "    router\n".len();
                    new_api.insert_str(insert_at, route_lines);
                }

                fs::write(api_path, new_api)?;
                println!(
                    "  {} Wired auth routes in {}",
                    style("✓").green().bold(),
                    style("src/routes/api.rs").cyan()
                );
            }
        }

        // Add auth dependencies to Cargo.toml
        let cargo_path = Path::new("Cargo.toml");
        if cargo_path.exists() {
            let cargo_content = fs::read_to_string(cargo_path)?;
            if !cargo_content.contains("argon2") {
                let db = read_db_driver();
                let db_dep = match db.as_str() {
                    "mysql" | "mariadb" => "\nargon2 = \"0.5\"\nsqlx = { version = \"0.8\", features = [\"runtime-tokio-rustls\", \"mysql\"] }",
                    "sqlite" => "\nargon2 = \"0.5\"\nsqlx = { version = \"0.8\", features = [\"runtime-tokio-rustls\", \"sqlite\"] }",
                    "mongodb" => "\nargon2 = \"0.5\"\nmongodb = \"3\"",
                    "redis" => "\nargon2 = \"0.5\"\nredis = { version = \"0.27\", features = [\"tokio-comp\"] }",
                    "cassandra" => "\nargon2 = \"0.5\"\nscylla = \"0.14\"",
                    "dynamodb" => "\nargon2 = \"0.5\"\naws-sdk-dynamodb = \"1\"\naws-config = \"1\"",
                    "couchdb" => "\nargon2 = \"0.5\"\nreqwest = { version = \"0.12\", features = [\"json\"] }",
                    _ => "\nargon2 = \"0.5\"\nsqlx = { version = \"0.8\", features = [\"runtime-tokio-rustls\", \"postgres\"] }",
                };
                if let Some(pos) = cargo_content.find("\n[profile") {
                    let new_cargo = format!(
                        "{}{}{}",
                        &cargo_content[..pos],
                        db_dep,
                        &cargo_content[pos..]
                    );
                    fs::write(cargo_path, new_cargo)?;
                } else {
                    let new_cargo = format!("{}{}\n", cargo_content.trim_end(), db_dep);
                    fs::write(cargo_path, new_cargo)?;
                }
                println!(
                    "  {} Added auth dependencies to {}",
                    style("✓").green().bold(),
                    style("Cargo.toml").cyan()
                );
            }
        }
    }

    let fn_name = if template == "signin" {
        "renderSignIn"
    } else {
        "renderSignUp"
    };
    println!(
        "\n  {} Auth page {} generated!",
        style("✅").green().bold(),
        style(to_pascal_case(name)).cyan()
    );
    println!("    CSS framework: {}", style(&css).dim());
    println!("    Database:      {}\n", style(&db).dim());
    println!("    {}  Frontend:", style("📁").cyan());
    println!(
        "    import {{ {} }} from './pages/{}.js';",
        fn_name,
        to_snake_case(name)
    );
    println!();
    println!("    {}  Backend API endpoints:", style("🔗").cyan());
    println!("    POST /auth/register   Register a new user");
    println!("    POST /auth/login      Sign in and get JWT token");
    println!("    GET  /auth/me         Get current user (requires Bearer token)");
    println!();
    println!("    {}  Run the migration:", style("→").cyan());
    println!("    syntara db migrate");
    println!();

    Ok(())
}

fn write_file(path: &Path, content: &str, kind: &str, name: &str) -> anyhow::Result<()> {
    if path.exists() {
        anyhow::bail!("{} '{}' already exists at {}", kind, name, path.display());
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
