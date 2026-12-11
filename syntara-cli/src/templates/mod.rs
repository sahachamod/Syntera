use handlebars::{Handlebars, handlebars_helper};
use serde::Serialize;
use std::collections::HashMap;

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
    pub db_type: String,
    pub crypto_mode: String,
    pub app_key: String,
    pub infra_mode: String,
    pub app_port: u16,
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
}

impl ComponentData {
    pub fn new(name: &str) -> Self {
        use super::commands::{to_pascal_case, to_snake_case, to_kebab_case, to_table_name};
        Self {
            name: name.to_string(),
            pascal_name: to_pascal_case(name),
            snake_name: to_snake_case(name),
            kebab_name: to_kebab_case(name),
            table_name: to_table_name(name),
            timestamp: chrono::Utc::now().format("%Y%m%d%H%M%S").to_string(),
            event_name: None,
            api_only: false,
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

        hbs.register_template_string("project/Cargo.toml", include_str!("../../../templates/project/Cargo.toml.hbs"))?;
        hbs.register_template_string("project/syntara.toml", include_str!("../../../templates/project/syntara.toml.hbs"))?;
        hbs.register_template_string("project/.env", include_str!("../../../templates/project/.env.hbs"))?;
        hbs.register_template_string("project/.gitignore", include_str!("../../../templates/project/.gitignore.hbs"))?;
        hbs.register_template_string("project/src/main.rs", include_str!("../../../templates/project/src/main.rs.hbs"))?;
        hbs.register_template_string("project/src/routes/mod.rs", include_str!("../../../templates/project/src/routes/mod.rs.hbs"))?;
        hbs.register_template_string("project/src/controllers/mod.rs", include_str!("../../../templates/project/src/controllers/mod.rs.hbs"))?;
        hbs.register_template_string("project/src/models/mod.rs", include_str!("../../../templates/project/src/models/mod.rs.hbs"))?;
        hbs.register_template_string("project/src/middleware/mod.rs", include_str!("../../../templates/project/src/middleware/mod.rs.hbs"))?;
        hbs.register_template_string("controller", include_str!("../../../templates/controller.rs.hbs"))?;
        hbs.register_template_string("model", include_str!("../../../templates/model.rs.hbs"))?;
        hbs.register_template_string("migration", include_str!("../../../templates/migration.rs.hbs"))?;
        hbs.register_template_string("middleware", include_str!("../../../templates/middleware.rs.hbs"))?;
        hbs.register_template_string("service", include_str!("../../../templates/service.rs.hbs"))?;
        hbs.register_template_string("guard", include_str!("../../../templates/guard.rs.hbs"))?;
        hbs.register_template_string("seed", include_str!("../../../templates/seed.rs.hbs"))?;
        hbs.register_template_string("test", include_str!("../../../templates/test.rs.hbs"))?;
        hbs.register_template_string("dto", include_str!("../../../templates/dto.rs.hbs"))?;
        hbs.register_template_string("validator", include_str!("../../../templates/validator.rs.hbs"))?;
        hbs.register_template_string("event", include_str!("../../../templates/event.rs.hbs"))?;
        hbs.register_template_string("listener", include_str!("../../../templates/listener.rs.hbs"))?;
        hbs.register_template_string("job", include_str!("../../../templates/job.rs.hbs"))?;
        hbs.register_template_string("mail", include_str!("../../../templates/mail.rs.hbs"))?;
        hbs.register_template_string("channel", include_str!("../../../templates/channel.rs.hbs"))?;
        hbs.register_template_string("module", include_str!("../../../templates/module.rs.hbs"))?;
        hbs.register_template_string("docker/Dockerfile", include_str!("../../../templates/docker/Dockerfile.hbs"))?;
        hbs.register_template_string("docker/docker-compose.yml", include_str!("../../../templates/docker/docker-compose.yml.hbs"))?;
        hbs.register_template_string("docker/Dockerfile.dev", include_str!("../../../templates/docker/Dockerfile.dev.hbs"))?;
        hbs.register_template_string("docker/docker-compose.dev.yml", include_str!("../../../templates/docker/docker-compose.dev.yml.hbs"))?;
        hbs.register_template_string("docker/dockerignore", include_str!("../../../templates/docker/dockerignore.hbs"))?;
        hbs.register_template_string("docker/nginx.conf", include_str!("../../../templates/docker/nginx.conf.hbs"))?;
        hbs.register_template_string("docker/Makefile", include_str!("../../../templates/docker/Makefile.hbs"))?;

        hbs.register_template_string("terraform/main.tf", include_str!("../../../templates/terraform/main.tf.hbs"))?;
        hbs.register_template_string("terraform/variables.tf", include_str!("../../../templates/terraform/variables.tf.hbs"))?;
        hbs.register_template_string("terraform/outputs.tf", include_str!("../../../templates/terraform/outputs.tf.hbs"))?;
        hbs.register_template_string("terraform/terraform.tfvars.example", include_str!("../../../templates/terraform/terraform.tfvars.example.hbs"))?;
        hbs.register_template_string("terraform/modules/networking/main.tf", include_str!("../../../templates/terraform/modules/networking/main.tf.hbs"))?;
        hbs.register_template_string("terraform/modules/database/main.tf", include_str!("../../../templates/terraform/modules/database/main.tf.hbs"))?;
        hbs.register_template_string("terraform/modules/app/main.tf", include_str!("../../../templates/terraform/modules/app/main.tf.hbs"))?;

        hbs.register_template_string("ansible/ansible.cfg", include_str!("../../../templates/ansible/ansible.cfg.hbs"))?;
        hbs.register_template_string("ansible/playbook.yml", include_str!("../../../templates/ansible/playbook.yml.hbs"))?;
        hbs.register_template_string("ansible/deploy.yml", include_str!("../../../templates/ansible/deploy.yml.hbs"))?;
        hbs.register_template_string("ansible/inventory/hosts.yml", include_str!("../../../templates/ansible/inventory/hosts.yml.hbs"))?;
        hbs.register_template_string("ansible/group_vars/all.yml", include_str!("../../../templates/ansible/group_vars/all.yml.hbs"))?;
        hbs.register_template_string("ansible/roles/security/tasks/main.yml", include_str!("../../../templates/ansible/roles/security/tasks/main.yml.hbs"))?;
        hbs.register_template_string("ansible/roles/app/tasks/main.yml", include_str!("../../../templates/ansible/roles/app/tasks/main.yml.hbs"))?;
        hbs.register_template_string("ansible/roles/database/tasks/main.yml", include_str!("../../../templates/ansible/roles/database/tasks/main.yml.hbs"))?;
        hbs.register_template_string("ansible/roles/monitoring/tasks/main.yml", include_str!("../../../templates/ansible/roles/monitoring/tasks/main.yml.hbs"))?;

        Ok(Self { hbs })
    }

    pub fn render<T: Serialize>(&self, template: &str, data: &T) -> anyhow::Result<String> {
        Ok(self.hbs.render(template, data)?)
    }

    pub fn render_string<T: Serialize>(&self, template_str: &str, data: &T) -> anyhow::Result<String> {
        Ok(self.hbs.render_template(template_str, data)?)
    }

    pub fn project_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            ("project/Cargo.toml", "Cargo.toml"),
            ("project/syntara.toml", "syntara.toml"),
            ("project/.env", ".env"),
            ("project/.gitignore", ".gitignore"),
            ("project/src/main.rs", "src/main.rs"),
            ("project/src/routes/mod.rs", "src/routes/mod.rs"),
            ("project/src/controllers/mod.rs", "src/controllers/mod.rs"),
            ("project/src/models/mod.rs", "src/models/mod.rs"),
            ("project/src/middleware/mod.rs", "src/middleware/mod.rs"),
        ]
    }

    pub fn docker_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            ("docker/Dockerfile", "docker/Dockerfile"),
            ("docker/Dockerfile.dev", "docker/Dockerfile.dev"),
            ("docker/docker-compose.yml", "docker/docker-compose.yml"),
            ("docker/docker-compose.dev.yml", "docker/docker-compose.dev.yml"),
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
            ("terraform/terraform.tfvars.example", "infra/terraform/terraform.tfvars.example"),
            ("terraform/modules/networking/main.tf", "infra/terraform/modules/networking/main.tf"),
            ("terraform/modules/database/main.tf", "infra/terraform/modules/database/main.tf"),
            ("terraform/modules/app/main.tf", "infra/terraform/modules/app/main.tf"),
        ]
    }

    pub fn ansible_templates() -> Vec<(&'static str, &'static str)> {
        vec![
            ("ansible/ansible.cfg", "infra/ansible/ansible.cfg"),
            ("ansible/playbook.yml", "infra/ansible/playbook.yml"),
            ("ansible/deploy.yml", "infra/ansible/deploy.yml"),
            ("ansible/inventory/hosts.yml", "infra/ansible/inventory/hosts.yml"),
            ("ansible/group_vars/all.yml", "infra/ansible/group_vars/all.yml"),
            ("ansible/roles/security/tasks/main.yml", "infra/ansible/roles/security/tasks/main.yml"),
            ("ansible/roles/app/tasks/main.yml", "infra/ansible/roles/app/tasks/main.yml"),
            ("ansible/roles/database/tasks/main.yml", "infra/ansible/roles/database/tasks/main.yml"),
            ("ansible/roles/monitoring/tasks/main.yml", "infra/ansible/roles/monitoring/tasks/main.yml"),
        ]
    }
}
