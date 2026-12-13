pub mod build;
pub mod clean;
pub mod crypto_cmd;
pub mod db;
pub mod deploy;
pub mod doctor;
pub mod env;
pub mod format;
pub mod generate;
pub mod info;
pub mod infra;
pub mod init;
pub mod key;
pub mod lint;
pub mod new;
pub mod plugin;
pub mod routes;
pub mod serve;
pub mod test_cmd;
pub mod update;

use std::fs;
use std::path::Path;

pub fn ensure_syntara_project() -> anyhow::Result<()> {
    if !Path::new("syntara.toml").exists() {
        anyhow::bail!("Not a Syntara project. Run 'syntara new <name>' or 'syntara init' first.");
    }
    Ok(())
}

/// The `[database]` section of a generated project's `syntara.toml`, as read
/// directly by the CLI (not via `syntara-core`, to keep the CLI binary free
/// of the web-framework dependencies that crate pulls in).
#[derive(Debug, Default, serde::Deserialize)]
pub struct ProjectDbConfig {
    #[serde(default)]
    pub driver: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub database: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    /// Set for embedded drivers (sqlite, duckdb, ...) instead of host/port.
    #[serde(default)]
    pub path: Option<String>,
}

#[derive(Debug, Default, serde::Deserialize)]
struct SyntaraToml {
    #[serde(default)]
    database: ProjectDbConfig,
}

/// Reads the `[database]` section of `syntara.toml` in the current directory.
/// Call [`ensure_syntara_project`] first so the error for a missing file is
/// the friendlier "not a Syntara project" message.
pub fn load_project_db_config() -> anyhow::Result<ProjectDbConfig> {
    let raw = fs::read_to_string("syntara.toml")
        .map_err(|e| anyhow::anyhow!("Could not read syntara.toml: {e}"))?;
    let parsed: SyntaraToml =
        toml::from_str(&raw).map_err(|e| anyhow::anyhow!("Could not parse syntara.toml: {e}"))?;
    Ok(parsed.database)
}

/// Builds a connection URL for the database backends `syntara-orm` actually
/// implements (postgres, mysql/mariadb, sqlite, mongodb, redis). Returns
/// `None` for any other driver, since no real driver exists for it yet —
/// mirrors `syntara_core::config::DatabaseConfig::connection_url`.
pub fn project_connection_url(db: &ProjectDbConfig) -> Option<String> {
    let scheme = match db.driver.as_str() {
        "sqlite" => {
            let path = db.path.clone().unwrap_or_else(|| db.database.clone());
            return Some(format!("sqlite://{path}"));
        }
        "redis" => {
            let mut url = url::Url::parse(&format!("redis://{}:{}", db.host, db.port)).ok()?;
            if !db.username.is_empty() {
                url.set_username(&db.username).ok()?;
            }
            if !db.password.is_empty() {
                url.set_password(Some(&db.password)).ok()?;
            }
            return Some(url.to_string());
        }
        "postgres" | "postgresql" => "postgres",
        "mysql" | "mariadb" => "mysql",
        "mongodb" => "mongodb",
        _ => return None,
    };

    let mut url = url::Url::parse(&format!(
        "{scheme}://{}:{}/{}",
        db.host, db.port, db.database
    ))
    .ok()?;
    if !db.username.is_empty() {
        url.set_username(&db.username).ok()?;
    }
    if !db.password.is_empty() {
        url.set_password(Some(&db.password)).ok()?;
    }
    Some(url.to_string())
}

/// `blog_post`, `blog-post` and `BlogPost` all become `BlogPost`. Letters after
/// the first of each word keep their case, so names already in PascalCase or
/// camelCase are not flattened.
pub fn to_pascal_case(s: &str) -> String {
    s.split(['_', '-', ' '])
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().to_string() + chars.as_str(),
            }
        })
        .collect()
}

pub fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                result.push('_');
            }
            result.push(c.to_lowercase().next().unwrap());
        } else {
            result.push(c);
        }
    }
    result.replace('-', "_")
}

pub fn to_kebab_case(s: &str) -> String {
    to_snake_case(s).replace('_', "-")
}

pub fn to_plural(s: &str) -> String {
    if s.ends_with("ss")
        || s.ends_with('x')
        || s.ends_with('z')
        || s.ends_with("ch")
        || s.ends_with("sh")
    {
        format!("{}es", s)
    } else if s.ends_with('s') {
        // Already looks plural ("posts", "users") — leave it alone rather than
        // risk "postses". This misses truly-singular words that end in "s"
        // ("bus"), but those are rare for resource/table names and getting an
        // already-plural name wrong is the far more common failure.
        s.to_string()
    } else if let Some(stripped) = s.strip_suffix('y') {
        format!("{}ies", stripped)
    } else {
        format!("{}s", s)
    }
}

pub fn to_table_name(s: &str) -> String {
    to_plural(&to_snake_case(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pascal_case_keeps_inner_capitals() {
        assert_eq!(to_pascal_case("SendShipmentEmail"), "SendShipmentEmail");
        assert_eq!(to_pascal_case("blogPost"), "BlogPost");
        assert_eq!(to_pascal_case("blog_post"), "BlogPost");
        assert_eq!(to_pascal_case("blog-post"), "BlogPost");
        assert_eq!(to_pascal_case("post"), "Post");
    }

    #[test]
    fn snake_case_and_table_name() {
        assert_eq!(to_snake_case("OrderShipped"), "order_shipped");
        assert_eq!(to_snake_case("order_shipped"), "order_shipped");
        assert_eq!(to_table_name("BlogPost"), "blog_posts");
        assert_eq!(to_table_name("Category"), "categories");
    }
}
