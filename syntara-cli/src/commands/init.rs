use std::fs;
use std::path::Path;

use console::style;
use rand::Rng;

use super::new;

fn generate_hex_key(bytes: usize) -> String {
    let mut rng = rand::thread_rng();
    (0..bytes)
        .map(|_| format!("{:02x}", rng.gen::<u8>()))
        .collect()
}

pub async fn execute(defaults: bool) -> anyhow::Result<()> {
    if Path::new("syntara.toml").exists() {
        anyhow::bail!("syntara.toml already exists. This is already a Syntara project.");
    }

    println!(
        "\n  {} Initializing Syntara in existing project...\n",
        style("*").cyan().bold()
    );

    let (
        db_type,
        db_driver,
        db_port,
        db_conn_string,
        crypto_mode,
        crypto_kem,
        crypto_sign,
        crypto_cipher,
        css_framework,
    ) = if defaults {
        (
            "postgres".into(),
            "postgres".into(),
            5432u16,
            "postgres://{user}:{pass}@{host}:{port}/{db}".into(),
            "pqc-mlkem1024-mldsa87".into(),
            "ml-kem-1024".into(),
            "ml-dsa-87".into(),
            "aes-256-gcm".into(),
            "tailwind".into(),
        )
    } else {
        let (db_type, db_driver, db_port, db_conn_string) = new::select_database()?;
        let (crypto_mode, crypto_kem, crypto_sign, crypto_cipher) = new::select_crypto()?;
        let (css_framework, _css_npm_deps, _css_npm_dev_deps) = new::select_css()?;
        (
            db_type,
            db_driver,
            db_port,
            db_conn_string,
            crypto_mode,
            crypto_kem,
            crypto_sign,
            crypto_cipher,
            css_framework,
        )
    };

    // Generate security keys
    let app_key = format!("syntara_{}", generate_hex_key(32));
    let jwt_secret = generate_hex_key(64);
    let session_secret = generate_hex_key(48);
    let csrf_secret = generate_hex_key(32);

    // Create directory structure
    let dirs = [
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
        "src/config",
        "src/routes",
        "src/bootstrap",
        "database/migrations",
        "src/database/seeders",
        "src/database/factories",
        "resources/views",
        "resources/css",
        "resources/js",
        "public/css",
        "public/js",
        "public/images",
        "storage/app/uploads",
        "storage/logs",
        "storage/cache",
        "tests/unit",
        "tests/integration",
        "frontend/src/components/ui",
        "frontend/src/pages",
        "frontend/src/layouts",
        "frontend/src/assets/css",
        "frontend/public",
    ];

    for dir in &dirs {
        fs::create_dir_all(dir)?;
    }

    // Write syntara.toml with full configuration
    let syntara_toml = format!(
        r#"[app]
name = "syntara-app"
version = "0.1.0"
port = 3000

[database]
driver = "{db_driver}"
type = "{db_type}"
host = "127.0.0.1"
port = {db_port}
name = "syntara_db"
connection_string = "{db_conn_string}"

[crypto]
mode = "{crypto_mode}"
kem = "{crypto_kem}"
sign = "{crypto_sign}"
cipher = "{crypto_cipher}"
password_hasher = "argon2"

[frontend]
css_framework = "{css_framework}"

[security]
cors_origin = "*"
rate_limit_window = 60
rate_limit_max = 100
"#,
        db_driver = db_driver,
        db_type = db_type,
        db_port = db_port,
        db_conn_string = db_conn_string,
        crypto_mode = crypto_mode,
        crypto_kem = crypto_kem,
        crypto_sign = crypto_sign,
        crypto_cipher = crypto_cipher,
        css_framework = css_framework,
    );

    fs::write("syntara.toml", syntara_toml)?;
    println!("  {} Created syntara.toml", style("✓").green().bold());

    // Write .env with auto-generated keys
    if !Path::new(".env").exists() {
        let env = format!(
            r#"# ═══════════════════════════════════════════════════════════
#  Syntara Framework — Environment Configuration
#  Auto-generated with security keys
# ═══════════════════════════════════════════════════════════

# App
APP_NAME=syntara-app
APP_ENV=development
APP_PORT=3000
APP_KEY={app_key}
APP_DEBUG=true

# Security Keys (auto-generated)
JWT_SECRET={jwt_secret}
JWT_EXPIRY=3600
SESSION_SECRET={session_secret}
SESSION_LIFETIME=86400
CSRF_SECRET={csrf_secret}

# Database
DB_DRIVER={db_driver}
DB_TYPE={db_type}
DB_HOST=127.0.0.1
DB_PORT={db_port}
DB_NAME=syntara_db
DB_USER=syntara
DB_PASSWORD=
DB_CONNECTION_STRING={db_conn_string}

# Cryptography
CRYPTO_MODE={crypto_mode}
CRYPTO_KEM={crypto_kem}
CRYPTO_SIGN={crypto_sign}
CRYPTO_CIPHER={crypto_cipher}

# Frontend
CSS_FRAMEWORK={css_framework}

# Logging
LOG_LEVEL=info
LOG_FORMAT=pretty

# CORS
CORS_ORIGIN=*
CORS_METHODS=GET,POST,PUT,PATCH,DELETE,OPTIONS
CORS_HEADERS=Content-Type,Authorization

# Rate Limiting
RATE_LIMIT_WINDOW=60
RATE_LIMIT_MAX=100
"#,
            app_key = app_key,
            jwt_secret = jwt_secret,
            session_secret = session_secret,
            csrf_secret = csrf_secret,
            db_driver = db_driver,
            db_type = db_type,
            db_port = db_port,
            db_conn_string = db_conn_string,
            crypto_mode = crypto_mode,
            crypto_kem = crypto_kem,
            crypto_sign = crypto_sign,
            crypto_cipher = crypto_cipher,
            css_framework = css_framework,
        );
        fs::write(".env", env)?;
        println!(
            "  {} Created .env (with auto-generated security keys)",
            style("✓").green().bold()
        );
    } else {
        println!(
            "  {} .env already exists (skipped)",
            style("!").yellow().bold()
        );
    }

    // Write .gitignore
    if !Path::new(".gitignore").exists() {
        let gitignore = r#"/target
/storage/logs/*
/storage/cache/*
!.gitkeep
.env
*.pem
*.key
node_modules/
dist/
"#;
        fs::write(".gitignore", gitignore)?;
        println!("  {} Created .gitignore", style("✓").green().bold());
    }

    println!(
        "  {} Created directory structure",
        style("✓").green().bold()
    );

    println!("\n  {} Configuration Summary:", style("⚡").cyan().bold());
    println!(
        "     Database:       {} ({})",
        style(&db_type).cyan(),
        style(&db_driver).dim()
    );
    println!("     Crypto:         {}", style(&crypto_mode).cyan());
    println!("     CSS Framework:  {}", style(&css_framework).cyan());
    println!(
        "     Security Keys:  {} (auto-generated)",
        style("4 keys").green()
    );

    println!(
        "\n  {} Syntara initialized. Run '{}' to start the server.\n",
        style("✓").green().bold(),
        style("syntara serve").cyan()
    );

    Ok(())
}
