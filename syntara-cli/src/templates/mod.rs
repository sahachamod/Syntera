use handlebars::{handlebars_helper, Handlebars};
use serde::Serialize;

handlebars_helper!(pascal_helper: |s: String| {
    super::commands::to_pascal_case(&s)
});

handlebars_helper!(snake_helper: |s: String| {
    super::commands::to_snake_case(&s)
});

handlebars_helper!(kebab_helper: |s: String| {
    super::commands::to_kebab_case(&s)
});

handlebars_helper!(plural_helper: |s: String| {
    super::commands::to_plural(&s)
});

handlebars_helper!(table_name_helper: |s: String| {
    super::commands::to_table_name(&s)
});

handlebars_helper!(eq_helper: |a: String, b: String| {
    a == b
});

pub struct TemplateEngine<'a> {
    hbs: Handlebars<'a>,
}

#[derive(Serialize)]
pub struct ProjectData {
    pub project_name: String,
    pub crate_name: String,
    // Database
    pub db_type: String,
    pub db_driver: String,
    pub db_port: u16,
    pub db_conn_string: String,
    // Cryptography
    pub crypto_mode: String,
    pub crypto_kem: String,
    pub crypto_sign: String,
    pub crypto_cipher: String,
    // App & Security
    pub app_key: String,
    pub app_port: u16,
    pub jwt_secret: String,
    pub session_secret: String,
    pub csrf_secret: String,
    // Infrastructure
    pub infra_mode: String,
    pub has_docker: bool,
    pub has_terraform: bool,
    pub has_ansible: bool,
    pub has_k8s: bool,
    // CSS / UI Framework
    pub css_framework: String,
    pub css_npm_deps: String,
    pub css_npm_dev_deps: String,
}

#[derive(Serialize)]
pub struct ComponentData {
    pub name: String,
    #[serde(rename = "PascalName")]
    pub pascal_name: String,
    pub snake_name: String,
    pub kebab_name: String,
    pub table_name: String,
    pub timestamp: String,
    pub event_name: Option<String>,
    pub api_only: bool,
    pub css_framework: String,
    pub db_driver: String,
    /// The project's library crate name (for `tests/` files that import it).
    pub crate_name: String,
}

impl ComponentData {
    pub fn new(name: &str) -> Self {
        use super::commands::{to_kebab_case, to_pascal_case, to_snake_case, to_table_name};
        Self {
            name: name.to_string(),
            pascal_name: to_pascal_case(name),
            snake_name: to_snake_case(name),
            kebab_name: to_kebab_case(name),
            table_name: to_table_name(name),
            timestamp: chrono::Utc::now().format("%Y%m%d%H%M%S").to_string(),
            event_name: None,
            api_only: false,
            css_framework: String::new(),
            db_driver: String::new(),
            crate_name: String::new(),
        }
    }

    pub fn with_event(mut self, event: Option<String>) -> Self {
        self.event_name = event;
        self
    }

    pub fn with_api(mut self, api: bool) -> Self {
        self.api_only = api;
        self
    }

    pub fn with_css(mut self, css: String) -> Self {
        self.css_framework = css;
        self
    }

    pub fn with_db(mut self, db: String) -> Self {
        self.db_driver = db;
        self
    }

    pub fn with_crate_name(mut self, crate_name: String) -> Self {
        self.crate_name = crate_name;
        self
    }
}

impl<'a> TemplateEngine<'a> {
    pub fn new() -> anyhow::Result<Self> {
        let mut hbs = Handlebars::new();
        hbs.set_strict_mode(false);

        hbs.register_helper("pascal", Box::new(pascal_helper));
        hbs.register_helper("snake", Box::new(snake_helper));
        hbs.register_helper("kebab", Box::new(kebab_helper));
        hbs.register_helper("plural", Box::new(plural_helper));
        hbs.register_helper("table_name", Box::new(table_name_helper));
        hbs.register_helper("eq", Box::new(eq_helper));

        // ── Core project files ──
        hbs.register_template_string(
            "project/Cargo.toml",
            include_str!("../../../templates/project/Cargo.toml.hbs"),
        )?;
        hbs.register_template_string(
            "project/syntara.toml",
            include_str!("../../../templates/project/syntara.toml.hbs"),
        )?;
        hbs.register_template_string(
            "project/.env",
            include_str!("../../../templates/project/.env.hbs"),
        )?;
        hbs.register_template_string(
            "project/.gitignore",
            include_str!("../../../templates/project/.gitignore.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/main.rs",
            include_str!("../../../templates/project/src/main.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/lib.rs",
            include_str!("../../../templates/project/src/lib.rs.hbs"),
        )?;

        // ── Bootstrap ──
        hbs.register_template_string(
            "project/src/bootstrap/mod.rs",
            include_str!("../../../templates/project/src/bootstrap/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/bootstrap/app.rs",
            include_str!("../../../templates/project/src/bootstrap/app.rs.hbs"),
        )?;

        // ── App structure (Laravel's app/) ──
        hbs.register_template_string(
            "project/src/app/mod.rs",
            include_str!("../../../templates/project/src/app/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/http/mod.rs",
            include_str!("../../../templates/project/src/app/http/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/http/controllers/mod.rs",
            include_str!("../../../templates/project/src/app/http/controllers/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/http/controllers/home_controller.rs",
            include_str!(
                "../../../templates/project/src/app/http/controllers/home_controller.rs.hbs"
            ),
        )?;
        hbs.register_template_string(
            "project/src/app/http/controllers/health_controller.rs",
            include_str!(
                "../../../templates/project/src/app/http/controllers/health_controller.rs.hbs"
            ),
        )?;
        hbs.register_template_string(
            "project/src/app/http/middleware/mod.rs",
            include_str!("../../../templates/project/src/app/http/middleware/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/http/middleware/authenticate.rs",
            include_str!("../../../templates/project/src/app/http/middleware/authenticate.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/http/middleware/session.rs",
            include_str!("../../../templates/project/src/app/http/middleware/session.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/http/middleware/csrf.rs",
            include_str!("../../../templates/project/src/app/http/middleware/csrf.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/http/middleware/cors_config.rs",
            include_str!("../../../templates/project/src/app/http/middleware/cors_config.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/http/requests/mod.rs",
            include_str!("../../../templates/project/src/app/http/requests/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/models/mod.rs",
            include_str!("../../../templates/project/src/app/models/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/models/user.rs",
            include_str!("../../../templates/project/src/app/models/user.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/services/mod.rs",
            include_str!("../../../templates/project/src/app/services/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/events/mod.rs",
            include_str!("../../../templates/project/src/app/events/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/listeners/mod.rs",
            include_str!("../../../templates/project/src/app/listeners/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/jobs/mod.rs",
            include_str!("../../../templates/project/src/app/jobs/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/mail/mod.rs",
            include_str!("../../../templates/project/src/app/mail/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/guards/mod.rs",
            include_str!("../../../templates/project/src/app/guards/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/policies/mod.rs",
            include_str!("../../../templates/project/src/app/policies/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/providers/mod.rs",
            include_str!("../../../templates/project/src/app/providers/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/app/providers/app_service_provider.rs",
            include_str!(
                "../../../templates/project/src/app/providers/app_service_provider.rs.hbs"
            ),
        )?;

        // ── Config ──
        hbs.register_template_string(
            "project/src/config/mod.rs",
            include_str!("../../../templates/project/src/config/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/config/app.rs",
            include_str!("../../../templates/project/src/config/app.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/config/database.rs",
            include_str!("../../../templates/project/src/config/database.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/config/auth.rs",
            include_str!("../../../templates/project/src/config/auth.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/config/crypto.rs",
            include_str!("../../../templates/project/src/config/crypto.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/config/mail.rs",
            include_str!("../../../templates/project/src/config/mail.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/config/cors.rs",
            include_str!("../../../templates/project/src/config/cors.rs.hbs"),
        )?;

        // ── Routes ──
        hbs.register_template_string(
            "project/src/routes/mod.rs",
            include_str!("../../../templates/project/src/routes/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/routes/web.rs",
            include_str!("../../../templates/project/src/routes/web.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/routes/api.rs",
            include_str!("../../../templates/project/src/routes/api.rs.hbs"),
        )?;

        // ── Database ──
        hbs.register_template_string(
            "project/src/database/mod.rs",
            include_str!("../../../templates/project/src/database/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/database/seeders/mod.rs",
            include_str!("../../../templates/project/src/database/seeders/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/src/database/factories/mod.rs",
            include_str!("../../../templates/project/src/database/factories/mod.rs.hbs"),
        )?;

        // ── Resources ──
        hbs.register_template_string(
            "project/resources/views/welcome.html",
            include_str!("../../../templates/project/resources/views/welcome.html.hbs"),
        )?;
        hbs.register_template_string(
            "project/resources/css/app.css",
            include_str!("../../../templates/project/resources/css/app.css.hbs"),
        )?;
        hbs.register_template_string(
            "project/resources/js/app.js",
            include_str!("../../../templates/project/resources/js/app.js.hbs"),
        )?;
        hbs.register_template_string(
            "project/resources/lang/en.json",
            include_str!("../../../templates/project/resources/lang/en.json.hbs"),
        )?;

        // ── Public ──
        hbs.register_template_string(
            "project/public/index.html",
            include_str!("../../../templates/project/public/index.html.hbs"),
        )?;

        // ── Tests ──
        hbs.register_template_string(
            "project/tests/unit/mod.rs",
            include_str!("../../../templates/project/tests/unit/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/tests/integration/mod.rs",
            include_str!("../../../templates/project/tests/integration/mod.rs.hbs"),
        )?;
        hbs.register_template_string(
            "project/tests/e2e/mod.rs",
            include_str!("../../../templates/project/tests/e2e/mod.rs.hbs"),
        )?;

        // ── Frontend SPA ──
        hbs.register_template_string(
            "project/frontend/package.json",
            include_str!("../../../templates/project/frontend/package.json.hbs"),
        )?;
        hbs.register_template_string(
            "project/frontend/vite.config.js",
            include_str!("../../../templates/project/frontend/vite.config.js.hbs"),
        )?;
        hbs.register_template_string(
            "project/frontend/index.html",
            include_str!("../../../templates/project/frontend/index.html.hbs"),
        )?;
        hbs.register_template_string(
            "project/frontend/src/main.js",
            include_str!("../../../templates/project/frontend/src/main.js.hbs"),
        )?;
        hbs.register_template_string(
            "project/frontend/src/app.js",
            include_str!("../../../templates/project/frontend/src/app.js.hbs"),
        )?;
        hbs.register_template_string(
            "project/frontend/src/router.js",
            include_str!("../../../templates/project/frontend/src/router.js.hbs"),
        )?;
        hbs.register_template_string(
            "project/frontend/src/utils/api.js",
            include_str!("../../../templates/project/frontend/src/utils/api.js.hbs"),
        )?;
        hbs.register_template_string(
            "project/frontend/src/assets/css/app.css",
            include_str!("../../../templates/project/frontend/src/assets/css/app.css.hbs"),
        )?;

        // ── Component generation templates ──
        hbs.register_template_string(
            "controller",
            include_str!("../../../templates/controller.rs.hbs"),
        )?;
        hbs.register_template_string("model", include_str!("../../../templates/model.rs.hbs"))?;
        hbs.register_template_string(
            "migration",
            include_str!("../../../templates/migration.sql.hbs"),
        )?;
        hbs.register_template_string(
            "middleware",
            include_str!("../../../templates/middleware.rs.hbs"),
        )?;
        hbs.register_template_string("service", include_str!("../../../templates/service.rs.hbs"))?;
        hbs.register_template_string("guard", include_str!("../../../templates/guard.rs.hbs"))?;
        hbs.register_template_string("seed", include_str!("../../../templates/seed.rs.hbs"))?;
        hbs.register_template_string("factory", include_str!("../../../templates/factory.rs.hbs"))?;
        hbs.register_template_string("test", include_str!("../../../templates/test.rs.hbs"))?;
        hbs.register_template_string("dto", include_str!("../../../templates/dto.rs.hbs"))?;
        hbs.register_template_string(
            "validator",
            include_str!("../../../templates/validator.rs.hbs"),
        )?;
        hbs.register_template_string("event", include_str!("../../../templates/event.rs.hbs"))?;
        hbs.register_template_string(
            "listener",
            include_str!("../../../templates/listener.rs.hbs"),
        )?;
        hbs.register_template_string("job", include_str!("../../../templates/job.rs.hbs"))?;
        hbs.register_template_string("mail", include_str!("../../../templates/mail.rs.hbs"))?;
        hbs.register_template_string("channel", include_str!("../../../templates/channel.rs.hbs"))?;
        hbs.register_template_string("module", include_str!("../../../templates/module.rs.hbs"))?;

        // ── Frontend component generation templates ──
        hbs.register_template_string(
            "frontend/navbar.js",
            include_str!("../../../templates/frontend/navbar.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/navbar.css",
            include_str!("../../../templates/frontend/navbar.css.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/sidebar.js",
            include_str!("../../../templates/frontend/sidebar.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/sidebar.css",
            include_str!("../../../templates/frontend/sidebar.css.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/header.js",
            include_str!("../../../templates/frontend/header.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/header.css",
            include_str!("../../../templates/frontend/header.css.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/footer.js",
            include_str!("../../../templates/frontend/footer.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/footer.css",
            include_str!("../../../templates/frontend/footer.css.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/signin.js",
            include_str!("../../../templates/frontend/signin.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/signup.js",
            include_str!("../../../templates/frontend/signup.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/auth.css",
            include_str!("../../../templates/frontend/auth.css.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/auth_controller.rs",
            include_str!("../../../templates/frontend/auth_controller.rs.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/create_users_migration.sql",
            include_str!("../../../templates/frontend/create_users_migration.sql.hbs"),
        )?;

        // ── UI component generation templates ──
        hbs.register_template_string(
            "frontend/components/button.js",
            include_str!("../../../templates/frontend/components/button.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/input.js",
            include_str!("../../../templates/frontend/components/input.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/textarea.js",
            include_str!("../../../templates/frontend/components/textarea.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/select.js",
            include_str!("../../../templates/frontend/components/select.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/checkbox.js",
            include_str!("../../../templates/frontend/components/checkbox.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/radio.js",
            include_str!("../../../templates/frontend/components/radio.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/switch.js",
            include_str!("../../../templates/frontend/components/switch.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/slider.js",
            include_str!("../../../templates/frontend/components/slider.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/datepicker.js",
            include_str!("../../../templates/frontend/components/datepicker.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/timepicker.js",
            include_str!("../../../templates/frontend/components/timepicker.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/fileupload.js",
            include_str!("../../../templates/frontend/components/fileupload.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/search.js",
            include_str!("../../../templates/frontend/components/search.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/label.js",
            include_str!("../../../templates/frontend/components/label.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/tooltip.js",
            include_str!("../../../templates/frontend/components/tooltip.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/badge.js",
            include_str!("../../../templates/frontend/components/badge.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/avatar.js",
            include_str!("../../../templates/frontend/components/avatar.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/spinner.js",
            include_str!("../../../templates/frontend/components/spinner.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/progress.js",
            include_str!("../../../templates/frontend/components/progress.js.hbs"),
        )?;
        hbs.register_template_string(
            "frontend/components/skeleton.js",
            include_str!("../../../templates/frontend/components/skeleton.js.hbs"),
        )?;

        // ── Infrastructure templates ──
        hbs.register_template_string(
            "docker/Dockerfile",
            include_str!("../../../templates/docker/Dockerfile.hbs"),
        )?;
        hbs.register_template_string(
            "docker/docker-compose.yml",
            include_str!("../../../templates/docker/docker-compose.yml.hbs"),
        )?;
        hbs.register_template_string(
            "docker/Dockerfile.dev",
            include_str!("../../../templates/docker/Dockerfile.dev.hbs"),
        )?;
        hbs.register_template_string(
            "docker/docker-compose.dev.yml",
            include_str!("../../../templates/docker/docker-compose.dev.yml.hbs"),
        )?;
        hbs.register_template_string(
            "docker/dockerignore",
            include_str!("../../../templates/docker/dockerignore.hbs"),
        )?;
        hbs.register_template_string(
            "docker/nginx.conf",
            include_str!("../../../templates/docker/nginx.conf.hbs"),
        )?;
        hbs.register_template_string(
            "docker/Makefile",
            include_str!("../../../templates/docker/Makefile.hbs"),
        )?;

        hbs.register_template_string(
            "terraform/main.tf",
            include_str!("../../../templates/terraform/main.tf.hbs"),
        )?;
        hbs.register_template_string(
            "terraform/variables.tf",
            include_str!("../../../templates/terraform/variables.tf.hbs"),
        )?;
        hbs.register_template_string(
            "terraform/outputs.tf",
            include_str!("../../../templates/terraform/outputs.tf.hbs"),
        )?;
        hbs.register_template_string(
            "terraform/terraform.tfvars.example",
            include_str!("../../../templates/terraform/terraform.tfvars.example.hbs"),
        )?;
        hbs.register_template_string(
            "terraform/modules/networking/main.tf",
            include_str!("../../../templates/terraform/modules/networking/main.tf.hbs"),
        )?;
        hbs.register_template_string(
            "terraform/modules/database/main.tf",
            include_str!("../../../templates/terraform/modules/database/main.tf.hbs"),
        )?;
        hbs.register_template_string(
            "terraform/modules/app/main.tf",
            include_str!("../../../templates/terraform/modules/app/main.tf.hbs"),
        )?;

        hbs.register_template_string(
            "ansible/ansible.cfg",
            include_str!("../../../templates/ansible/ansible.cfg.hbs"),
        )?;
        hbs.register_template_string(
            "ansible/playbook.yml",
            include_str!("../../../templates/ansible/playbook.yml.hbs"),
        )?;
        hbs.register_template_string(
            "ansible/deploy.yml",
            include_str!("../../../templates/ansible/deploy.yml.hbs"),
        )?;
        hbs.register_template_string(
            "ansible/inventory/hosts.yml",
            include_str!("../../../templates/ansible/inventory/hosts.yml.hbs"),
        )?;
        hbs.register_template_string(
            "ansible/group_vars/all.yml",
            include_str!("../../../templates/ansible/group_vars/all.yml.hbs"),
        )?;
        hbs.register_template_string(
            "ansible/roles/security/tasks/main.yml",
            include_str!("../../../templates/ansible/roles/security/tasks/main.yml.hbs"),
        )?;
        hbs.register_template_string(
            "ansible/roles/app/tasks/main.yml",
            include_str!("../../../templates/ansible/roles/app/tasks/main.yml.hbs"),
        )?;
        hbs.register_template_string(
            "ansible/roles/database/tasks/main.yml",
            include_str!("../../../templates/ansible/roles/database/tasks/main.yml.hbs"),
        )?;
        hbs.register_template_string(
            "ansible/roles/monitoring/tasks/main.yml",
            include_str!("../../../templates/ansible/roles/monitoring/tasks/main.yml.hbs"),
        )?;

        Ok(Self { hbs })
    }

    pub fn render<T: Serialize>(&self, template: &str, data: &T) -> anyhow::Result<String> {
        Ok(self.hbs.render(template, data)?)
    }

    // Core project files (Cargo.toml, .env, main.rs, lib.rs, .gitignore, syntara.toml)
    pub fn project_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            ("project/Cargo.toml", "Cargo.toml"),
            ("project/syntara.toml", "syntara.toml"),
            ("project/.env", ".env"),
            ("project/.gitignore", ".gitignore"),
            ("project/src/main.rs", "src/main.rs"),
            ("project/src/lib.rs", "src/lib.rs"),
        ]
    }

    // Backend app structure (Laravel's app/, config/, routes/, bootstrap/)
    pub fn backend_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            // Bootstrap
            ("project/src/bootstrap/mod.rs", "src/bootstrap/mod.rs"),
            ("project/src/bootstrap/app.rs", "src/bootstrap/app.rs"),
            // App
            ("project/src/app/mod.rs", "src/app/mod.rs"),
            ("project/src/app/http/mod.rs", "src/app/http/mod.rs"),
            (
                "project/src/app/http/controllers/mod.rs",
                "src/app/http/controllers/mod.rs",
            ),
            (
                "project/src/app/http/controllers/home_controller.rs",
                "src/app/http/controllers/home_controller.rs",
            ),
            (
                "project/src/app/http/controllers/health_controller.rs",
                "src/app/http/controllers/health_controller.rs",
            ),
            (
                "project/src/app/http/middleware/mod.rs",
                "src/app/http/middleware/mod.rs",
            ),
            (
                "project/src/app/http/middleware/authenticate.rs",
                "src/app/http/middleware/authenticate.rs",
            ),
            (
                "project/src/app/http/middleware/session.rs",
                "src/app/http/middleware/session.rs",
            ),
            (
                "project/src/app/http/middleware/csrf.rs",
                "src/app/http/middleware/csrf.rs",
            ),
            (
                "project/src/app/http/middleware/cors_config.rs",
                "src/app/http/middleware/cors_config.rs",
            ),
            (
                "project/src/app/http/requests/mod.rs",
                "src/app/http/requests/mod.rs",
            ),
            ("project/src/app/models/mod.rs", "src/app/models/mod.rs"),
            ("project/src/app/models/user.rs", "src/app/models/user.rs"),
            ("project/src/app/services/mod.rs", "src/app/services/mod.rs"),
            ("project/src/app/events/mod.rs", "src/app/events/mod.rs"),
            (
                "project/src/app/listeners/mod.rs",
                "src/app/listeners/mod.rs",
            ),
            ("project/src/app/jobs/mod.rs", "src/app/jobs/mod.rs"),
            ("project/src/app/mail/mod.rs", "src/app/mail/mod.rs"),
            ("project/src/app/guards/mod.rs", "src/app/guards/mod.rs"),
            ("project/src/app/policies/mod.rs", "src/app/policies/mod.rs"),
            (
                "project/src/app/providers/mod.rs",
                "src/app/providers/mod.rs",
            ),
            (
                "project/src/app/providers/app_service_provider.rs",
                "src/app/providers/app_service_provider.rs",
            ),
            // Config
            ("project/src/config/mod.rs", "src/config/mod.rs"),
            ("project/src/config/app.rs", "src/config/app.rs"),
            ("project/src/config/database.rs", "src/config/database.rs"),
            ("project/src/config/auth.rs", "src/config/auth.rs"),
            ("project/src/config/crypto.rs", "src/config/crypto.rs"),
            ("project/src/config/mail.rs", "src/config/mail.rs"),
            ("project/src/config/cors.rs", "src/config/cors.rs"),
            // Routes
            ("project/src/routes/mod.rs", "src/routes/mod.rs"),
            ("project/src/routes/web.rs", "src/routes/web.rs"),
            ("project/src/routes/api.rs", "src/routes/api.rs"),
            // Database
            ("project/src/database/mod.rs", "src/database/mod.rs"),
            (
                "project/src/database/seeders/mod.rs",
                "src/database/seeders/mod.rs",
            ),
            (
                "project/src/database/factories/mod.rs",
                "src/database/factories/mod.rs",
            ),
        ]
    }

    // Frontend SPA templates
    pub fn frontend_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            ("project/frontend/package.json", "frontend/package.json"),
            ("project/frontend/vite.config.js", "frontend/vite.config.js"),
            ("project/frontend/index.html", "frontend/index.html"),
            ("project/frontend/src/main.js", "frontend/src/main.js"),
            ("project/frontend/src/app.js", "frontend/src/app.js"),
            ("project/frontend/src/router.js", "frontend/src/router.js"),
            (
                "project/frontend/src/utils/api.js",
                "frontend/src/utils/api.js",
            ),
            (
                "project/frontend/src/assets/css/app.css",
                "frontend/src/assets/css/app.css",
            ),
        ]
    }

    // Resources, public, tests
    pub fn resource_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            (
                "project/resources/views/welcome.html",
                "resources/views/welcome.html",
            ),
            ("project/resources/css/app.css", "resources/css/app.css"),
            ("project/resources/js/app.js", "resources/js/app.js"),
            ("project/resources/lang/en.json", "resources/lang/en.json"),
            ("project/public/index.html", "public/index.html"),
            ("project/tests/unit/mod.rs", "tests/unit/mod.rs"),
            (
                "project/tests/integration/mod.rs",
                "tests/integration/mod.rs",
            ),
            ("project/tests/e2e/mod.rs", "tests/e2e/mod.rs"),
        ]
    }

    pub fn docker_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            ("docker/Dockerfile", "docker/Dockerfile"),
            ("docker/Dockerfile.dev", "docker/Dockerfile.dev"),
            ("docker/docker-compose.yml", "docker/docker-compose.yml"),
            (
                "docker/docker-compose.dev.yml",
                "docker/docker-compose.dev.yml",
            ),
            ("docker/dockerignore", ".dockerignore"),
            ("docker/nginx.conf", "docker/nginx.conf"),
            ("docker/Makefile", "Makefile"),
        ]
    }

    pub fn terraform_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            ("terraform/main.tf", "infra/terraform/main.tf"),
            ("terraform/variables.tf", "infra/terraform/variables.tf"),
            ("terraform/outputs.tf", "infra/terraform/outputs.tf"),
            (
                "terraform/terraform.tfvars.example",
                "infra/terraform/terraform.tfvars.example",
            ),
            (
                "terraform/modules/networking/main.tf",
                "infra/terraform/modules/networking/main.tf",
            ),
            (
                "terraform/modules/database/main.tf",
                "infra/terraform/modules/database/main.tf",
            ),
            (
                "terraform/modules/app/main.tf",
                "infra/terraform/modules/app/main.tf",
            ),
        ]
    }

    pub fn ansible_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            ("ansible/ansible.cfg", "infra/ansible/ansible.cfg"),
            ("ansible/playbook.yml", "infra/ansible/playbook.yml"),
            ("ansible/deploy.yml", "infra/ansible/deploy.yml"),
            (
                "ansible/inventory/hosts.yml",
                "infra/ansible/inventory/hosts.yml",
            ),
            (
                "ansible/group_vars/all.yml",
                "infra/ansible/group_vars/all.yml",
            ),
            (
                "ansible/roles/security/tasks/main.yml",
                "infra/ansible/roles/security/tasks/main.yml",
            ),
            (
                "ansible/roles/app/tasks/main.yml",
                "infra/ansible/roles/app/tasks/main.yml",
            ),
            (
                "ansible/roles/database/tasks/main.yml",
                "infra/ansible/roles/database/tasks/main.yml",
            ),
            (
                "ansible/roles/monitoring/tasks/main.yml",
                "infra/ansible/roles/monitoring/tasks/main.yml",
            ),
        ]
    }
}
