use std::process::{Command, Stdio};

use console::style;

use super::ensure_syntara_project;

pub async fn execute(check: bool) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    println!(
        "\n  {} {} code...\n",
        style("*").cyan().bold(),
        if check {
            "Checking formatting of"
        } else {
            "Formatting"
        }
    );

    let mut args = vec!["fmt", "--all"];
    if check {
        args.push("--check");
    }

    let status = Command::new("cargo")
        .args(&args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if status.success() {
        if check {
            println!(
                "\n  {} All files are properly formatted.\n",
                style("✓").green().bold()
            );
        } else {
            println!(
                "\n  {} Code formatted successfully.\n",
                style("✓").green().bold()
            );
        }
    } else if check {
        println!(
            "\n  {} Some files need formatting. Run 'syntara format' to fix.\n",
            style("⚠").yellow().bold()
        );
    }

    Ok(())
}
