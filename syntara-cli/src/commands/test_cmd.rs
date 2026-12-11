use std::process::{Command, Stdio};

use console::style;

use super::ensure_syntara_project;

pub async fn execute(filter: Option<String>, coverage: bool, watch: bool) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    println!(
        "\n  {} Running tests...\n",
        style("*").cyan().bold()
    );

    if watch {
        run_watch_mode(filter, coverage).await
    } else {
        run_tests(filter.as_deref(), coverage)
    }
}

fn run_tests(filter: Option<&str>, coverage: bool) -> anyhow::Result<()> {
    let mut args = vec!["test"];

    if coverage {
        println!(
            "  {} Coverage requires cargo-tarpaulin. Install with: cargo install cargo-tarpaulin\n",
            style("→").yellow()
        );
        args = vec!["tarpaulin", "--out", "Html"];
    }

    if let Some(f) = filter {
        args.push("--");
        args.push(f);
    }

    let tool = if coverage { "cargo" } else { "cargo" };
    let status = Command::new(tool)
        .args(&args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()?;

    if status.success() {
        println!(
            "\n  {} All tests passed.\n",
            style("✓").green().bold()
        );
        if coverage {
            println!(
                "  {} Coverage report: tarpaulin-report.html\n",
                style("→").cyan()
            );
        }
    } else {
        println!(
            "\n  {} Some tests failed.\n",
            style("✗").red().bold()
        );
    }

    Ok(())
}

async fn run_watch_mode(filter: Option<String>, coverage: bool) -> anyhow::Result<()> {
    println!(
        "  {} Watch mode: tests will re-run on file changes. Press Ctrl+C to stop.\n",
        style("→").cyan()
    );

    use notify::{Watcher, RecursiveMode, Config};
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = notify::RecommendedWatcher::new(tx, Config::default())?;
    watcher.watch(std::path::Path::new("src"), RecursiveMode::Recursive)?;
    watcher.watch(std::path::Path::new("tests"), RecursiveMode::Recursive)?;

    run_tests(filter.as_deref(), coverage)?;

    loop {
        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(Ok(event)) => {
                let has_rs = event.paths.iter().any(|p| {
                    p.extension().map_or(false, |e| e == "rs")
                });
                if has_rs {
                    println!(
                        "\n  {} File changed, re-running tests...\n",
                        style("↻").yellow().bold()
                    );
                    run_tests(filter.as_deref(), coverage)?;
                }
            }
            Ok(Err(_)) => {}
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
            Err(_) => break,
        }
    }

    Ok(())
}
