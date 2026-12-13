use std::fs;
use std::path::Path;

use console::style;

use super::ensure_syntara_project;
use crate::PluginAction;

pub async fn execute(action: PluginAction) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    match action {
        PluginAction::List => list().await,
        PluginAction::Add { name } => add(&name).await,
        PluginAction::Remove { name } => remove(&name).await,
    }
}

async fn list() -> anyhow::Result<()> {
    println!("\n  {} Installed Plugins\n", style("*").cyan().bold());

    let plugins = load_plugins()?;

    if plugins.is_empty() {
        println!("  {} No plugins installed.\n", style("→").dim());
        println!(
            "  {} Install with: syntara plugin add <name>\n",
            style("→").cyan()
        );
        return Ok(());
    }

    for plugin in &plugins {
        println!("  {} {}", style("•").cyan(), plugin);
    }

    println!(
        "\n  {} {} plugin(s) installed.\n",
        style("→").dim(),
        plugins.len()
    );

    Ok(())
}

async fn add(name: &str) -> anyhow::Result<()> {
    println!(
        "\n  {} Installing plugin: {}\n",
        style("*").cyan().bold(),
        style(name).green()
    );

    let plugins_dir = Path::new("plugins");
    fs::create_dir_all(plugins_dir)?;

    let plugin_file = plugins_dir.join(format!("{}.toml", name));
    if plugin_file.exists() {
        anyhow::bail!("Plugin '{}' is already installed", name);
    }

    let config = format!(
        "[plugin]\nname = \"{}\"\nversion = \"0.1.0\"\nenabled = true\n",
        name
    );
    fs::write(&plugin_file, config)?;

    let mut plugins = load_plugins()?;
    plugins.push(name.to_string());
    save_plugins(&plugins)?;

    println!(
        "  {} Plugin '{}' installed.\n",
        style("✓").green().bold(),
        name
    );

    Ok(())
}

async fn remove(name: &str) -> anyhow::Result<()> {
    println!(
        "\n  {} Removing plugin: {}\n",
        style("*").cyan().bold(),
        style(name).yellow()
    );

    let plugin_file = Path::new("plugins").join(format!("{}.toml", name));
    if plugin_file.exists() {
        fs::remove_file(plugin_file)?;
    }

    let mut plugins = load_plugins()?;
    plugins.retain(|p| p != name);
    save_plugins(&plugins)?;

    println!(
        "  {} Plugin '{}' removed.\n",
        style("✓").green().bold(),
        name
    );

    Ok(())
}

fn load_plugins() -> anyhow::Result<Vec<String>> {
    let syntara_toml = fs::read_to_string("syntara.toml").unwrap_or_default();
    let mut plugins = Vec::new();
    let mut in_plugins = false;

    for line in syntara_toml.lines() {
        if line.trim() == "[plugins]" {
            in_plugins = true;
            continue;
        }
        if line.trim().starts_with('[') {
            in_plugins = false;
            continue;
        }
        if in_plugins {
            let name = line.trim().trim_matches('"').trim_matches('\'');
            if !name.is_empty() && !name.starts_with('#') {
                if let Some((n, _)) = name.split_once('=') {
                    plugins.push(n.trim().to_string());
                }
            }
        }
    }

    Ok(plugins)
}

fn save_plugins(plugins: &[String]) -> anyhow::Result<()> {
    let mut syntara_toml = fs::read_to_string("syntara.toml").unwrap_or_default();

    if !syntara_toml.contains("[plugins]") {
        syntara_toml.push_str("\n[plugins]\n");
        for plugin in plugins {
            syntara_toml.push_str(&format!("{} = {{ enabled = true }}\n", plugin));
        }
    }

    fs::write("syntara.toml", syntara_toml)?;
    Ok(())
}
