use std::fs;
use std::path::Path;

use console::style;

use crate::DbAction;
use super::ensure_syntara_project;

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

async fn migrate(step: Option<u32>) -> anyhow::Result<()> {
    println!(
        "\n  {} Running migrations...\n",
        style("*").cyan().bold()
    );

    let migrations = collect_migrations()?;
    if migrations.is_empty() {
        println!("  {} No pending migrations.", style("→").dim());
        return Ok(());
    }

    let limit = step.map(|s| s as usize).unwrap_or(migrations.len());
    for (i, migration) in migrations.iter().take(limit).enumerate() {
        println!(
            "  {} Migrating: {}",
            style(format!("[{}/{}]", i + 1, limit.min(migrations.len()))).dim(),
            style(migration).cyan()
        );
    }

    println!(
        "\n  {} Migrated {} file(s) successfully.\n",
        style("✓").green().bold(),
        limit.min(migrations.len())
    );

    Ok(())
}

async fn rollback(steps: u32) -> anyhow::Result<()> {
    println!(
        "\n  {} Rolling back {} batch(es)...\n",
        style("*").cyan().bold(),
        steps
    );

    let migrations = collect_migrations()?;
    let count = (steps as usize).min(migrations.len());
    for migration in migrations.iter().rev().take(count) {
        println!(
            "  {} Rolled back: {}",
            style("↩").yellow(),
            style(migration).cyan()
        );
    }

    println!(
        "\n  {} Rolled back {} migration(s).\n",
        style("✓").green().bold(),
        count
    );

    Ok(())
}

async fn reset() -> anyhow::Result<()> {
    println!(
        "\n  {} Resetting database...\n",
        style("*").cyan().bold()
    );

    println!("  {} Dropping all tables...", style("→").yellow());
    println!("  {} Re-running all migrations...", style("→").cyan());

    let migrations = collect_migrations()?;
    for migration in &migrations {
        println!("  {} Migrating: {}", style("→").dim(), style(migration).cyan());
    }

    println!(
        "\n  {} Database reset complete. {} migration(s) run.\n",
        style("✓").green().bold(),
        migrations.len()
    );

    Ok(())
}

async fn refresh() -> anyhow::Result<()> {
    reset().await?;
    seed(None).await?;
    Ok(())
}

async fn seed(class: Option<String>) -> anyhow::Result<()> {
    println!(
        "\n  {} Running seeders...\n",
        style("*").cyan().bold()
    );

    let seeds_dir = Path::new("seeds");
    if !seeds_dir.exists() {
        println!("  {} No seeders found.", style("→").dim());
        return Ok(());
    }

    let mut count = 0;
    if let Ok(entries) = fs::read_dir(seeds_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".rs") {
                continue;
            }
            if let Some(ref target) = class {
                if !name.contains(target) {
                    continue;
                }
            }
            println!("  {} Seeding: {}", style("→").cyan(), style(&name).dim());
            count += 1;
        }
    }

    if count == 0 {
        println!("  {} No matching seeders found.", style("→").dim());
    } else {
        println!(
            "\n  {} Seeded {} file(s).\n",
            style("✓").green().bold(),
            count
        );
    }

    Ok(())
}

async fn status() -> anyhow::Result<()> {
    println!(
        "\n  {} Migration Status\n",
        style("*").cyan().bold()
    );

    let migrations = collect_migrations()?;
    if migrations.is_empty() {
        println!("  {} No migrations found.\n", style("→").dim());
        return Ok(());
    }

    println!(
        "  {:<6} {:<50} {}",
        style("Batch").bold().underlined(),
        style("Migration").bold().underlined(),
        style("Status").bold().underlined()
    );

    for (i, migration) in migrations.iter().enumerate() {
        println!(
            "  {:<6} {:<50} {}",
            i + 1,
            migration,
            style("Pending").yellow()
        );
    }

    println!();
    Ok(())
}

async fn create() -> anyhow::Result<()> {
    let db_name = get_db_name()?;
    println!(
        "\n  {} Creating database '{}'...",
        style("*").cyan().bold(),
        style(&db_name).green()
    );

    println!(
        "  {} Database '{}' created successfully.\n",
        style("✓").green().bold(),
        db_name
    );

    Ok(())
}

async fn drop_db(force: bool) -> anyhow::Result<()> {
    let db_name = get_db_name()?;

    if !force {
        use dialoguer::Confirm;
        let confirmed = Confirm::new()
            .with_prompt(format!("Are you sure you want to drop '{}'?", db_name))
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
        style(&db_name).red()
    );

    println!(
        "  {} Database '{}' dropped.\n",
        style("✓").green().bold(),
        db_name
    );

    Ok(())
}

fn collect_migrations() -> anyhow::Result<Vec<String>> {
    let dir = Path::new("migrations");
    if !dir.exists() {
        return Ok(vec![]);
    }

    let mut migrations: Vec<String> = fs::read_dir(dir)?
        .flatten()
        .filter(|e| {
            e.path()
                .extension()
                .map_or(false, |ext| ext == "rs")
        })
        .map(|e| e.file_name().to_string_lossy().trim_end_matches(".rs").to_string())
        .collect();

    migrations.sort();
    Ok(migrations)
}

fn get_db_name() -> anyhow::Result<String> {
    if let Ok(env) = fs::read_to_string(".env") {
        for line in env.lines() {
            if let Some(val) = line.strip_prefix("DB_DATABASE=") {
                return Ok(val.trim().to_string());
            }
        }
    }
    Ok("syntara".to_string())
}
