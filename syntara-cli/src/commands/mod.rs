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
