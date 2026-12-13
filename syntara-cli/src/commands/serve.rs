use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use console::style;

use super::ensure_syntara_project;

pub async fn execute(host: &str, port: u16, reload: bool) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    println!(
        "\n  {} Starting Syntara development server...\n",
        style("*").cyan().bold()
    );

    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();
    ctrlc::set_handler(move || {
        r.store(false, Ordering::SeqCst);
    })?;

    loop {
        println!("  {} Building project...", style("→").cyan());

        let build = Command::new("cargo")
            .args(["build"])
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status();

        match build {
            Ok(status) if status.success() => {
                println!(
                    "\n  {} Server running at {}\n",
                    style("✓").green().bold(),
                    style(format!("http://{}:{}", host, port))
                        .cyan()
                        .underlined()
                );
                println!("  {} Press Ctrl+C to stop\n", style("→").dim());

                let mut child = Command::new("cargo")
                    .args([
                        "run",
                        "--",
                        "serve",
                        "--host",
                        host,
                        "--port",
                        &port.to_string(),
                    ])
                    .stdout(Stdio::inherit())
                    .stderr(Stdio::inherit())
                    .spawn()?;

                if reload {
                    use notify::{Config, RecursiveMode, Watcher};
                    let (tx, rx) = std::sync::mpsc::channel();
                    let mut watcher = notify::RecommendedWatcher::new(tx, Config::default())?;
                    watcher.watch(std::path::Path::new("src"), RecursiveMode::Recursive)?;

                    loop {
                        if !running.load(Ordering::SeqCst) {
                            let _ = child.kill();
                            println!("\n  {} Server stopped.", style("✓").green().bold());
                            return Ok(());
                        }

                        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
                            Ok(Ok(event)) => {
                                let has_rs = event
                                    .paths
                                    .iter()
                                    .any(|p| p.extension().is_some_and(|e| e == "rs"));
                                if has_rs {
                                    println!(
                                        "\n  {} File changed, restarting...\n",
                                        style("↻").yellow().bold()
                                    );
                                    let _ = child.kill();
                                    let _ = child.wait();
                                    break;
                                }
                            }
                            Ok(Err(_)) => {}
                            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                            Err(_) => break,
                        }
                    }
                } else {
                    let _ = child.wait();
                    return Ok(());
                }
            }
            Ok(_) => {
                eprintln!(
                    "  {} Build failed. Fix errors and save to retry.",
                    style("✗").red().bold()
                );
                if !reload {
                    return Ok(());
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
            Err(e) => {
                anyhow::bail!("Failed to run cargo: {}", e);
            }
        }

        if !running.load(Ordering::SeqCst) {
            println!("\n  {} Server stopped.", style("✓").green().bold());
            return Ok(());
        }
    }
}
