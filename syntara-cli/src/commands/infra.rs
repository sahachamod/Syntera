use std::fs;
use std::path::Path;
use std::process::Command;

use console::style;

use super::ensure_syntara_project;
use crate::InfraAction;

pub async fn execute(action: InfraAction) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    match action {
        InfraAction::Status => status().await,
        InfraAction::DockerUp { detach } => docker_up(detach).await,
        InfraAction::DockerDown => docker_down().await,
        InfraAction::DockerBuild => docker_build().await,
        InfraAction::DockerLogs { follow } => docker_logs(follow).await,
        InfraAction::TfInit => tf_command("init").await,
        InfraAction::TfPlan => tf_command("plan").await,
        InfraAction::TfApply => tf_command("apply").await,
        InfraAction::TfDestroy => tf_command("destroy").await,
        InfraAction::AnsibleProvision => ansible_run("playbook.yml").await,
        InfraAction::AnsibleDeploy => ansible_run("deploy.yml").await,
    }
}

async fn status() -> anyhow::Result<()> {
    println!("\n  {} Infrastructure Status\n", style("*").cyan().bold());

    let has_docker = Path::new("docker/Dockerfile").exists();
    let has_terraform = Path::new("infra/terraform/main.tf").exists();
    let has_ansible = Path::new("infra/ansible/playbook.yml").exists();
    let has_makefile = Path::new("Makefile").exists();

    println!(
        "  Docker:    {}",
        if has_docker {
            style("configured").green()
        } else {
            style("not configured").dim()
        }
    );
    println!(
        "  Terraform: {}",
        if has_terraform {
            style("configured").green()
        } else {
            style("not configured").dim()
        }
    );
    println!(
        "  Ansible:   {}",
        if has_ansible {
            style("configured").green()
        } else {
            style("not configured").dim()
        }
    );
    println!(
        "  Makefile:  {}",
        if has_makefile {
            style("available").green()
        } else {
            style("not available").dim()
        }
    );
    println!();

    if has_docker {
        let output = Command::new("docker")
            .args(["compose", "ps", "--format", "table"])
            .output();
        if let Ok(out) = output {
            if out.status.success() {
                let stdout = String::from_utf8_lossy(&out.stdout);
                if !stdout.trim().is_empty() {
                    println!("  {} Running containers:", style("→").cyan());
                    for line in stdout.lines() {
                        println!("    {}", line);
                    }
                    println!();
                } else {
                    println!("  {} No containers running\n", style("→").dim());
                }
            }
        }
    }

    if has_terraform {
        let tf_state = Path::new("infra/terraform/terraform.tfstate");
        if tf_state.exists() {
            println!(
                "  {} Terraform state exists (infrastructure deployed)",
                style("→").cyan()
            );
        } else {
            println!(
                "  {} Terraform state not found (not yet deployed)",
                style("→").dim()
            );
        }
        println!();
    }

    Ok(())
}

async fn docker_up(detach: bool) -> anyhow::Result<()> {
    println!(
        "\n  {} Starting Docker development environment...\n",
        style("*").cyan().bold()
    );

    let compose_file = if Path::new("docker/docker-compose.dev.yml").exists() {
        "docker/docker-compose.dev.yml"
    } else {
        "docker/docker-compose.yml"
    };

    let mut args = vec!["compose", "-f", compose_file, "up", "--build"];
    if detach {
        args.push("-d");
    }

    let status = Command::new("docker").args(&args).status()?;

    if !status.success() {
        anyhow::bail!("Docker compose failed");
    }

    if detach {
        println!(
            "\n  {} Containers started. Use 'syntara infra docker-logs' to view logs.\n",
            style("✓").green().bold()
        );
    }

    Ok(())
}

async fn docker_down() -> anyhow::Result<()> {
    println!(
        "\n  {} Stopping Docker containers...\n",
        style("*").cyan().bold()
    );

    let compose_file = if Path::new("docker/docker-compose.dev.yml").exists() {
        "docker/docker-compose.dev.yml"
    } else {
        "docker/docker-compose.yml"
    };

    let status = Command::new("docker")
        .args(["compose", "-f", compose_file, "down"])
        .status()?;

    if status.success() {
        println!("\n  {} Containers stopped.\n", style("✓").green().bold());
    }

    Ok(())
}

async fn docker_build() -> anyhow::Result<()> {
    println!(
        "\n  {} Building production Docker image...\n",
        style("*").cyan().bold()
    );

    let project_name = get_project_name()?;

    let status = Command::new("docker")
        .args([
            "build",
            "-t",
            &format!("{}:latest", project_name),
            "-f",
            "docker/Dockerfile",
            ".",
        ])
        .status()?;

    if status.success() {
        println!(
            "\n  {} Image built: {}:latest\n",
            style("✓").green().bold(),
            project_name
        );
    } else {
        anyhow::bail!("Docker build failed");
    }

    Ok(())
}

async fn docker_logs(follow: bool) -> anyhow::Result<()> {
    let compose_file = if Path::new("docker/docker-compose.dev.yml").exists() {
        "docker/docker-compose.dev.yml"
    } else {
        "docker/docker-compose.yml"
    };

    let mut args = vec!["compose", "-f", compose_file, "logs"];
    if follow {
        args.push("-f");
    }

    let _ = Command::new("docker").args(&args).status()?;

    Ok(())
}

async fn tf_command(action: &str) -> anyhow::Result<()> {
    let tf_dir = Path::new("infra/terraform");
    if !tf_dir.exists() {
        anyhow::bail!(
            "Terraform directory not found. Run 'syntara new' with Full Stack infrastructure mode."
        );
    }

    println!(
        "\n  {} Running terraform {}...\n",
        style("*").cyan().bold(),
        action
    );

    let status = Command::new("terraform")
        .arg(action)
        .current_dir(tf_dir)
        .status()?;

    if !status.success() {
        anyhow::bail!("Terraform {} failed", action);
    }

    Ok(())
}

async fn ansible_run(playbook: &str) -> anyhow::Result<()> {
    let ansible_dir = Path::new("infra/ansible");
    if !ansible_dir.exists() {
        anyhow::bail!(
            "Ansible directory not found. Run 'syntara new' with Full Stack infrastructure mode."
        );
    }

    println!(
        "\n  {} Running ansible-playbook {}...\n",
        style("*").cyan().bold(),
        playbook
    );

    let status = Command::new("ansible-playbook")
        .args(["-i", "inventory/hosts.yml", playbook])
        .current_dir(ansible_dir)
        .status()?;

    if !status.success() {
        anyhow::bail!("Ansible playbook failed");
    }

    Ok(())
}

fn get_project_name() -> anyhow::Result<String> {
    let cargo = fs::read_to_string("Cargo.toml")?;
    for line in cargo.lines() {
        if let Some(rest) = line.strip_prefix("name") {
            let name = rest.trim().trim_start_matches('=').trim().trim_matches('"');
            return Ok(name.to_string());
        }
    }
    Ok("syntara-app".to_string())
}
