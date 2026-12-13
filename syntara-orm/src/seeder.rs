use async_trait::async_trait;
use rand::Rng;

use crate::connection::ConnectionPool;
use crate::query::Value;
use crate::OrmResult;

#[async_trait]
pub trait Seeder: Send + Sync {
    fn name(&self) -> &str;
    async fn run(&self, pool: &ConnectionPool) -> OrmResult<()>;
}

pub struct SeederRunner {
    pool: ConnectionPool,
    seeders: Vec<Box<dyn Seeder>>,
}

impl SeederRunner {
    pub fn new(pool: ConnectionPool) -> Self {
        Self {
            pool,
            seeders: Vec::new(),
        }
    }

    pub fn add_seeder(mut self, seeder: Box<dyn Seeder>) -> Self {
        self.seeders.push(seeder);
        self
    }

    pub fn add_many(mut self, seeders: Vec<Box<dyn Seeder>>) -> Self {
        self.seeders.extend(seeders);
        self
    }

    pub async fn run_all(&self) -> OrmResult<Vec<String>> {
        let mut executed = Vec::new();
        for seeder in &self.seeders {
            tracing::info!("Running seeder: {}", seeder.name());
            seeder.run(&self.pool).await?;
            executed.push(seeder.name().to_string());
        }
        Ok(executed)
    }

    pub async fn run_specific(&self, name: &str) -> OrmResult<bool> {
        for seeder in &self.seeders {
            if seeder.name() == name {
                tracing::info!("Running seeder: {}", seeder.name());
                seeder.run(&self.pool).await?;
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// Builds fake records for a table by declaring a generator per field (sequential,
/// random, static, closure, UUID, email, timestamp, boolean, or one-of), then
/// producing `count` rows with [`Factory::generate`]. Each row is a `Vec` of
/// `(column_name, Value)` pairs in the order fields were declared, ready to feed
/// into [`crate::query::QueryBuilder::insert`].
pub struct Factory {
    table: String,
    count: usize,
    fields: Vec<(String, FieldGenerator)>,
}

enum FieldGenerator {
    Sequential(i64),
    RandomInt(i64, i64),
    RandomFloat(f64, f64),
    RandomString(usize),
    Static(Value),
    Closure(Box<dyn Fn(usize) -> Value + Send + Sync>),
    Uuid,
    Email(String),
    Timestamp,
    Bool,
    OneOf(Vec<Value>),
}

impl Factory {
    pub fn new(table: &str) -> Self {
        Self {
            table: table.to_string(),
            count: 1,
            fields: Vec::new(),
        }
    }

    pub fn count(mut self, n: usize) -> Self {
        self.count = n;
        self
    }

    pub fn field_sequential(mut self, name: &str, start: i64) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::Sequential(start)));
        self
    }

    pub fn field_random_int(mut self, name: &str, min: i64, max: i64) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::RandomInt(min, max)));
        self
    }

    pub fn field_random_float(mut self, name: &str, min: f64, max: f64) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::RandomFloat(min, max)));
        self
    }

    pub fn field_random_string(mut self, name: &str, len: usize) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::RandomString(len)));
        self
    }

    pub fn field_static(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::Static(value.into())));
        self
    }

    pub fn field_closure(
        mut self,
        name: &str,
        f: impl Fn(usize) -> Value + Send + Sync + 'static,
    ) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::Closure(Box::new(f))));
        self
    }

    pub fn field_uuid(mut self, name: &str) -> Self {
        self.fields.push((name.to_string(), FieldGenerator::Uuid));
        self
    }

    pub fn field_email(mut self, name: &str, domain: &str) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::Email(domain.to_string())));
        self
    }

    pub fn field_timestamp(mut self, name: &str) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::Timestamp));
        self
    }

    pub fn field_bool(mut self, name: &str) -> Self {
        self.fields.push((name.to_string(), FieldGenerator::Bool));
        self
    }

    pub fn field_one_of(mut self, name: &str, values: Vec<Value>) -> Self {
        self.fields
            .push((name.to_string(), FieldGenerator::OneOf(values)));
        self
    }

    pub fn generate(&self) -> Vec<Vec<(String, Value)>> {
        let mut rng = rand::thread_rng();
        let mut records = Vec::with_capacity(self.count);

        for i in 0..self.count {
            let mut record = Vec::new();
            for (name, gen) in &self.fields {
                let value = match gen {
                    FieldGenerator::Sequential(start) => Value::Int(start + i as i64),
                    FieldGenerator::RandomInt(min, max) => Value::Int(rng.gen_range(*min..=*max)),
                    FieldGenerator::RandomFloat(min, max) => {
                        Value::Float(rng.gen_range(*min..=*max))
                    }
                    FieldGenerator::RandomString(len) => {
                        let s: String = (0..*len)
                            .map(|_| {
                                let idx = rng.gen_range(0..36);
                                if idx < 26 {
                                    (b'a' + idx) as char
                                } else {
                                    (b'0' + idx - 26) as char
                                }
                            })
                            .collect();
                        Value::String(s)
                    }
                    FieldGenerator::Static(val) => val.clone(),
                    FieldGenerator::Closure(f) => f(i),
                    FieldGenerator::Uuid => Value::String(uuid::Uuid::new_v4().to_string()),
                    FieldGenerator::Email(domain) => {
                        let user: String = (0..8)
                            .map(|_| (b'a' + rng.gen_range(0..26)) as char)
                            .collect();
                        Value::String(format!("{user}@{domain}"))
                    }
                    FieldGenerator::Timestamp => Value::String(chrono::Utc::now().to_rfc3339()),
                    FieldGenerator::Bool => Value::Bool(rng.gen_bool(0.5)),
                    FieldGenerator::OneOf(vals) => {
                        if vals.is_empty() {
                            Value::Null
                        } else {
                            vals[rng.gen_range(0..vals.len())].clone()
                        }
                    }
                };
                record.push((name.clone(), value));
            }
            records.push(record);
        }

        records
    }

    pub fn table_name(&self) -> &str {
        &self.table
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_name_is_preserved() {
        assert_eq!(Factory::new("users").table_name(), "users");
    }

    #[test]
    fn generate_produces_requested_record_count() {
        let records = Factory::new("users").count(5).field_uuid("id").generate();
        assert_eq!(records.len(), 5);
    }

    #[test]
    fn default_count_is_one_record() {
        assert_eq!(
            Factory::new("users").field_bool("active").generate().len(),
            1
        );
    }

    #[test]
    fn sequential_field_increments_from_start() {
        let records = Factory::new("users")
            .count(3)
            .field_sequential("n", 10)
            .generate();
        let values: Vec<i64> = records
            .iter()
            .map(|r| match &r[0].1 {
                Value::Int(i) => *i,
                _ => panic!("expected Int"),
            })
            .collect();
        assert_eq!(values, vec![10, 11, 12]);
    }

    #[test]
    fn random_int_stays_within_bounds() {
        let records = Factory::new("users")
            .count(50)
            .field_random_int("n", 5, 10)
            .generate();
        for r in &records {
            match &r[0].1 {
                Value::Int(i) => assert!((5..=10).contains(i)),
                _ => panic!("expected Int"),
            }
        }
    }

    #[test]
    fn random_float_stays_within_bounds() {
        let records = Factory::new("users")
            .count(50)
            .field_random_float("n", 0.0, 1.0)
            .generate();
        for r in &records {
            match &r[0].1 {
                Value::Float(f) => assert!((0.0..=1.0).contains(f)),
                _ => panic!("expected Float"),
            }
        }
    }

    #[test]
    fn random_string_has_requested_length_and_is_alphanumeric() {
        let records = Factory::new("users")
            .count(1)
            .field_random_string("token", 12)
            .generate();
        match &records[0][0].1 {
            Value::String(s) => {
                assert_eq!(s.len(), 12);
                assert!(s.chars().all(|c| c.is_ascii_alphanumeric()));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn static_field_repeats_same_value() {
        let records = Factory::new("users")
            .count(3)
            .field_static("role", "admin")
            .generate();
        for r in &records {
            assert!(matches!(&r[0].1, Value::String(s) if s == "admin"));
        }
    }

    #[test]
    fn closure_field_receives_row_index() {
        let records = Factory::new("users")
            .count(3)
            .field_closure("n", |i| Value::Int(i as i64 * 2))
            .generate();
        let values: Vec<i64> = records
            .iter()
            .map(|r| match &r[0].1 {
                Value::Int(i) => *i,
                _ => panic!("expected Int"),
            })
            .collect();
        assert_eq!(values, vec![0, 2, 4]);
    }

    #[test]
    fn email_field_uses_given_domain() {
        let records = Factory::new("users")
            .count(1)
            .field_email("email", "example.com")
            .generate();
        match &records[0][0].1 {
            Value::String(s) => assert!(s.ends_with("@example.com")),
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn one_of_picks_from_provided_values_and_empty_list_yields_null() {
        let allowed = vec![Value::String("a".into()), Value::String("b".into())];
        let records = Factory::new("users")
            .count(10)
            .field_one_of("choice", allowed)
            .generate();
        for r in &records {
            match &r[0].1 {
                Value::String(s) => assert!(s == "a" || s == "b"),
                _ => panic!("expected String"),
            }
        }

        let empty = Factory::new("users")
            .count(1)
            .field_one_of("choice", vec![])
            .generate();
        assert!(matches!(empty[0][0].1, Value::Null));
    }

    #[test]
    fn multiple_fields_generate_in_declared_order() {
        let records = Factory::new("users")
            .count(1)
            .field_sequential("id", 1)
            .field_static("name", "Ada")
            .generate();
        assert_eq!(records[0][0].0, "id");
        assert_eq!(records[0][1].0, "name");
    }
}
