use std::process::{Command, Stdio};

use console::style;

use super::ensure_syntara_project;

pub async fn execute(fix: bool) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    println!(
        "\n  {} Running linter...\n",
        style("*").cyan().bold()
    );

    let mut args = vec!["clippy", "--all-targets", "--all-features", "--"];
    if !fix {
        args.push("-D");
        args.push("warnings");
    }

    let status = Command::new("cargo")
        .args(&args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if status.success() {
        println!(
            "\n  {} No lint issues found.\n",
            style("✓").green().bold()
        );
    } else if fix {
        println!(
            "\n  {} Running cargo fix...\n",
            style("→").yellow()
        );
        let _ = Command::new("cargo")
            .args(["fix", "--allow-dirty", "--allow-staged"])
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()?;
        println!(
            "  {} Auto-fix applied where possible.\n",
            style("✓").green().bold()
        );
    } else {
        println!(
            "\n  {} Lint issues found. Use --fix to auto-fix.\n",
            style("⚠").yellow().bold()
        );
    }

    Ok(())
}
