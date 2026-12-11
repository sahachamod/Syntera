use crate::error::SyntaraError;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct ValidationErrors {
    pub errors: HashMap<String, Vec<String>>,
}

impl ValidationErrors {
    pub fn new() -> Self {
        Self {
            errors: HashMap::new(),
        }
    }

    pub fn add(&mut self, field: &str, message: impl Into<String>) {
        self.errors
            .entry(field.into())
            .or_default()
            .push(message.into());
    }

    pub fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn into_syntara_error(self) -> SyntaraError {
        SyntaraError::Validation {
            message: "Validation failed".into(),
            fields: self.errors,
        }
    }

    pub fn check(self) -> Result<(), SyntaraError> {
        if self.is_empty() {
            Ok(())
        } else {
            Err(self.into_syntara_error())
        }
    }
}

impl Default for ValidationErrors {
    fn default() -> Self {
        Self::new()
    }
}

pub struct RuleValidator {
    errors: ValidationErrors,
}

impl RuleValidator {
    pub fn new() -> Self {
        Self {
            errors: ValidationErrors::new(),
        }
    }

    pub fn required(mut self, field: &str, value: &str) -> Self {
        if value.trim().is_empty() {
            self.errors.add(field, format!("{field} is required"));
        }
        self
    }

    pub fn email(mut self, field: &str, value: &str) -> Self {
        if !value.is_empty() && !is_valid_email(value) {
            self.errors
                .add(field, format!("{field} must be a valid email address"));
        }
        self
    }

    pub fn min_length(mut self, field: &str, value: &str, min: usize) -> Self {
        if !value.is_empty() && value.len() < min {
            self.errors.add(
                field,
                format!("{field} must be at least {min} characters"),
            );
        }
        self
    }

    pub fn max_length(mut self, field: &str, value: &str, max: usize) -> Self {
        if value.len() > max {
            self.errors.add(
                field,
                format!("{field} must be at most {max} characters"),
            );
        }
        self
    }

    pub fn matches(mut self, field: &str, value: &str, pattern: &regex::Regex, message: &str) -> Self {
        if !value.is_empty() && !pattern.is_match(value) {
            self.errors.add(field, message);
        }
        self
    }

    pub fn in_list(mut self, field: &str, value: &str, allowed: &[&str]) -> Self {
        if !value.is_empty() && !allowed.contains(&value) {
            self.errors.add(
                field,
                format!("{field} must be one of: {}", allowed.join(", ")),
            );
        }
        self
    }

    pub fn confirmed(mut self, field: &str, value: &str, confirmation: &str) -> Self {
        if value != confirmation {
            self.errors
                .add(field, format!("{field} confirmation does not match"));
        }
        self
    }

    pub fn min_value(mut self, field: &str, value: f64, min: f64) -> Self {
        if value < min {
            self.errors
                .add(field, format!("{field} must be at least {min}"));
        }
        self
    }

    pub fn max_value(mut self, field: &str, value: f64, max: f64) -> Self {
        if value > max {
            self.errors
                .add(field, format!("{field} must be at most {max}"));
        }
        self
    }

    pub fn custom(mut self, field: &str, check: bool, message: impl Into<String>) -> Self {
        if !check {
            self.errors.add(field, message);
        }
        self
    }

    pub fn validate(self) -> Result<(), SyntaraError> {
        self.errors.check()
    }

    pub fn errors(self) -> ValidationErrors {
        self.errors
    }
}

impl Default for RuleValidator {
    fn default() -> Self {
        Self::new()
    }
}

fn is_valid_email(email: &str) -> bool {
    let parts: Vec<&str> = email.splitn(2, '@').collect();
    if parts.len() != 2 {
        return false;
    }
    let (local, domain) = (parts[0], parts[1]);
    if local.is_empty() || domain.is_empty() {
        return false;
    }
    if !domain.contains('.') {
        return false;
    }
    let domain_parts: Vec<&str> = domain.rsplitn(2, '.').collect();
    if domain_parts.len() != 2 || domain_parts[0].is_empty() || domain_parts[1].is_empty() {
        return false;
    }
    true
}

pub struct Sanitizer;

impl Sanitizer {
    pub fn trim(input: &str) -> String {
        input.trim().to_string()
    }

    pub fn strip_html(input: &str) -> String {
        let mut result = String::with_capacity(input.len());
        let mut in_tag = false;
        for ch in input.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => result.push(ch),
                _ => {}
            }
        }
        result
    }

    pub fn escape_html(input: &str) -> String {
        input
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&#x27;")
    }

    pub fn normalize_whitespace(input: &str) -> String {
        input.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    pub fn truncate(input: &str, max_len: usize) -> String {
        if input.len() <= max_len {
            input.to_string()
        } else {
            let mut truncated: String = input.chars().take(max_len).collect();
            truncated.push_str("...");
            truncated
        }
    }

    pub fn slug(input: &str) -> String {
        input
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    }
}

pub fn validate() -> RuleValidator {
    RuleValidator::new()
}
