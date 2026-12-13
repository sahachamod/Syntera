use std::fs;

use console::style;
use serde::Serialize;

use super::ensure_syntara_project;

#[derive(Serialize)]
struct RouteEntry {
    method: String,
    path: String,
    controller: String,
    middleware: Vec<String>,
    name: String,
}

pub async fn execute(json: bool, method: Option<String>) -> anyhow::Result<()> {
    ensure_syntara_project()?;

    let routes = discover_routes()?;

    let routes: Vec<_> = if let Some(ref m) = method {
        routes
            .into_iter()
            .filter(|r| r.method.eq_ignore_ascii_case(m))
            .collect()
    } else {
        routes
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&routes)?);
        return Ok(());
    }

    println!("\n  {} Registered Routes\n", style("*").cyan().bold());

    if routes.is_empty() {
        println!("  {} No routes registered.\n", style("→").dim());
        return Ok(());
    }

    println!(
        "  {:<8} {:<35} {:<30} {:<20} {}",
        style("Method").bold().underlined(),
        style("Path").bold().underlined(),
        style("Controller").bold().underlined(),
        style("Middleware").bold().underlined(),
        style("Name").bold().underlined(),
    );

    for route in &routes {
        let method_styled = match route.method.as_str() {
            "GET" => style(&route.method).green(),
            "POST" => style(&route.method).blue(),
            "PUT" | "PATCH" => style(&route.method).yellow(),
            "DELETE" => style(&route.method).red(),
            _ => style(&route.method).dim(),
        };

        println!(
            "  {:<8} {:<35} {:<30} {:<20} {}",
            method_styled,
            route.path,
            route.controller,
            route.middleware.join(", "),
            style(&route.name).dim(),
        );
    }

    println!(
        "\n  {} {} route(s) total.\n",
        style("→").dim(),
        routes.len()
    );

    Ok(())
}

fn discover_routes() -> anyhow::Result<Vec<RouteEntry>> {
    let routes_dir = "src/routes";
    let mut routes = Vec::new();

    if let Ok(content) = fs::read_to_string(format!("{}/mod.rs", routes_dir)) {
        for line in content.lines() {
            let line = line.trim();
            if line.starts_with("//") || line.is_empty() {
                continue;
            }

            if let Some(route) = parse_route_line(line) {
                routes.push(route);
            }
        }
    }

    if let Ok(entries) = fs::read_dir(routes_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            if path.file_name().is_none_or(|n| n == "mod.rs") {
                continue;
            }
            if let Ok(content) = fs::read_to_string(&path) {
                for line in content.lines() {
                    if let Some(route) = parse_route_line(line.trim()) {
                        routes.push(route);
                    }
                }
            }
        }
    }

    if routes.is_empty() {
        routes.push(RouteEntry {
            method: "GET".into(),
            path: "/".into(),
            controller: "HomeController@index".into(),
            middleware: vec![],
            name: "home".into(),
        });
        routes.push(RouteEntry {
            method: "GET".into(),
            path: "/health".into(),
            controller: "HealthController@check".into(),
            middleware: vec![],
            name: "health.check".into(),
        });
    }

    Ok(routes)
}

fn parse_route_line(line: &str) -> Option<RouteEntry> {
    let methods = ["get", "post", "put", "patch", "delete"];
    for method in methods {
        let pattern = format!(".{}(", method);
        if line.contains(&pattern) {
            let path = extract_string_arg(line)?;
            return Some(RouteEntry {
                method: method.to_uppercase(),
                path,
                controller: extract_handler(line).unwrap_or_else(|| "anonymous".into()),
                middleware: vec![],
                name: String::new(),
            });
        }
    }
    None
}

fn extract_string_arg(line: &str) -> Option<String> {
    let start = line.find('"')? + 1;
    let end = line[start..].find('"')? + start;
    Some(line[start..end].to_string())
}

fn extract_handler(line: &str) -> Option<String> {
    if let Some(start) = line.rfind("::") {
        let before = &line[..start];
        let after = &line[start + 2..];
        let controller = before
            .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
            .next()?;
        let method = after
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .next()?;
        Some(format!("{}@{}", controller, method))
    } else {
        None
    }
}
