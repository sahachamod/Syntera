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
    pub fn from_str(s: &str) -> OrmResult<Self> {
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

#[derive(Debug, Clone)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Bytes(Vec<u8>),
    Json(serde_json::Value),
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
        }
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

    pub fn where_clause(mut self, column: &str, op: &str, value: impl Into<Value>) -> Self {
        let operator = Operator::from_str(op).unwrap_or(Operator::Eq);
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

    pub fn build_sql(&self) -> (String, Vec<Value>) {
        match &self.kind {
            QueryKind::Select => self.build_select(),
            QueryKind::Insert => self.build_insert(),
            QueryKind::Update => self.build_update(),
            QueryKind::Delete => self.build_delete(),
            QueryKind::Raw(sql) => (sql.clone(), self.raw_bindings.clone()),
        }
    }

    pub fn build_count_sql(&self) -> (String, Vec<Value>) {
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
        let placeholders: Vec<String> = (0..self.insert_data.len())
            .map(|i| self.placeholder(i))
            .collect();

        for (_, v) in &self.insert_data {
            params.push(v.clone());
        }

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
            .enumerate()
            .map(|(i, (col, _))| format!("{col} = {}", self.placeholder(i)))
            .collect();

        for (_, v) in &self.update_data {
            params.push(v.clone());
        }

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
        let base_index = params.len();

        for (i, w) in self.wheres.iter().enumerate() {
            match w.operator {
                Operator::IsNull | Operator::IsNotNull => {
                    conditions.push(format!("{} {}", w.column, w.operator));
                }
                _ => {
                    conditions.push(format!(
                        "{} {} {}",
                        w.column,
                        w.operator,
                        self.placeholder(base_index + i)
                    ));
                    params.push(w.value.clone());
                }
            }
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

            let start = params.len();
            let placeholders: Vec<String> = (0..wi.values.len())
                .map(|i| self.placeholder(start + i))
                .collect();
            params.extend(wi.values.clone());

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
