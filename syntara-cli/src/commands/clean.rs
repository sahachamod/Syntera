use std::fs;

use console::style;

use super::ensure_syntara_project;

pub async fn execute(all: bool) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    println!("\n  {} Cleaning project...\n", style("*").cyan().bold());

    let mut cleaned = 0u64;

    if let Ok(_metadata) = fs::metadata("target") {
        if all {
            let size = dir_size("target");
            fs::remove_dir_all("target")?;
            cleaned += size;
            println!(
                "  {} Removed target/ ({:.1} MB)",
                style("✓").green().bold(),
                size as f64 / 1_048_576.0
            );
        } else {
            let debug_path = "target/debug";
            if fs::metadata(debug_path).is_ok() {
                let size = dir_size(debug_path);
                fs::remove_dir_all(debug_path)?;
                cleaned += size;
                println!(
                    "  {} Removed target/debug/ ({:.1} MB)",
                    style("✓").green().bold(),
                    size as f64 / 1_048_576.0
                );
            }
        }
    }

    for cache_dir in &[".syntara-cache", "tmp"] {
        if fs::metadata(cache_dir).is_ok() {
            let size = dir_size(cache_dir);
            fs::remove_dir_all(cache_dir)?;
            cleaned += size;
            println!(
                "  {} Removed {}/ ({:.1} MB)",
                style("✓").green().bold(),
                cache_dir,
                size as f64 / 1_048_576.0
            );
        }
    }

    for log_pattern in &["*.log", "tarpaulin-report.html"] {
        if let Ok(entries) = glob_files(log_pattern) {
            for entry in entries {
                let size = fs::metadata(&entry).map(|m| m.len()).unwrap_or(0);
                fs::remove_file(&entry)?;
                cleaned += size;
                println!("  {} Removed {}", style("✓").green().bold(), entry);
            }
        }
    }

    println!(
        "\n  {} Cleaned {:.1} MB total.\n",
        style("✓").green().bold(),
        cleaned as f64 / 1_048_576.0
    );

    Ok(())
}

fn dir_size(path: &str) -> u64 {
    walkdir::WalkDir::new(path)
        .into_iter()
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .filter(|m| m.is_file())
        .map(|m| m.len())
        .sum()
}

fn glob_files(pattern: &str) -> anyhow::Result<Vec<String>> {
    let mut matches = Vec::new();
    if let Ok(entries) = fs::read_dir(".") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if let Some(suffix) = pattern.strip_prefix('*') {
                if name.ends_with(suffix) {
                    matches.push(name);
                }
            } else if name == pattern {
                matches.push(name);
            }
        }
    }
    Ok(matches)
}
