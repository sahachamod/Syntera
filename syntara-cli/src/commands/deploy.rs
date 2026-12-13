use std::fs;

use console::style;

use super::ensure_syntara_project;
use crate::DeployAction;

pub async fn execute(action: DeployAction) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    match action {
        DeployAction::Docker => docker().await,
        DeployAction::Systemd { name } => systemd(name).await,
        DeployAction::Nginx { domain, ssl } => nginx(&domain, ssl).await,
        DeployAction::Terraform { environment } => terraform(&environment).await,
        DeployAction::Ansible { environment } => ansible(&environment).await,
    }
}

async fn docker() -> anyhow::Result<()> {
    println!(
        "\n  {} Generating Docker deployment files...\n",
        style("*").cyan().bold()
    );

    let project_name = get_project_name()?;

    let dockerfile = format!(
        r#"FROM rust:1.83-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main() {{}}' > src/main.rs && cargo build --release && rm -rf src
COPY . .
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/*
RUN groupadd -r syntara && useradd -r -g syntara syntara
COPY --from=builder /app/target/release/{name} /usr/local/bin/app
COPY --from=builder /app/static /app/static
COPY --from=builder /app/views /app/views
WORKDIR /app
USER syntara
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=3s CMD curl -f http://localhost:3000/health || exit 1
CMD ["app"]
"#,
        name = project_name
    );

    let db_service = get_db_service()?;

    let compose = format!(
        r#"version: '3.8'

services:
  app:
    build: .
    ports:
      - "${{APP_PORT:-3000}}:3000"
    env_file:
      - .env
    depends_on:
{db_depends}
    restart: unless-stopped
    networks:
      - syntara-network

{db_service}
networks:
  syntara-network:
    driver: bridge

volumes:
  db-data:
"#,
        db_depends = if db_service.is_empty() {
            "      []".to_string()
        } else {
            "      db:\n        condition: service_healthy".to_string()
        },
        db_service = db_service,
    );

    fs::write("Dockerfile", dockerfile)?;
    println!("  {} Created Dockerfile", style("✓").green().bold());

    fs::write("docker-compose.yml", compose)?;
    println!("  {} Created docker-compose.yml", style("✓").green().bold());

    fs::write(".dockerignore", "target/\n.git/\n.env\n*.log\n")?;
    println!("  {} Created .dockerignore", style("✓").green().bold());

    println!(
        "\n  {} Run with: docker compose up --build\n",
        style("→").cyan()
    );

    Ok(())
}

async fn systemd(name: Option<String>) -> anyhow::Result<()> {
    let service_name =
        name.unwrap_or_else(|| get_project_name().unwrap_or_else(|_| "syntara-app".into()));

    println!(
        "\n  {} Generating systemd service file...\n",
        style("*").cyan().bold()
    );

    let unit = format!(
        r#"[Unit]
Description={name} - Syntara Framework Application
After=network.target
Wants=network-online.target

[Service]
Type=simple
User=www-data
Group=www-data
WorkingDirectory=/opt/{name}
ExecStart=/opt/{name}/target/release/{name}
Restart=always
RestartSec=5
Environment=APP_ENV=production
EnvironmentFile=/opt/{name}/.env

StandardOutput=journal
StandardError=journal
SyslogIdentifier={name}

NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
ReadWritePaths=/opt/{name}
PrivateTmp=yes

[Install]
WantedBy=multi-user.target
"#,
        name = service_name,
    );

    let filename = format!("{}.service", service_name);
    fs::write(&filename, unit)?;

    println!(
        "  {} Created {}",
        style("✓").green().bold(),
        style(&filename).cyan()
    );
    println!();
    println!("  {} Install with:", style("→").cyan());
    println!("    sudo cp {} /etc/systemd/system/", filename);
    println!("    sudo systemctl daemon-reload");
    println!("    sudo systemctl enable --now {}", service_name);
    println!();

    Ok(())
}

async fn nginx(domain: &str, ssl: bool) -> anyhow::Result<()> {
    println!(
        "\n  {} Generating nginx configuration...\n",
        style("*").cyan().bold()
    );

    let config = if ssl {
        format!(
            r#"server {{
    listen 80;
    server_name {domain};
    return 301 https://$host$request_uri;
}}

server {{
    listen 443 ssl http2;
    server_name {domain};

    ssl_certificate /etc/letsencrypt/live/{domain}/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/{domain}/privkey.pem;
    ssl_protocols TLSv1.3 TLSv1.2;
    ssl_ciphers ECDHE-ECDSA-AES128-GCM-SHA256:ECDHE-RSA-AES128-GCM-SHA256:ECDHE-ECDSA-AES256-GCM-SHA384:ECDHE-RSA-AES256-GCM-SHA384;
    ssl_prefer_server_ciphers on;

    add_header Strict-Transport-Security "max-age=63072000; includeSubDomains; preload" always;
    add_header X-Frame-Options DENY always;
    add_header X-Content-Type-Options nosniff always;
    add_header X-XSS-Protection "1; mode=block" always;
    add_header Referrer-Policy strict-origin-when-cross-origin always;

    location / {{
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_read_timeout 86400;
    }}

    location /static {{
        alias /opt/app/static;
        expires 30d;
        add_header Cache-Control "public, immutable";
    }}
}}
"#,
            domain = domain,
        )
    } else {
        format!(
            r#"server {{
    listen 80;
    server_name {domain};

    location / {{
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }}

    location /static {{
        alias /opt/app/static;
        expires 30d;
    }}
}}
"#,
            domain = domain,
        )
    };

    let filename = format!("nginx-{}.conf", domain);
    fs::write(&filename, config)?;

    println!(
        "  {} Created {}",
        style("✓").green().bold(),
        style(&filename).cyan()
    );
    println!();
    println!("  {} Install with:", style("→").cyan());
    println!(
        "    sudo cp {} /etc/nginx/sites-available/{}",
        filename, domain
    );
    println!(
        "    sudo ln -s /etc/nginx/sites-available/{d} /etc/nginx/sites-enabled/{d}",
        d = domain
    );
    if ssl {
        println!("    sudo certbot --nginx -d {}", domain);
    }
    println!("    sudo nginx -t && sudo systemctl reload nginx");
    println!();

    Ok(())
}

async fn terraform(environment: &str) -> anyhow::Result<()> {
    let tf_dir = std::path::Path::new("infra/terraform");
    if !tf_dir.exists() {
        anyhow::bail!(
            "Terraform directory not found. Create project with Full Stack infrastructure mode."
        );
    }

    println!(
        "\n  {} Deploying with Terraform (env: {})...\n",
        style("*").cyan().bold(),
        style(environment).green()
    );

    let init = std::process::Command::new("terraform")
        .arg("init")
        .current_dir(tf_dir)
        .status()?;
    if !init.success() {
        anyhow::bail!("Terraform init failed");
    }

    let status = std::process::Command::new("terraform")
        .args([
            "apply",
            "-var",
            &format!("environment={}", environment),
            "-auto-approve",
        ])
        .current_dir(tf_dir)
        .status()?;

    if status.success() {
        println!(
            "\n  {} Terraform deployment complete!\n",
            style("✓").green().bold()
        );
    } else {
        anyhow::bail!("Terraform apply failed");
    }

    Ok(())
}

async fn ansible(environment: &str) -> anyhow::Result<()> {
    let ansible_dir = std::path::Path::new("infra/ansible");
    if !ansible_dir.exists() {
        anyhow::bail!(
            "Ansible directory not found. Create project with Full Stack infrastructure mode."
        );
    }

    println!(
        "\n  {} Deploying with Ansible (env: {})...\n",
        style("*").cyan().bold(),
        style(environment).green()
    );

    let status = std::process::Command::new("ansible-playbook")
        .args([
            "-i",
            "inventory/hosts.yml",
            "deploy.yml",
            "-e",
            &format!("app_env={}", environment),
        ])
        .current_dir(ansible_dir)
        .status()?;

    if status.success() {
        println!(
            "\n  {} Ansible deployment complete!\n",
            style("✓").green().bold()
        );
    } else {
        anyhow::bail!("Ansible deployment failed");
    }

    Ok(())
}

fn get_project_name() -> anyhow::Result<String> {
    let cargo = fs::read_to_string("Cargo.toml")?;
    for line in cargo.lines() {
        if let Some(rest) = line.strip_prefix("name") {
            let name = rest.trim().trim_start_matches('=').trim().trim_matches('"');
            return Ok(name.to_string());
        }
    }
    Ok("syntara-app".to_string())
}

fn get_db_service() -> anyhow::Result<String> {
    let env = fs::read_to_string(".env").unwrap_or_default();
    let driver = env
        .lines()
        .find(|l| l.starts_with("DB_DRIVER="))
        .and_then(|l| l.split_once('='))
        .map(|(_, v)| v.trim().to_string())
        .unwrap_or_default();

    let service = match driver.as_str() {
        "postgres" => {
            r#"  db:
    image: postgres:16-alpine
    environment:
      POSTGRES_DB: ${DB_DATABASE:-syntara}
      POSTGRES_USER: ${DB_USERNAME:-syntara}
      POSTGRES_PASSWORD: ${DB_PASSWORD:-secret}
    volumes:
      - db-data:/var/lib/postgresql/data
    ports:
      - "${DB_PORT:-5432}:5432"
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U ${DB_USERNAME:-syntara}"]
      interval: 10s
      timeout: 5s
      retries: 5
    networks:
      - syntara-network
"#
        }
        "mysql" => {
            r#"  db:
    image: mysql:8
    environment:
      MYSQL_DATABASE: ${DB_DATABASE:-syntara}
      MYSQL_USER: ${DB_USERNAME:-syntara}
      MYSQL_PASSWORD: ${DB_PASSWORD:-secret}
      MYSQL_ROOT_PASSWORD: ${DB_PASSWORD:-secret}
    volumes:
      - db-data:/var/lib/mysql
    ports:
      - "${DB_PORT:-3306}:3306"
    healthcheck:
      test: ["CMD", "mysqladmin", "ping", "-h", "localhost"]
      interval: 10s
      timeout: 5s
      retries: 5
    networks:
      - syntara-network
"#
        }
        "mongodb" => {
            r#"  db:
    image: mongo:7
    environment:
      MONGO_INITDB_DATABASE: ${DB_DATABASE:-syntara}
    volumes:
      - db-data:/data/db
    ports:
      - "${DB_PORT:-27017}:27017"
    healthcheck:
      test: echo 'db.runCommand("ping").ok' | mongosh --quiet
      interval: 10s
      timeout: 5s
      retries: 5
    networks:
      - syntara-network
"#
        }
        _ => "",
    };

    Ok(service.to_string())
}
