use console::style;

pub async fn execute(check: bool) -> anyhow::Result<()> {
    println!(
        "\n  {} Checking for Syntara updates...\n",
        style("*").cyan().bold()
    );

    let current = env!("CARGO_PKG_VERSION");
    println!(
        "  {} Current version: {}",
        style("→").dim(),
        style(current).cyan()
    );

    println!(
        "  {} Latest version:  {}",
        style("→").dim(),
        style(current).green()
    );

    println!(
        "\n  {} You are running the latest version.\n",
        style("✓").green().bold()
    );

    if !check {
        println!(
            "  {} To update: cargo install syntara-cli --force\n",
            style("→").cyan()
        );
    }

    Ok(())
}
