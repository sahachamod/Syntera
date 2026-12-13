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

/// A chainable set of validation rules, built with [`validate`]. Each rule
/// method (`required`, `email`, `min_length`, ...) checks one field and, on
/// failure, appends a message to that field's error list — it never
/// short-circuits, so a single field can accumulate several messages. Finish
/// with [`RuleValidator::validate`] to get `Ok(())` or a [`SyntaraError::Validation`].
///
/// Note: length/range/format rules (`min_length`, `max_length`, `email`, `in_list`,
/// `matches`) skip empty values rather than flagging them — pair them with
/// `required` to also enforce presence.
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
            self.errors
                .add(field, format!("{field} must be at least {min} characters"));
        }
        self
    }

    pub fn max_length(mut self, field: &str, value: &str, max: usize) -> Self {
        if value.len() > max {
            self.errors
                .add(field, format!("{field} must be at most {max} characters"));
        }
        self
    }

    pub fn matches(
        mut self,
        field: &str,
        value: &str,
        pattern: &regex::Regex,
        message: &str,
    ) -> Self {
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
    !(domain_parts.len() != 2 || domain_parts[0].is_empty() || domain_parts[1].is_empty())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_flags_empty_or_whitespace_only() {
        assert!(validate().required("name", "").validate().is_err());
        assert!(validate().required("name", "   ").validate().is_err());
        assert!(validate().required("name", "Ada").validate().is_ok());
    }

    #[test]
    fn email_accepts_valid_addresses() {
        for addr in ["a@b.com", "first.last@sub.example.co", "x@y.io"] {
            assert!(
                validate().email("email", addr).validate().is_ok(),
                "{addr} should be valid"
            );
        }
    }

    #[test]
    fn email_rejects_invalid_addresses() {
        for addr in ["not-an-email", "a@b", "@b.com", "a@", "a@b.", "a@.com"] {
            assert!(
                validate().email("email", addr).validate().is_err(),
                "{addr} should be invalid"
            );
        }
    }

    #[test]
    fn email_allows_empty_value_unless_required() {
        // `email` only validates format, not presence; combine with `required` for that.
        assert!(validate().email("email", "").validate().is_ok());
    }

    #[test]
    fn min_and_max_length() {
        assert!(validate().min_length("pw", "abc", 5).validate().is_err());
        assert!(validate().min_length("pw", "abcde", 5).validate().is_ok());
        assert!(validate().max_length("pw", "abcdef", 5).validate().is_err());
        assert!(validate().max_length("pw", "abcde", 5).validate().is_ok());
    }

    #[test]
    fn in_list_checks_membership() {
        let allowed = ["admin", "user"];
        assert!(validate()
            .in_list("role", "admin", &allowed)
            .validate()
            .is_ok());
        assert!(validate()
            .in_list("role", "guest", &allowed)
            .validate()
            .is_err());
        assert!(validate().in_list("role", "", &allowed).validate().is_ok());
    }

    #[test]
    fn confirmed_requires_exact_match() {
        assert!(validate()
            .confirmed("pw", "secret", "secret")
            .validate()
            .is_ok());
        assert!(validate()
            .confirmed("pw", "secret", "other")
            .validate()
            .is_err());
    }

    #[test]
    fn min_and_max_value() {
        assert!(validate().min_value("age", 17.0, 18.0).validate().is_err());
        assert!(validate().min_value("age", 18.0, 18.0).validate().is_ok());
        assert!(validate()
            .max_value("age", 151.0, 150.0)
            .validate()
            .is_err());
        assert!(validate().max_value("age", 150.0, 150.0).validate().is_ok());
    }

    #[test]
    fn custom_rule_adds_message_when_check_fails() {
        assert!(validate()
            .custom("field", false, "must be true")
            .validate()
            .is_err());
        assert!(validate()
            .custom("field", true, "must be true")
            .validate()
            .is_ok());
    }

    #[test]
    fn chained_rules_collect_errors_per_field() {
        // min_length/max_length intentionally skip empty values (that's `required`'s job),
        // so use a non-empty value that fails two independent rules at once.
        let errors = validate()
            .min_length("name", "ab", 5)
            .in_list("name", "ab", &["alice", "bob"])
            .email("email", "bad")
            .errors();
        assert!(!errors.is_empty());
        assert_eq!(errors.errors.get("name").unwrap().len(), 2);
        assert_eq!(errors.errors.get("email").unwrap().len(), 1);
    }

    #[test]
    fn sanitizer_trim_strips_surrounding_whitespace() {
        assert_eq!(Sanitizer::trim("  hi  "), "hi");
    }

    #[test]
    fn sanitizer_strip_html_removes_tags_but_keeps_text() {
        assert_eq!(
            Sanitizer::strip_html("<b>bold</b> and <i>italic</i>"),
            "bold and italic"
        );
    }

    #[test]
    fn sanitizer_escape_html_escapes_special_characters() {
        assert_eq!(
            Sanitizer::escape_html("<script>alert('x')</script>&"),
            "&lt;script&gt;alert(&#x27;x&#x27;)&lt;/script&gt;&amp;"
        );
    }

    #[test]
    fn sanitizer_normalize_whitespace_collapses_runs() {
        assert_eq!(Sanitizer::normalize_whitespace("a   b\t\nc"), "a b c");
    }

    #[test]
    fn sanitizer_truncate_respects_max_len() {
        assert_eq!(Sanitizer::truncate("hello", 10), "hello");
        assert_eq!(Sanitizer::truncate("hello world", 5), "hello...");
    }

    #[test]
    fn sanitizer_slug_produces_url_safe_string() {
        assert_eq!(Sanitizer::slug("Hello, World!"), "hello-world");
        assert_eq!(Sanitizer::slug("  multiple   spaces  "), "multiple-spaces");
    }
}
