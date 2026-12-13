use serde::{Deserialize, Serialize};

use crate::{DatabaseType, OrmError, OrmResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResult<T> {
    pub data: Vec<T>,
    pub total: u64,
    pub page: u64,
    pub per_page: u64,
    pub total_pages: u64,
    pub has_next: bool,
    pub has_prev: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderDirection {
    Asc,
    Desc,
}

impl std::fmt::Display for OrderDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Asc => write!(f, "ASC"),
            Self::Desc => write!(f, "DESC"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Operator {
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    Like,
    NotLike,
    ILike,
    IsNull,
    IsNotNull,
}

impl std::fmt::Display for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Eq => write!(f, "="),
            Self::Ne => write!(f, "!="),
            Self::Lt => write!(f, "<"),
            Self::Gt => write!(f, ">"),
            Self::Le => write!(f, "<="),
            Self::Ge => write!(f, ">="),
            Self::Like => write!(f, "LIKE"),
            Self::NotLike => write!(f, "NOT LIKE"),
            Self::ILike => write!(f, "ILIKE"),
            Self::IsNull => write!(f, "IS NULL"),
            Self::IsNotNull => write!(f, "IS NOT NULL"),
        }
    }
}

impl Operator {
    pub fn parse(s: &str) -> OrmResult<Self> {
        match s {
            "=" | "==" => Ok(Self::Eq),
            "!=" | "<>" => Ok(Self::Ne),
            "<" => Ok(Self::Lt),
            ">" => Ok(Self::Gt),
            "<=" => Ok(Self::Le),
            ">=" => Ok(Self::Ge),
            "LIKE" | "like" => Ok(Self::Like),
            "NOT LIKE" | "not like" => Ok(Self::NotLike),
            "ILIKE" | "ilike" => Ok(Self::ILike),
            "IS NULL" | "is null" => Ok(Self::IsNull),
            "IS NOT NULL" | "is not null" => Ok(Self::IsNotNull),
            _ => Err(OrmError::QueryFailed(format!("Unknown operator: {s}"))),
        }
    }
}

/// A value bound to a query placeholder.
///
/// `Uuid` and `DateTime` are bound with their native database types where the
/// backend has them (Postgres `UUID` / `TIMESTAMPTZ`), and as text on MySQL
/// and SQLite (matching the `CHAR(36)` / `TEXT` columns [`crate::Schema`]
/// creates there). Postgres does not implicitly convert a text parameter to
/// `UUID` or `TIMESTAMPTZ`, so values for those columns must use these
/// variants rather than `String`.
#[derive(Debug, Clone)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Bytes(Vec<u8>),
    Json(serde_json::Value),
    Uuid(uuid::Uuid),
    DateTime(chrono::DateTime<chrono::Utc>),
}

impl Value {
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Null => write!(f, "NULL"),
            Self::Bool(b) => write!(f, "{b}"),
            Self::Int(i) => write!(f, "{i}"),
            Self::Float(fl) => write!(f, "{fl}"),
            Self::String(s) => write!(f, "'{s}'"),
            Self::Bytes(b) => write!(f, "<bytes:{}>", b.len()),
            Self::Json(j) => write!(f, "{j}"),
            Self::Uuid(u) => write!(f, "'{u}'"),
            Self::DateTime(dt) => write!(f, "'{}'", dt.to_rfc3339()),
        }
    }
}

impl From<uuid::Uuid> for Value {
    fn from(u: uuid::Uuid) -> Self {
        Self::Uuid(u)
    }
}

impl From<chrono::DateTime<chrono::Utc>> for Value {
    fn from(dt: chrono::DateTime<chrono::Utc>) -> Self {
        Self::DateTime(dt)
    }
}

impl<T: Into<Value>> From<Option<T>> for Value {
    fn from(v: Option<T>) -> Self {
        v.map(Into::into).unwrap_or(Self::Null)
    }
}

impl From<&str> for Value {
    fn from(s: &str) -> Self {
        Self::String(s.to_string())
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        Self::String(s)
    }
}

impl From<i64> for Value {
    fn from(i: i64) -> Self {
        Self::Int(i)
    }
}

impl From<i32> for Value {
    fn from(i: i32) -> Self {
        Self::Int(i as i64)
    }
}

impl From<f64> for Value {
    fn from(f: f64) -> Self {
        Self::Float(f)
    }
}

impl From<bool> for Value {
    fn from(b: bool) -> Self {
        Self::Bool(b)
    }
}

impl From<serde_json::Value> for Value {
    fn from(j: serde_json::Value) -> Self {
        Self::Json(j)
    }
}

#[derive(Debug, Clone)]
struct WhereClause {
    column: String,
    operator: Operator,
    value: Value,
}

#[derive(Debug, Clone)]
struct WhereInClause {
    column: String,
    values: Vec<Value>,
    negated: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum JoinKind {
    Inner,
    Left,
    Right,
}

#[derive(Debug, Clone)]
struct JoinClause {
    kind: JoinKind,
    table: String,
    on_column: String,
    eq_column: String,
}

#[derive(Debug, Clone)]
struct OrderByClause {
    column: String,
    direction: OrderDirection,
}

#[derive(Debug, Clone)]
enum QueryKind {
    Select,
    Insert,
    Update,
    Delete,
    Raw(String),
}

/// A fluent, database-aware SQL query builder.
///
/// Build a query by chaining methods (`table`, `where_eq`, `join`, `limit`, ...),
/// then call [`QueryBuilder::build_sql`] to get `(sql, bindings)` ready to pass to
/// a driver. Call [`QueryBuilder::for_database`] first if targeting anything
/// other than Postgres (the default), since placeholder syntax (`$1` vs `?`) and
/// `RETURNING` support differ by backend.
///
/// Values are always bound as parameters, but table and column names (and the
/// strings passed to `select_raw`, `having`, `join`, `order_by`, `group_by`)
/// are written into the SQL as given. Never pass request input to those.
///
/// A [`Value::Null`] is written as a `NULL` literal rather than bound, so it
/// works for columns of any type: `where_eq(col, Value::Null)` renders
/// `col IS NULL`, `where_not(col, Value::Null)` renders `col IS NOT NULL`, and
/// a `NULL` in `insert`/`update` data renders as `NULL`.
#[derive(Debug, Clone)]
pub struct QueryBuilder {
    kind: QueryKind,
    table_name: String,
    select_columns: Vec<String>,
    wheres: Vec<WhereClause>,
    where_ins: Vec<WhereInClause>,
    joins: Vec<JoinClause>,
    order_bys: Vec<OrderByClause>,
    group_bys: Vec<String>,
    having_clause: Option<String>,
    limit_val: Option<u64>,
    offset_val: Option<u64>,
    insert_data: Vec<(String, Value)>,
    update_data: Vec<(String, Value)>,
    raw_bindings: Vec<Value>,
    distinct: bool,
    db_type: DatabaseType,
    /// The first invalid input given to the builder (e.g. an unknown
    /// operator), reported by [`QueryBuilder::try_build_sql`].
    error: Option<String>,
}

impl QueryBuilder {
    pub fn new() -> Self {
        Self {
            kind: QueryKind::Select,
            table_name: String::new(),
            select_columns: Vec::new(),
            wheres: Vec::new(),
            where_ins: Vec::new(),
            joins: Vec::new(),
            order_bys: Vec::new(),
            group_bys: Vec::new(),
            having_clause: None,
            limit_val: None,
            offset_val: None,
            insert_data: Vec::new(),
            update_data: Vec::new(),
            raw_bindings: Vec::new(),
            distinct: false,
            db_type: DatabaseType::Postgres,
            error: None,
        }
    }

    pub fn for_database(mut self, db_type: DatabaseType) -> Self {
        self.db_type = db_type;
        self
    }

    pub fn table(mut self, name: &str) -> Self {
        self.table_name = name.to_string();
        self
    }

    pub fn select(mut self, columns: &[&str]) -> Self {
        self.select_columns = columns.iter().map(|c| c.to_string()).collect();
        self
    }

    pub fn select_raw(mut self, expr: &str) -> Self {
        self.select_columns.push(expr.to_string());
        self
    }

    pub fn distinct(mut self) -> Self {
        self.distinct = true;
        self
    }

    /// Adds `column <op> value`. `op` must be one of the operators
    /// [`Operator::parse`] accepts; anything else is recorded as an error, so
    /// [`QueryBuilder::try_build_sql`] returns `Err` and
    /// [`QueryBuilder::build_sql`] panics, instead of the query silently
    /// running with a different operator.
    pub fn where_clause(mut self, column: &str, op: &str, value: impl Into<Value>) -> Self {
        match Operator::parse(op) {
            Ok(operator) => self.wheres.push(WhereClause {
                column: column.to_string(),
                operator,
                value: value.into(),
            }),
            Err(_) => {
                if self.error.is_none() {
                    self.error = Some(format!(
                        "Unknown operator: {op} (in where clause on column `{column}`)"
                    ));
                }
            }
        }
        self
    }

    /// Adds `column <operator> value` with an already-parsed [`Operator`].
    pub fn where_op(mut self, column: &str, operator: Operator, value: impl Into<Value>) -> Self {
        self.wheres.push(WhereClause {
            column: column.to_string(),
            operator,
            value: value.into(),
        });
        self
    }

    pub fn where_eq(self, column: &str, value: impl Into<Value>) -> Self {
        self.where_clause(column, "=", value)
    }

    pub fn where_not(self, column: &str, value: impl Into<Value>) -> Self {
        self.where_clause(column, "!=", value)
    }

    pub fn where_null(mut self, column: &str) -> Self {
        self.wheres.push(WhereClause {
            column: column.to_string(),
            operator: Operator::IsNull,
            value: Value::Null,
        });
        self
    }

    pub fn where_not_null(mut self, column: &str) -> Self {
        self.wheres.push(WhereClause {
            column: column.to_string(),
            operator: Operator::IsNotNull,
            value: Value::Null,
        });
        self
    }

    pub fn where_in(mut self, column: &str, values: Vec<Value>) -> Self {
        self.where_ins.push(WhereInClause {
            column: column.to_string(),
            values,
            negated: false,
        });
        self
    }

    pub fn where_not_in(mut self, column: &str, values: Vec<Value>) -> Self {
        self.where_ins.push(WhereInClause {
            column: column.to_string(),
            values,
            negated: true,
        });
        self
    }

    pub fn join(mut self, table: &str, on_col: &str, eq_col: &str) -> Self {
        self.joins.push(JoinClause {
            kind: JoinKind::Inner,
            table: table.to_string(),
            on_column: on_col.to_string(),
            eq_column: eq_col.to_string(),
        });
        self
    }

    pub fn left_join(mut self, table: &str, on_col: &str, eq_col: &str) -> Self {
        self.joins.push(JoinClause {
            kind: JoinKind::Left,
            table: table.to_string(),
            on_column: on_col.to_string(),
            eq_column: eq_col.to_string(),
        });
        self
    }

    pub fn right_join(mut self, table: &str, on_col: &str, eq_col: &str) -> Self {
        self.joins.push(JoinClause {
            kind: JoinKind::Right,
            table: table.to_string(),
            on_column: on_col.to_string(),
            eq_column: eq_col.to_string(),
        });
        self
    }

    pub fn order_by(mut self, column: &str, direction: OrderDirection) -> Self {
        self.order_bys.push(OrderByClause {
            column: column.to_string(),
            direction,
        });
        self
    }

    pub fn order_asc(self, column: &str) -> Self {
        self.order_by(column, OrderDirection::Asc)
    }

    pub fn order_desc(self, column: &str) -> Self {
        self.order_by(column, OrderDirection::Desc)
    }

    pub fn group_by(mut self, column: &str) -> Self {
        self.group_bys.push(column.to_string());
        self
    }

    pub fn having(mut self, condition: &str) -> Self {
        self.having_clause = Some(condition.to_string());
        self
    }

    pub fn limit(mut self, n: u64) -> Self {
        self.limit_val = Some(n);
        self
    }

    pub fn offset(mut self, n: u64) -> Self {
        self.offset_val = Some(n);
        self
    }

    pub fn paginate(mut self, page: u64, per_page: u64) -> Self {
        let page = page.max(1);
        self.limit_val = Some(per_page);
        self.offset_val = Some((page - 1) * per_page);
        self
    }

    pub fn insert(mut self, data: Vec<(String, Value)>) -> Self {
        self.kind = QueryKind::Insert;
        self.insert_data = data;
        self
    }

    pub fn insert_map(mut self, data: Vec<(&str, impl Into<Value>)>) -> Self {
        self.kind = QueryKind::Insert;
        self.insert_data = data
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.into()))
            .collect();
        self
    }

    pub fn update(mut self, data: Vec<(String, Value)>) -> Self {
        self.kind = QueryKind::Update;
        self.update_data = data;
        self
    }

    pub fn update_map(mut self, data: Vec<(&str, impl Into<Value>)>) -> Self {
        self.kind = QueryKind::Update;
        self.update_data = data
            .into_iter()
            .map(|(k, v)| (k.to_string(), v.into()))
            .collect();
        self
    }

    pub fn delete(mut self) -> Self {
        self.kind = QueryKind::Delete;
        self
    }

    pub fn raw(mut self, sql: &str, bindings: Vec<Value>) -> Self {
        self.kind = QueryKind::Raw(sql.to_string());
        self.raw_bindings = bindings;
        self
    }

    fn placeholder(&self, index: usize) -> String {
        match self.db_type {
            DatabaseType::Postgres => format!("${}", index + 1),
            DatabaseType::MySQL | DatabaseType::SQLite => "?".to_string(),
            _ => format!("${}", index + 1),
        }
    }

    /// Renders this query to `(sql, bindings)` for whichever operation was last
    /// set (`select` by default, or `insert`/`update`/`delete`/`raw`), or
    /// returns the first invalid input the builder was given (such as an
    /// unknown operator passed to [`QueryBuilder::where_clause`]).
    pub fn try_build_sql(&self) -> OrmResult<(String, Vec<Value>)> {
        self.check()?;
        Ok(match &self.kind {
            QueryKind::Select => self.build_select(),
            QueryKind::Insert => self.build_insert(),
            QueryKind::Update => self.build_update(),
            QueryKind::Delete => self.build_delete(),
            QueryKind::Raw(sql) => (sql.clone(), self.raw_bindings.clone()),
        })
    }

    /// Like [`QueryBuilder::try_build_sql`], for queries built from fixed,
    /// known-valid input.
    ///
    /// # Panics
    ///
    /// If the builder was given invalid input, such as an unknown operator.
    /// Use [`QueryBuilder::try_build_sql`] when operators come from user input.
    pub fn build_sql(&self) -> (String, Vec<Value>) {
        self.try_build_sql()
            .unwrap_or_else(|e| panic!("invalid query: {e}"))
    }

    /// Renders a `SELECT COUNT(*)` for this query's table, joins and `WHERE`
    /// clauses, ignoring columns, ordering, grouping and limit/offset — useful
    /// for computing pagination totals alongside a paginated `SELECT`.
    pub fn try_build_count_sql(&self) -> OrmResult<(String, Vec<Value>)> {
        self.check()?;
        Ok(self.render_count())
    }

    /// Like [`QueryBuilder::try_build_count_sql`].
    ///
    /// # Panics
    ///
    /// If the builder was given invalid input, such as an unknown operator.
    pub fn build_count_sql(&self) -> (String, Vec<Value>) {
        self.try_build_count_sql()
            .unwrap_or_else(|e| panic!("invalid query: {e}"))
    }

    fn check(&self) -> OrmResult<()> {
        match &self.error {
            Some(e) => Err(OrmError::QueryFailed(e.clone())),
            None => Ok(()),
        }
    }

    /// Writes `value` into the SQL: a `NULL` literal for [`Value::Null`] (so it
    /// is accepted by a column of any type), otherwise the next placeholder,
    /// pushing the value onto `params`.
    fn bind(&self, value: &Value, params: &mut Vec<Value>) -> String {
        if value.is_null() {
            return "NULL".to_string();
        }
        let placeholder = self.placeholder(params.len());
        params.push(value.clone());
        placeholder
    }

    fn render_count(&self) -> (String, Vec<Value>) {
        let mut params = Vec::new();
        let mut sql = format!("SELECT COUNT(*) as count FROM {}", self.table_name);

        self.append_joins(&mut sql);
        self.append_wheres(&mut sql, &mut params);

        (sql, params)
    }

    fn build_select(&self) -> (String, Vec<Value>) {
        let mut params = Vec::new();
        let columns = if self.select_columns.is_empty() {
            "*".to_string()
        } else {
            self.select_columns.join(", ")
        };

        let distinct = if self.distinct { "DISTINCT " } else { "" };
        let mut sql = format!("SELECT {distinct}{columns} FROM {}", self.table_name);

        self.append_joins(&mut sql);
        self.append_wheres(&mut sql, &mut params);
        self.append_group_by(&mut sql);
        self.append_having(&mut sql);
        self.append_order_by(&mut sql);
        self.append_limit_offset(&mut sql);

        (sql, params)
    }

    fn build_insert(&self) -> (String, Vec<Value>) {
        let mut params = Vec::new();
        let columns: Vec<&str> = self.insert_data.iter().map(|(k, _)| k.as_str()).collect();
        let placeholders: Vec<String> = self
            .insert_data
            .iter()
            .map(|(_, v)| self.bind(v, &mut params))
            .collect();

        let returning = match self.db_type {
            DatabaseType::Postgres => " RETURNING *",
            _ => "",
        };

        let sql = format!(
            "INSERT INTO {} ({}) VALUES ({}){}",
            self.table_name,
            columns.join(", "),
            placeholders.join(", "),
            returning,
        );

        (sql, params)
    }

    fn build_update(&self) -> (String, Vec<Value>) {
        let mut params = Vec::new();
        let sets: Vec<String> = self
            .update_data
            .iter()
            .map(|(col, v)| format!("{col} = {}", self.bind(v, &mut params)))
            .collect();

        let mut sql = format!("UPDATE {} SET {}", self.table_name, sets.join(", "));
        self.append_wheres(&mut sql, &mut params);

        let returning = match self.db_type {
            DatabaseType::Postgres => " RETURNING *",
            _ => "",
        };
        sql.push_str(returning);

        (sql, params)
    }

    fn build_delete(&self) -> (String, Vec<Value>) {
        let mut params = Vec::new();
        let mut sql = format!("DELETE FROM {}", self.table_name);
        self.append_wheres(&mut sql, &mut params);
        (sql, params)
    }

    fn append_joins(&self, sql: &mut String) {
        for join in &self.joins {
            let kind = match join.kind {
                JoinKind::Inner => "JOIN",
                JoinKind::Left => "LEFT JOIN",
                JoinKind::Right => "RIGHT JOIN",
            };
            sql.push_str(&format!(
                " {kind} {} ON {} = {}",
                join.table, join.on_column, join.eq_column
            ));
        }
    }

    fn append_wheres(&self, sql: &mut String, params: &mut Vec<Value>) {
        let mut conditions = Vec::new();

        // Placeholders are numbered by how many values have actually been
        // bound so far (not by clause position), since `IS NULL` clauses and
        // `NULL` values take no placeholder.
        for w in &self.wheres {
            let condition = match (&w.operator, w.value.is_null()) {
                (Operator::IsNull | Operator::IsNotNull, _) => {
                    format!("{} {}", w.column, w.operator)
                }
                (Operator::Eq, true) => format!("{} IS NULL", w.column),
                (Operator::Ne, true) => format!("{} IS NOT NULL", w.column),
                _ => format!(
                    "{} {} {}",
                    w.column,
                    w.operator,
                    self.bind(&w.value, params)
                ),
            };
            conditions.push(condition);
        }

        for wi in &self.where_ins {
            if wi.values.is_empty() {
                if wi.negated {
                    conditions.push("1=1".to_string());
                } else {
                    conditions.push("1=0".to_string());
                }
                continue;
            }

            let placeholders: Vec<String> =
                wi.values.iter().map(|v| self.bind(v, params)).collect();

            let not = if wi.negated { "NOT " } else { "" };
            conditions.push(format!(
                "{} {not}IN ({})",
                wi.column,
                placeholders.join(", ")
            ));
        }

        if !conditions.is_empty() {
            sql.push_str(&format!(" WHERE {}", conditions.join(" AND ")));
        }
    }

    fn append_group_by(&self, sql: &mut String) {
        if !self.group_bys.is_empty() {
            sql.push_str(&format!(" GROUP BY {}", self.group_bys.join(", ")));
        }
    }

    fn append_having(&self, sql: &mut String) {
        if let Some(having) = &self.having_clause {
            sql.push_str(&format!(" HAVING {having}"));
        }
    }

    fn append_order_by(&self, sql: &mut String) {
        if !self.order_bys.is_empty() {
            let orders: Vec<String> = self
                .order_bys
                .iter()
                .map(|o| format!("{} {}", o.column, o.direction))
                .collect();
            sql.push_str(&format!(" ORDER BY {}", orders.join(", ")));
        }
    }

    fn append_limit_offset(&self, sql: &mut String) {
        if let Some(limit) = self.limit_val {
            sql.push_str(&format!(" LIMIT {limit}"));
        }
        if let Some(offset) = self.offset_val {
            sql.push_str(&format!(" OFFSET {offset}"));
        }
    }
}

impl Default for QueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operator_parse_recognizes_all_symbols_and_words() {
        assert_eq!(Operator::parse("=").unwrap(), Operator::Eq);
        assert_eq!(Operator::parse("==").unwrap(), Operator::Eq);
        assert_eq!(Operator::parse("!=").unwrap(), Operator::Ne);
        assert_eq!(Operator::parse("<>").unwrap(), Operator::Ne);
        assert_eq!(Operator::parse("<").unwrap(), Operator::Lt);
        assert_eq!(Operator::parse(">").unwrap(), Operator::Gt);
        assert_eq!(Operator::parse("<=").unwrap(), Operator::Le);
        assert_eq!(Operator::parse(">=").unwrap(), Operator::Ge);
        assert_eq!(Operator::parse("like").unwrap(), Operator::Like);
        assert_eq!(Operator::parse("not like").unwrap(), Operator::NotLike);
        assert_eq!(Operator::parse("ilike").unwrap(), Operator::ILike);
        assert_eq!(Operator::parse("is null").unwrap(), Operator::IsNull);
        assert_eq!(Operator::parse("is not null").unwrap(), Operator::IsNotNull);
    }

    #[test]
    fn operator_parse_rejects_unknown_symbol() {
        assert!(Operator::parse("~=").is_err());
    }

    #[test]
    fn operator_display_matches_sql_syntax() {
        assert_eq!(Operator::Eq.to_string(), "=");
        assert_eq!(Operator::Like.to_string(), "LIKE");
        assert_eq!(Operator::IsNotNull.to_string(), "IS NOT NULL");
    }

    #[test]
    fn value_from_conversions() {
        assert!(matches!(Value::from("s"), Value::String(s) if s == "s"));
        assert!(matches!(Value::from(String::from("s")), Value::String(s) if s == "s"));
        assert!(matches!(Value::from(1i64), Value::Int(1)));
        assert!(matches!(Value::from(1i32), Value::Int(1)));
        assert!(matches!(Value::from(1.5f64), Value::Float(f) if f == 1.5));
        assert!(matches!(Value::from(true), Value::Bool(true)));
    }

    #[test]
    fn select_basic_defaults_to_star() {
        let (sql, params) = QueryBuilder::new().table("users").build_sql();
        assert_eq!(sql, "SELECT * FROM users");
        assert!(params.is_empty());
    }

    #[test]
    fn select_specific_columns_and_distinct() {
        let (sql, _) = QueryBuilder::new()
            .table("users")
            .select(&["id", "name"])
            .distinct()
            .build_sql();
        assert_eq!(sql, "SELECT DISTINCT id, name FROM users");
    }

    #[test]
    fn where_eq_uses_postgres_placeholders_by_default() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_eq("id", 1i64)
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE id = $1");
        assert_eq!(params.len(), 1);
    }

    #[test]
    fn where_eq_uses_question_mark_for_mysql_and_sqlite() {
        for db in [DatabaseType::MySQL, DatabaseType::SQLite] {
            let (sql, _) = QueryBuilder::new()
                .for_database(db)
                .table("users")
                .where_eq("id", 1i64)
                .build_sql();
            assert_eq!(sql, "SELECT * FROM users WHERE id = ?");
        }
    }

    #[test]
    fn multiple_wheres_combine_with_and_and_increment_placeholders() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_eq("active", true)
            .where_not("role", "banned")
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE active = $1 AND role != $2");
        assert_eq!(params.len(), 2);
    }

    #[test]
    fn where_null_and_where_not_null_take_no_placeholder() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_null("deleted_at")
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE deleted_at IS NULL");
        assert!(params.is_empty());

        let (sql, _) = QueryBuilder::new()
            .table("users")
            .where_not_null("deleted_at")
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE deleted_at IS NOT NULL");
    }

    #[test]
    fn where_in_expands_placeholders_for_each_value() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_in("id", vec![Value::Int(1), Value::Int(2), Value::Int(3)])
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE id IN ($1, $2, $3)");
        assert_eq!(params.len(), 3);
    }

    #[test]
    fn where_not_in_negates() {
        let (sql, _) = QueryBuilder::new()
            .table("users")
            .where_not_in("id", vec![Value::Int(1)])
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE id NOT IN ($1)");
    }

    #[test]
    fn where_in_with_empty_values_short_circuits_without_matching_or_excluding_rows() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_in("id", vec![])
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE 1=0");
        assert!(params.is_empty());

        let (sql, _) = QueryBuilder::new()
            .table("users")
            .where_not_in("id", vec![])
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE 1=1");
    }

    #[test]
    fn where_in_placeholder_index_continues_after_prior_wheres() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_eq("active", true)
            .where_in("id", vec![Value::Int(1), Value::Int(2)])
            .build_sql();
        assert_eq!(
            sql,
            "SELECT * FROM users WHERE active = $1 AND id IN ($2, $3)"
        );
        assert_eq!(params.len(), 3);
    }

    #[test]
    fn joins_render_in_order_with_correct_keywords() {
        let (sql, _) = QueryBuilder::new()
            .table("posts")
            .join("users", "posts.user_id", "users.id")
            .left_join("comments", "comments.post_id", "posts.id")
            .right_join("tags", "tags.post_id", "posts.id")
            .build_sql();
        assert_eq!(
            sql,
            "SELECT * FROM posts JOIN users ON posts.user_id = users.id \
             LEFT JOIN comments ON comments.post_id = posts.id \
             RIGHT JOIN tags ON tags.post_id = posts.id"
        );
    }

    #[test]
    fn group_by_having_and_order_by_render_in_clause_order() {
        let (sql, _) = QueryBuilder::new()
            .table("orders")
            .select(&["customer_id"])
            .group_by("customer_id")
            .having("COUNT(*) > 1")
            .order_desc("customer_id")
            .build_sql();
        assert_eq!(
            sql,
            "SELECT customer_id FROM orders GROUP BY customer_id HAVING COUNT(*) > 1 ORDER BY customer_id DESC"
        );
    }

    #[test]
    fn order_by_multiple_columns() {
        let (sql, _) = QueryBuilder::new()
            .table("users")
            .order_asc("last_name")
            .order_by("first_name", OrderDirection::Asc)
            .build_sql();
        assert_eq!(
            sql,
            "SELECT * FROM users ORDER BY last_name ASC, first_name ASC"
        );
    }

    #[test]
    fn limit_and_offset_render_in_order() {
        let (sql, _) = QueryBuilder::new()
            .table("users")
            .limit(10)
            .offset(20)
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users LIMIT 10 OFFSET 20");
    }

    #[test]
    fn paginate_computes_offset_from_page_and_clamps_page_zero_to_one() {
        let (sql, _) = QueryBuilder::new()
            .table("users")
            .paginate(3, 10)
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users LIMIT 10 OFFSET 20");

        let (sql, _) = QueryBuilder::new()
            .table("users")
            .paginate(0, 10)
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users LIMIT 10 OFFSET 0");
    }

    #[test]
    fn insert_postgres_adds_returning_star() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .insert_map(vec![("name", "Ada"), ("email", "ada@x.com")])
            .build_sql();
        assert_eq!(
            sql,
            "INSERT INTO users (name, email) VALUES ($1, $2) RETURNING *"
        );
        assert_eq!(params.len(), 2);
    }

    #[test]
    fn insert_mysql_and_sqlite_have_no_returning_clause() {
        for db in [DatabaseType::MySQL, DatabaseType::SQLite] {
            let (sql, _) = QueryBuilder::new()
                .for_database(db)
                .table("users")
                .insert_map(vec![("name", "Ada")])
                .build_sql();
            assert_eq!(sql, "INSERT INTO users (name) VALUES (?)");
        }
    }

    #[test]
    fn update_sets_columns_and_keeps_where_clause() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_eq("id", 1i64)
            .update_map(vec![("name", "Bob")])
            .build_sql();
        assert_eq!(sql, "UPDATE users SET name = $1 WHERE id = $2 RETURNING *");
        assert_eq!(params.len(), 2);
    }

    #[test]
    fn update_placeholder_indices_do_not_collide_with_where_clause() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_eq("id", 1i64)
            .update_map(vec![("name", "Bob"), ("email", "b@x.com")])
            .build_sql();
        // SET placeholders are numbered first, WHERE placeholders continue from there.
        assert_eq!(
            sql,
            "UPDATE users SET name = $1, email = $2 WHERE id = $3 RETURNING *"
        );
        assert_eq!(params.len(), 3);
    }

    #[test]
    fn delete_keeps_where_clause() {
        let (sql, params) = QueryBuilder::new()
            .table("users")
            .where_eq("id", 1i64)
            .delete()
            .build_sql();
        assert_eq!(sql, "DELETE FROM users WHERE id = $1");
        assert_eq!(params.len(), 1);
    }

    #[test]
    fn raw_query_passes_sql_and_bindings_through_untouched() {
        let (sql, params) = QueryBuilder::new()
            .raw("SELECT * FROM users WHERE id = $1", vec![Value::Int(1)])
            .build_sql();
        assert_eq!(sql, "SELECT * FROM users WHERE id = $1");
        assert_eq!(params.len(), 1);
    }

    #[test]
    fn count_sql_includes_joins_and_wheres_but_not_order_or_limit() {
        let (sql, params) = QueryBuilder::new()
            .table("posts")
            .join("users", "posts.user_id", "users.id")
            .where_eq("posts.published", true)
            .order_desc("posts.id")
            .limit(10)
            .build_count_sql();
        assert_eq!(
            sql,
            "SELECT COUNT(*) as count FROM posts JOIN users ON posts.user_id = users.id WHERE posts.published = $1"
        );
        assert_eq!(params.len(), 1);
    }

    #[test]
    fn placeholders_after_is_null_start_at_one_on_postgres() {
        // The soft-delete scope (`deleted_at IS NULL`) followed by a filter.
        let (sql, params) = QueryBuilder::new()
            .table("posts")
            .where_null("deleted_at")
            .where_eq("title", "kept")
            .where_not_null("published_at")
            .where_eq("author_id", 7i64)
            .build_sql();
        assert_eq!(
            sql,
            "SELECT * FROM posts WHERE deleted_at IS NULL AND title = $1 \
             AND published_at IS NOT NULL AND author_id = $2"
        );
        assert_eq!(params.len(), 2);
    }

    #[test]
    fn update_with_is_null_where_numbers_placeholders_by_bound_values() {
        let (sql, params) = QueryBuilder::new()
            .table("posts")
            .where_null("deleted_at")
            .where_eq("id", 3i64)
            .update_map(vec![("title", "New")])
            .build_sql();
        assert_eq!(
            sql,
            "UPDATE posts SET title = $1 WHERE deleted_at IS NULL AND id = $2 RETURNING *"
        );
        assert_eq!(params.len(), 2);
    }

    #[test]
    fn null_values_render_as_literals_so_any_column_type_accepts_them() {
        let (sql, params) = QueryBuilder::new()
            .table("posts")
            .where_eq("id", 1i64)
            .update(vec![
                ("deleted_at".to_string(), Value::Null),
                ("title".to_string(), Value::from("t")),
            ])
            .build_sql();
        assert_eq!(
            sql,
            "UPDATE posts SET deleted_at = NULL, title = $1 WHERE id = $2 RETURNING *"
        );
        assert_eq!(params.len(), 2);

        let (sql, params) = QueryBuilder::new()
            .table("posts")
            .insert(vec![
                ("title".to_string(), Value::from("t")),
                ("deleted_at".to_string(), Value::Null),
            ])
            .build_sql();
        assert_eq!(
            sql,
            "INSERT INTO posts (title, deleted_at) VALUES ($1, NULL) RETURNING *"
        );
        assert_eq!(params.len(), 1);
    }

    #[test]
    fn where_eq_and_where_not_with_null_become_is_null_checks() {
        let (sql, params) = QueryBuilder::new()
            .table("posts")
            .where_eq("deleted_at", Value::Null)
            .where_not("published_at", None::<i64>)
            .where_eq("id", 1i64)
            .build_sql();
        assert_eq!(
            sql,
            "SELECT * FROM posts WHERE deleted_at IS NULL AND published_at IS NOT NULL AND id = $1"
        );
        assert_eq!(params.len(), 1);
    }

    #[test]
    fn unknown_operator_is_an_error_not_silently_equals() {
        let builder = QueryBuilder::new()
            .table("users")
            .where_clause("age", ">==", 5i64);
        let err = builder.try_build_sql().unwrap_err();
        assert!(err.to_string().contains("Unknown operator: >=="), "{err}");
        assert!(err.to_string().contains("age"), "{err}");
        assert!(builder.try_build_count_sql().is_err());
    }

    #[test]
    #[should_panic(
        expected = "invalid query: Query execution failed: Unknown operator: ~= (in where clause on column `name`)"
    )]
    fn build_sql_panics_on_unknown_operator() {
        QueryBuilder::new()
            .table("users")
            .where_clause("name", "~=", "x")
            .build_sql();
    }

    #[test]
    fn valid_operators_still_build() {
        let (sql, _) = QueryBuilder::new()
            .table("users")
            .where_clause("age", ">=", 18i64)
            .where_op("name", Operator::Like, "A%")
            .try_build_sql()
            .unwrap();
        assert_eq!(sql, "SELECT * FROM users WHERE age >= $1 AND name LIKE $2");
    }

    #[test]
    fn uuid_and_datetime_values_bind_as_placeholders() {
        let id = uuid::Uuid::new_v4();
        let now = chrono::Utc::now();
        let (sql, params) = QueryBuilder::new()
            .table("posts")
            .where_eq("id", id)
            .where_clause("created_at", "<", now)
            .build_sql();
        assert_eq!(sql, "SELECT * FROM posts WHERE id = $1 AND created_at < $2");
        assert!(matches!(params[0], Value::Uuid(u) if u == id));
        assert!(matches!(params[1], Value::DateTime(dt) if dt == now));
    }
}
