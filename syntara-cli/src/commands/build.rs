use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use console::style;
use indicatif::{ProgressBar, ProgressStyle};

use super::ensure_syntara_project;

pub async fn execute(target: Option<String>, docker: bool, lto: bool) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    println!(
        "\n  {} Building Syntara project for production...\n",
        style("*").cyan().bold()
    );

    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.cyan} {msg}")
            .unwrap(),
    );

    if lto {
        pb.set_message("Enabling LTO in Cargo.toml...");
        enable_lto()?;
    }

    let mut args = vec!["build", "--release"];
    let target_str;
    if let Some(ref t) = target {
        target_str = t.clone();
        args.push("--target");
        args.push(&target_str);
    }

    pb.set_message("Compiling release build...");
    let status = Command::new("cargo")
        .args(&args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    pb.finish_and_clear();

    if !status.success() {
        anyhow::bail!("Build failed");
    }

    let binary_path = if let Some(ref t) = target {
        format!("target/{}/release", t)
    } else {
        "target/release".to_string()
    };

    let project_name = get_project_name()?;
    let bin_path = Path::new(&binary_path).join(&project_name);
    if bin_path.exists() {
        let metadata = fs::metadata(&bin_path)?;
        let size_mb = metadata.len() as f64 / 1_048_576.0;
        println!(
            "  {} Build complete: {} ({:.1} MB)",
            style("✓").green().bold(),
            style(bin_path.display()).cyan(),
            size_mb
        );
    } else {
        println!("  {} Build complete", style("✓").green().bold());
    }

    if docker {
        generate_docker_files(&project_name)?;
    }

    println!();
    Ok(())
}

fn get_project_name() -> anyhow::Result<String> {
    let cargo_toml = fs::read_to_string("Cargo.toml")?;
    for line in cargo_toml.lines() {
        if let Some(name) = line.strip_prefix("name") {
            let name = name.trim().trim_start_matches('=').trim().trim_matches('"');
            return Ok(name.to_string());
        }
    }
    Ok("app".to_string())
}

fn enable_lto() -> anyhow::Result<()> {
    let cargo_toml = fs::read_to_string("Cargo.toml")?;
    if !cargo_toml.contains("[profile.release]") {
        let updated = format!(
            "{}\n\n[profile.release]\nlto = true\ncodegen-units = 1\nopt-level = 3\nstrip = true\n",
            cargo_toml
        );
        fs::write("Cargo.toml", updated)?;
    }
    Ok(())
}

fn generate_docker_files(project_name: &str) -> anyhow::Result<()> {
    let dockerfile = format!(
        r#"FROM rust:1.83-slim as builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/{name} /usr/local/bin/app
COPY --from=builder /app/.env /app/.env
COPY --from=builder /app/static /app/static
COPY --from=builder /app/views /app/views
WORKDIR /app
EXPOSE 3000
CMD ["app"]
"#,
        name = project_name
    );

    fs::write("Dockerfile", dockerfile)?;
    println!(
        "  {} Generated Dockerfile",
        style("✓").green().bold()
    );
    Ok(())
}
