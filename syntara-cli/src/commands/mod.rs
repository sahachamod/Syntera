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

use std::path::Path;

pub fn ensure_syntara_project() -> anyhow::Result<()> {
    if !Path::new("syntara.toml").exists() {
        anyhow::bail!("Not a Syntara project. Run 'syntara new <name>' or 'syntara init' first.");
    }
    Ok(())
}

pub fn to_pascal_case(s: &str) -> String {
    s.split(['_', '-', ' '])
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().to_string() + &chars.as_str().to_lowercase(),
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
    if s.ends_with('s') {
        format!("{}es", s)
    } else if let Some(stripped) = s.strip_suffix('y') {
        format!("{}ies", stripped)
    } else {
        format!("{}s", s)
    }
}

pub fn to_table_name(s: &str) -> String {
    to_plural(&to_snake_case(s))
}
