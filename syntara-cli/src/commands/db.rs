use std::collections::HashSet;
use std::fs;
use std::path::Path;

use async_trait::async_trait;
use console::style;

use syntara_orm::connection::{connect, ConnectionPool, DatabaseConfig};
use syntara_orm::migration::{Migration, MigrationRunner};
use syntara_orm::schema::Schema;
use syntara_orm::OrmResult;

use super::{
    ensure_syntara_project, load_project_db_config, project_connection_url, ProjectDbConfig,
};
use crate::DbAction;

pub async fn execute(action: DbAction) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    match action {
        DbAction::Migrate { step } => migrate(step).await,
        DbAction::Rollback { steps } => rollback(steps).await,
        DbAction::Reset => reset().await,
        DbAction::Refresh => refresh().await,
        DbAction::Seed { class } => seed(class).await,
        DbAction::Status => status().await,
        DbAction::Create => create().await,
        DbAction::Drop { force } => drop_db(force).await,
    }
}

// ---------------------------------------------------------------------------
// Connecting to the project's configured database (reads syntara.toml)
// ---------------------------------------------------------------------------

async fn connect_project_db() -> anyhow::Result<ConnectionPool> {
    let db = load_project_db_config()?;
    let url = project_connection_url(&db).ok_or_else(|| {
        anyhow::anyhow!(
            "database.driver = \"{}\" in syntara.toml has no built-in syntara-orm driver.\n  \
             Real migrations only work for postgres, mysql/mariadb, sqlite, mongodb and redis.",
            db.driver
        )
    })?;

    let config =
        DatabaseConfig::new(&url).map_err(|e| anyhow::anyhow!("Invalid database config: {e}"))?;
    connect(&config)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to connect to the database: {e}"))
}

/// A connection URL for the server's maintenance/admin database, used to
/// CREATE/DROP the project's own database (you can't do that while connected
/// to the database you're creating or dropping). Only Postgres and
/// MySQL/MariaDB support this.
fn admin_connection_url(db: &ProjectDbConfig) -> anyhow::Result<String> {
    let mut url = match db.driver.as_str() {
        "postgres" | "postgresql" => {
            url::Url::parse(&format!("postgres://{}:{}/postgres", db.host, db.port))?
        }
        "mysql" | "mariadb" => url::Url::parse(&format!("mysql://{}:{}", db.host, db.port))?,
        other => anyhow::bail!("'syntara db create'/'drop' aren't implemented for driver '{other}'. Use that database's own tooling instead."),
    };
    if !db.username.is_empty() {
        url.set_username(&db.username)
            .map_err(|_| anyhow::anyhow!("invalid database username"))?;
    }
    if !db.password.is_empty() {
        url.set_password(Some(&db.password))
            .map_err(|_| anyhow::anyhow!("invalid database password"))?;
    }
    Ok(url.to_string())
}

async fn run_admin_sql(pool: ConnectionPool, sql: &str) -> OrmResult<()> {
    let mut schema = Schema::new(pool);
    schema.raw(sql);
    schema.execute().await
}

// ---------------------------------------------------------------------------
// Migration files: migrations/{version}_{name}.sql, with "-- +up" and
// "-- +down" marker lines separating the two directions.
// ---------------------------------------------------------------------------

struct SqlFileMigration {
    version: String,
    name: String,
    up_sql: String,
    down_sql: String,
}

#[async_trait]
impl Migration for SqlFileMigration {
    fn version(&self) -> &str {
        &self.version
    }

    fn name(&self) -> &str {
        &self.name
    }

    async fn up(&self, schema: &mut Schema) -> OrmResult<()> {
        if !self.up_sql.trim().is_empty() {
            schema.raw(&self.up_sql);
        }
        Ok(())
    }

    async fn down(&self, schema: &mut Schema) -> OrmResult<()> {
        if !self.down_sql.trim().is_empty() {
            schema.raw(&self.down_sql);
        }
        Ok(())
    }
}

const UP_MARKER: &str = "-- +up";
const DOWN_MARKER: &str = "-- +down";

fn split_up_down(content: &str) -> (String, String) {
    let up_marker = content.find(UP_MARKER);
    let down_marker = content.find(DOWN_MARKER);

    match (up_marker, down_marker) {
        (Some(up_start), Some(down_start)) if down_start > up_start => {
            let up_sql = content[up_start + UP_MARKER.len()..down_start].to_string();
            let down_sql = content[down_start + DOWN_MARKER.len()..].to_string();
            (up_sql, down_sql)
        }
        (Some(up_start), _) => (
            content[up_start + UP_MARKER.len()..].to_string(),
            String::new(),
        ),
        _ => (content.to_string(), String::new()),
    }
}

fn parse_migration_file(path: &Path) -> anyhow::Result<SqlFileMigration> {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid migration filename: {}", path.display()))?;
    let (version, name) = stem.split_once('_').unwrap_or((stem, stem));

    let content = fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Could not read {}: {e}", path.display()))?;
    let (up_sql, down_sql) = split_up_down(&content);

    Ok(SqlFileMigration {
        version: version.to_string(),
        name: name.to_string(),
        up_sql,
        down_sql,
    })
}

fn load_migrations() -> anyhow::Result<Vec<Box<dyn Migration>>> {
    let dir = Path::new("migrations");
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut paths: Vec<_> = fs::read_dir(dir)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "sql"))
        .collect();
    paths.sort();

    paths
        .into_iter()
        .map(|p| parse_migration_file(&p).map(|m| Box::new(m) as Box<dyn Migration>))
        .collect()
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

async fn migrate(step: Option<u32>) -> anyhow::Result<()> {
    println!("\n  {} Running migrations...\n", style("*").cyan().bold());

    if load_migrations()?.is_empty() {
        println!(
            "  {} No migration files found in migrations/.\n",
            style("→").dim()
        );
        return Ok(());
    }

    let pool = connect_project_db().await?;

    // Find which migrations are pending first, so --step can limit how many run.
    let probe = MigrationRunner::new(pool.clone()).add_migrations(load_migrations()?);
    let pending: Vec<String> = probe
        .status()
        .await?
        .into_iter()
        .filter(|s| s.pending)
        .map(|s| s.version)
        .collect();

    if pending.is_empty() {
        println!("  {} No pending migrations.\n", style("→").dim());
        return Ok(());
    }

    let limit = step.map(|s| s as usize).unwrap_or(pending.len());
    let to_run: HashSet<&str> = pending.iter().take(limit).map(|s| s.as_str()).collect();

    let runner = MigrationRunner::new(pool).add_migrations(
        load_migrations()?
            .into_iter()
            .filter(|m| to_run.contains(m.version()))
            .collect(),
    );

    let ran = runner.run_pending().await?;
    for name in &ran {
        println!("  {} Migrated: {}", style("✓").green(), style(name).cyan());
    }

    println!(
        "\n  {} Migrated {} file(s) successfully.\n",
        style("✓").green().bold(),
        ran.len()
    );

    Ok(())
}

async fn rollback(steps: u32) -> anyhow::Result<()> {
    println!(
        "\n  {} Rolling back {} batch(es)...\n",
        style("*").cyan().bold(),
        steps
    );

    let pool = connect_project_db().await?;
    let runner = MigrationRunner::new(pool).add_migrations(load_migrations()?);
    let rolled_back = runner.rollback(steps).await?;

    if rolled_back.is_empty() {
        println!("  {} Nothing to roll back.\n", style("→").dim());
        return Ok(());
    }

    for name in &rolled_back {
        println!(
            "  {} Rolled back: {}",
            style("↩").yellow(),
            style(name).cyan()
        );
    }

    println!(
        "\n  {} Rolled back {} migration(s).\n",
        style("✓").green().bold(),
        rolled_back.len()
    );

    Ok(())
}

/// Rolls back every applied migration. Matches `MigrationRunner::reset` —
/// unlike the old simulated command, this does NOT re-run migrations
/// afterward (use `syntara db refresh` for that), matching the Laravel
/// convention this CLI otherwise follows.
async fn reset() -> anyhow::Result<()> {
    println!(
        "\n  {} Rolling back all migrations...\n",
        style("*").cyan().bold()
    );

    let pool = connect_project_db().await?;
    let runner = MigrationRunner::new(pool).add_migrations(load_migrations()?);
    let rolled_back = runner.reset().await?;

    println!(
        "\n  {} Database reset complete. {} migration(s) rolled back.\n",
        style("✓").green().bold(),
        rolled_back.len()
    );

    Ok(())
}

async fn refresh() -> anyhow::Result<()> {
    println!(
        "\n  {} Rolling back and re-running all migrations...\n",
        style("*").cyan().bold()
    );

    let pool = connect_project_db().await?;
    let runner = MigrationRunner::new(pool).add_migrations(load_migrations()?);
    let (rolled_back, migrated) = runner.refresh().await?;

    println!(
        "\n  {} Rolled back {} migration(s), re-ran {} migration(s).\n",
        style("✓").green().bold(),
        rolled_back.len(),
        migrated.len()
    );

    seed(None).await
}

/// Seeders are real Rust code living in the project (`src/database/seeders/`,
/// implementing `syntara_orm::seeder::Seeder`), so this CLI binary can't run
/// them directly — it has no way to load the project's compiled types. It
/// shells out to `cargo run -- --seed [class]` instead, which `main.rs`
/// handles by calling `bootstrap::app::run_seeders` in-process.
async fn seed(class: Option<String>) -> anyhow::Result<()> {
    println!("\n  {} Running seeders...\n", style("*").cyan().bold());

    let mut args = vec!["run".to_string(), "--".to_string(), "--seed".to_string()];
    if let Some(name) = &class {
        args.push(name.clone());
    }

    let status = std::process::Command::new("cargo").args(&args).status();

    match status {
        Ok(s) if s.success() => {
            println!("\n  {} Seeding complete.\n", style("✓").green().bold());
            Ok(())
        }
        Ok(s) => anyhow::bail!("cargo run exited with {s}"),
        Err(e) => anyhow::bail!("failed to run `cargo run -- --seed`: {e}"),
    }
}

async fn status() -> anyhow::Result<()> {
    println!("\n  {} Migration Status\n", style("*").cyan().bold());

    let migrations = load_migrations()?;
    if migrations.is_empty() {
        println!(
            "  {} No migration files found in migrations/.\n",
            style("→").dim()
        );
        return Ok(());
    }

    let pool = connect_project_db().await?;
    let runner = MigrationRunner::new(pool).add_migrations(migrations);
    let statuses = runner.status().await?;

    println!(
        "  {:<6} {:<45} {}",
        style("Batch").bold().underlined(),
        style("Migration").bold().underlined(),
        style("Status").bold().underlined()
    );

    for s in &statuses {
        let batch = s
            .batch
            .map(|b| b.to_string())
            .unwrap_or_else(|| "-".to_string());
        let label = format!("{}_{}", s.version, s.name);
        let status_label = if s.pending {
            style("Pending").yellow().to_string()
        } else {
            style("Ran").green().to_string()
        };
        println!("  {batch:<6} {label:<45} {status_label}");
    }

    println!();
    Ok(())
}

async fn create() -> anyhow::Result<()> {
    let db = load_project_db_config()?;
    println!(
        "\n  {} Creating database '{}'...",
        style("*").cyan().bold(),
        style(&db.database).green()
    );

    match db.driver.as_str() {
        "sqlite" => {
            let path = db.path.clone().unwrap_or_else(|| db.database.clone());
            if let Some(parent) = Path::new(&path).parent() {
                fs::create_dir_all(parent)?;
            }
            connect_project_db().await?;
            println!(
                "  {} SQLite database file ready at {}.\n",
                style("✓").green().bold(),
                path
            );
        }
        "postgres" | "postgresql" => {
            let pool = connect(&DatabaseConfig::new(&admin_connection_url(&db)?)?).await?;
            run_admin_sql(pool, &format!("CREATE DATABASE \"{}\"", db.database)).await?;
            println!(
                "  {} Database '{}' created.\n",
                style("✓").green().bold(),
                db.database
            );
        }
        "mysql" | "mariadb" => {
            let pool = connect(&DatabaseConfig::new(&admin_connection_url(&db)?)?).await?;
            run_admin_sql(
                pool,
                &format!("CREATE DATABASE IF NOT EXISTS `{}`", db.database),
            )
            .await?;
            println!(
                "  {} Database '{}' created.\n",
                style("✓").green().bold(),
                db.database
            );
        }
        other => {
            println!(
                "  {} 'syntara db create' isn't implemented for driver '{other}'. Create it with that database's own tooling.\n",
                style("!").yellow().bold(),
            );
        }
    }

    Ok(())
}

async fn drop_db(force: bool) -> anyhow::Result<()> {
    let db = load_project_db_config()?;

    if !force {
        use dialoguer::Confirm;
        let confirmed = Confirm::new()
            .with_prompt(format!(
                "Are you sure you want to drop '{}'? This cannot be undone.",
                db.database
            ))
            .default(false)
            .interact()?;

        if !confirmed {
            println!("  {} Cancelled.", style("→").dim());
            return Ok(());
        }
    }

    println!(
        "  {} Dropping database '{}'...",
        style("*").cyan().bold(),
        style(&db.database).red()
    );

    match db.driver.as_str() {
        "sqlite" => {
            let path = db.path.clone().unwrap_or_else(|| db.database.clone());
            if Path::new(&path).exists() {
                fs::remove_file(&path)?;
            }
            println!(
                "  {} SQLite database file removed.\n",
                style("✓").green().bold()
            );
        }
        "postgres" | "postgresql" => {
            let pool = connect(&DatabaseConfig::new(&admin_connection_url(&db)?)?).await?;
            run_admin_sql(
                pool,
                &format!("DROP DATABASE IF EXISTS \"{}\"", db.database),
            )
            .await?;
            println!(
                "  {} Database '{}' dropped.\n",
                style("✓").green().bold(),
                db.database
            );
        }
        "mysql" | "mariadb" => {
            let pool = connect(&DatabaseConfig::new(&admin_connection_url(&db)?)?).await?;
            run_admin_sql(pool, &format!("DROP DATABASE IF EXISTS `{}`", db.database)).await?;
            println!(
                "  {} Database '{}' dropped.\n",
                style("✓").green().bold(),
                db.database
            );
        }
        other => {
            println!(
                "  {} 'syntara db drop' isn't implemented for driver '{other}'. Drop it with that database's own tooling.\n",
                style("!").yellow().bold(),
            );
        }
    }

    Ok(())
}
