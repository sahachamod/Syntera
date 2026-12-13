use crate::connection::ConnectionPool;
use crate::{DatabaseType, OrmError, OrmResult};

#[derive(Debug, Clone, Copy)]
pub enum ForeignKeyAction {
    Cascade,
    SetNull,
    Restrict,
    NoAction,
    SetDefault,
}

impl std::fmt::Display for ForeignKeyAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Cascade => write!(f, "CASCADE"),
            Self::SetNull => write!(f, "SET NULL"),
            Self::Restrict => write!(f, "RESTRICT"),
            Self::NoAction => write!(f, "NO ACTION"),
            Self::SetDefault => write!(f, "SET DEFAULT"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ColumnDef {
    pub name: String,
    pub col_type: String,
    pub nullable: bool,
    pub default_val: Option<String>,
    pub is_unique: bool,
    pub is_index: bool,
    pub is_primary: bool,
    pub references_table: Option<String>,
    pub references_column: Option<String>,
    pub on_delete: Option<ForeignKeyAction>,
    pub on_update: Option<ForeignKeyAction>,
}

impl ColumnDef {
    fn new(name: &str, col_type: &str) -> Self {
        Self {
            name: name.to_string(),
            col_type: col_type.to_string(),
            nullable: false,
            default_val: None,
            is_unique: false,
            is_index: false,
            is_primary: false,
            references_table: None,
            references_column: None,
            on_delete: None,
            on_update: None,
        }
    }
}

pub struct ColumnBuilder<'a> {
    table: &'a mut TableBuilder,
    index: usize,
}

impl<'a> ColumnBuilder<'a> {
    pub fn nullable(self) -> Self {
        self.table.columns[self.index].nullable = true;
        self
    }

    pub fn default(self, val: &str) -> Self {
        self.table.columns[self.index].default_val = Some(val.to_string());
        self
    }

    pub fn unique(self) -> Self {
        self.table.columns[self.index].is_unique = true;
        self
    }

    pub fn index(self) -> Self {
        self.table.columns[self.index].is_index = true;
        self
    }

    pub fn primary(self) -> Self {
        self.table.columns[self.index].is_primary = true;
        self
    }

    pub fn references(self, table: &str, column: &str) -> Self {
        self.table.columns[self.index].references_table = Some(table.to_string());
        self.table.columns[self.index].references_column = Some(column.to_string());
        self
    }

    pub fn on_delete(self, action: ForeignKeyAction) -> Self {
        self.table.columns[self.index].on_delete = Some(action);
        self
    }

    pub fn on_update(self, action: ForeignKeyAction) -> Self {
        self.table.columns[self.index].on_update = Some(action);
        self
    }
}

/// Builds a table definition (column by column) and renders it to `CREATE TABLE`
/// (plus any `CREATE INDEX`) SQL appropriate for its target [`DatabaseType`].
///
/// Used via [`Schema::create_table`]/[`Schema::alter_table`], which pass a
/// `TableBuilder` into a closure for the caller to populate.
pub struct TableBuilder {
    pub name: String,
    pub columns: Vec<ColumnDef>,
    pub db_type: DatabaseType,
}

impl TableBuilder {
    pub fn new(name: &str, db_type: DatabaseType) -> Self {
        Self {
            name: name.to_string(),
            columns: Vec::new(),
            db_type,
        }
    }

    fn add_column(&mut self, name: &str, col_type: &str) -> ColumnBuilder<'_> {
        self.columns.push(ColumnDef::new(name, col_type));
        let index = self.columns.len() - 1;
        ColumnBuilder { table: self, index }
    }

    pub fn id(&mut self) -> ColumnBuilder<'_> {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "BIGSERIAL PRIMARY KEY",
            DatabaseType::MySQL => "BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY",
            DatabaseType::SQLite => "INTEGER PRIMARY KEY AUTOINCREMENT",
            _ => "BIGSERIAL PRIMARY KEY",
        };
        self.add_column("id", col_type)
    }

    pub fn uuid_id(&mut self) -> ColumnBuilder<'_> {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "UUID PRIMARY KEY DEFAULT gen_random_uuid()",
            DatabaseType::MySQL => "CHAR(36) PRIMARY KEY",
            DatabaseType::SQLite => "TEXT PRIMARY KEY",
            _ => "UUID PRIMARY KEY",
        };
        self.add_column("id", col_type)
    }

    pub fn string(&mut self, name: &str, len: u32) -> ColumnBuilder<'_> {
        self.add_column(name, &format!("VARCHAR({len})"))
    }

    pub fn text(&mut self, name: &str) -> ColumnBuilder<'_> {
        self.add_column(name, "TEXT")
    }

    pub fn integer(&mut self, name: &str) -> ColumnBuilder<'_> {
        self.add_column(name, "INTEGER")
    }

    pub fn big_integer(&mut self, name: &str) -> ColumnBuilder<'_> {
        self.add_column(name, "BIGINT")
    }

    pub fn small_integer(&mut self, name: &str) -> ColumnBuilder<'_> {
        self.add_column(name, "SMALLINT")
    }

    pub fn float(&mut self, name: &str) -> ColumnBuilder<'_> {
        self.add_column(name, "REAL")
    }

    pub fn double(&mut self, name: &str) -> ColumnBuilder<'_> {
        self.add_column(name, "DOUBLE PRECISION")
    }

    pub fn decimal(&mut self, name: &str, precision: u32, scale: u32) -> ColumnBuilder<'_> {
        self.add_column(name, &format!("DECIMAL({precision},{scale})"))
    }

    pub fn boolean(&mut self, name: &str) -> ColumnBuilder<'_> {
        self.add_column(name, "BOOLEAN")
    }

    pub fn date(&mut self, name: &str) -> ColumnBuilder<'_> {
        self.add_column(name, "DATE")
    }

    pub fn datetime(&mut self, name: &str) -> ColumnBuilder<'_> {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "TIMESTAMP",
            _ => "DATETIME",
        };
        self.add_column(name, col_type)
    }

    pub fn timestamp(&mut self, name: &str) -> ColumnBuilder<'_> {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "TIMESTAMP WITH TIME ZONE",
            _ => "TIMESTAMP",
        };
        self.add_column(name, col_type)
    }

    pub fn json(&mut self, name: &str) -> ColumnBuilder<'_> {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "JSONB",
            DatabaseType::MySQL => "JSON",
            _ => "TEXT",
        };
        self.add_column(name, col_type)
    }

    pub fn uuid(&mut self, name: &str) -> ColumnBuilder<'_> {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "UUID",
            _ => "CHAR(36)",
        };
        self.add_column(name, col_type)
    }

    pub fn binary(&mut self, name: &str) -> ColumnBuilder<'_> {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "BYTEA",
            _ => "BLOB",
        };
        self.add_column(name, col_type)
    }

    pub fn enum_col(&mut self, name: &str, values: &[&str]) -> ColumnBuilder<'_> {
        match self.db_type {
            DatabaseType::Postgres => {
                let _type_name = format!("{}_{}", self.name, name);
                let vals = values
                    .iter()
                    .map(|v| format!("'{v}'"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let col_type = format!("TEXT CHECK ({name} IN ({vals}))");
                self.add_column(name, &col_type)
            }
            DatabaseType::MySQL => {
                let vals = values
                    .iter()
                    .map(|v| format!("'{v}'"))
                    .collect::<Vec<_>>()
                    .join(", ");
                self.add_column(name, &format!("ENUM({vals})"))
            }
            _ => {
                let vals = values
                    .iter()
                    .map(|v| format!("'{v}'"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let col_type = format!("TEXT CHECK ({name} IN ({vals}))");
                self.add_column(name, &col_type)
            }
        }
    }

    pub fn timestamps(&mut self) {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP",
            DatabaseType::MySQL => "TIMESTAMP DEFAULT CURRENT_TIMESTAMP",
            DatabaseType::SQLite => "TEXT DEFAULT (datetime('now'))",
            _ => "TIMESTAMP DEFAULT CURRENT_TIMESTAMP",
        };
        self.columns.push(ColumnDef::new("created_at", col_type));
        self.columns.push(ColumnDef::new("updated_at", col_type));
    }

    pub fn soft_deletes(&mut self) {
        let col_type = match self.db_type {
            DatabaseType::Postgres => "TIMESTAMP WITH TIME ZONE",
            _ => "TIMESTAMP",
        };
        let mut col = ColumnDef::new("deleted_at", col_type);
        col.nullable = true;
        self.columns.push(col);
    }

    pub fn to_sql(&self) -> String {
        let mut parts = Vec::new();
        let mut indices = Vec::new();
        let mut foreign_keys = Vec::new();

        for col in &self.columns {
            let mut def = format!("{} {}", col.name, col.col_type);

            if !col.nullable && !col.col_type.contains("PRIMARY KEY") && !col.is_primary {
                def.push_str(" NOT NULL");
            }

            if let Some(default) = &col.default_val {
                def.push_str(&format!(" DEFAULT {default}"));
            }

            if col.is_unique {
                def.push_str(" UNIQUE");
            }

            if col.is_primary && !col.col_type.contains("PRIMARY KEY") {
                def.push_str(" PRIMARY KEY");
            }

            parts.push(def);

            if col.is_index {
                indices.push(format!(
                    "CREATE INDEX idx_{}_{} ON {} ({})",
                    self.name, col.name, self.name, col.name
                ));
            }

            if let (Some(ref_table), Some(ref_col)) =
                (&col.references_table, &col.references_column)
            {
                let mut fk = format!(
                    "FOREIGN KEY ({}) REFERENCES {ref_table}({ref_col})",
                    col.name
                );
                if let Some(action) = &col.on_delete {
                    fk.push_str(&format!(" ON DELETE {action}"));
                }
                if let Some(action) = &col.on_update {
                    fk.push_str(&format!(" ON UPDATE {action}"));
                }
                foreign_keys.push(fk);
            }
        }

        parts.extend(foreign_keys);

        let mut sql = format!(
            "CREATE TABLE IF NOT EXISTS {} (\n    {}\n)",
            self.name,
            parts.join(",\n    ")
        );

        for idx_sql in indices {
            sql.push_str(&format!(";\n{idx_sql}"));
        }

        sql
    }
}

enum SchemaOp {
    CreateTable(TableBuilder),
    DropTable(String),
    RenameTable(String, String),
    AlterTable(String, TableBuilder),
    RawSql(String),
}

/// Accumulates schema changes (create/drop/rename/alter table, raw SQL) and
/// applies them to a real connection via [`Schema::execute`].
///
/// Supports Postgres, MySQL and SQLite; other [`ConnectionPool`] variants make
/// [`Schema::execute`] return [`OrmError::SchemaError`].
pub struct Schema {
    pool: ConnectionPool,
    operations: Vec<SchemaOp>,
}

impl Schema {
    /// Creates an empty schema builder bound to `pool`. Call `create_table`,
    /// `alter_table`, etc. to queue changes, then [`Schema::execute`] to apply them.
    pub fn new(pool: ConnectionPool) -> Self {
        Self {
            pool,
            operations: Vec::new(),
        }
    }

    pub fn create_table(&mut self, name: &str, builder_fn: impl FnOnce(&mut TableBuilder)) {
        let mut builder = TableBuilder::new(name, self.pool.db_type());
        builder_fn(&mut builder);
        self.operations.push(SchemaOp::CreateTable(builder));
    }

    pub fn drop_table(&mut self, name: &str) {
        self.operations.push(SchemaOp::DropTable(name.to_string()));
    }

    pub fn drop_table_if_exists(&mut self, name: &str) {
        self.operations
            .push(SchemaOp::RawSql(format!("DROP TABLE IF EXISTS {name}")));
    }

    pub fn rename_table(&mut self, old: &str, new: &str) {
        self.operations
            .push(SchemaOp::RenameTable(old.to_string(), new.to_string()));
    }

    pub fn alter_table(&mut self, name: &str, builder_fn: impl FnOnce(&mut TableBuilder)) {
        let mut builder = TableBuilder::new(name, self.pool.db_type());
        builder_fn(&mut builder);
        self.operations
            .push(SchemaOp::AlterTable(name.to_string(), builder));
    }

    pub fn raw(&mut self, sql: &str) {
        self.operations.push(SchemaOp::RawSql(sql.to_string()));
    }

    fn generate_sql(&self) -> Vec<String> {
        let mut statements = Vec::new();

        for op in &self.operations {
            match op {
                SchemaOp::CreateTable(builder) => {
                    statements.push(builder.to_sql());
                }
                SchemaOp::DropTable(name) => {
                    statements.push(format!("DROP TABLE {name}"));
                }
                SchemaOp::RenameTable(old, new) => {
                    let sql = match self.pool.db_type() {
                        DatabaseType::MySQL => format!("RENAME TABLE {old} TO {new}"),
                        _ => format!("ALTER TABLE {old} RENAME TO {new}"),
                    };
                    statements.push(sql);
                }
                SchemaOp::AlterTable(name, builder) => {
                    for col in &builder.columns {
                        let mut def = format!(
                            "ALTER TABLE {name} ADD COLUMN {} {}",
                            col.name, col.col_type
                        );
                        if !col.nullable {
                            def.push_str(" NOT NULL");
                        }
                        if let Some(default) = &col.default_val {
                            def.push_str(&format!(" DEFAULT {default}"));
                        }
                        if col.is_unique {
                            def.push_str(" UNIQUE");
                        }
                        statements.push(def);
                    }
                }
                SchemaOp::RawSql(sql) => {
                    statements.push(sql.clone());
                }
            }
        }

        statements
    }

    pub async fn execute(&self) -> OrmResult<()> {
        let statements = self.generate_sql();

        for sql in statements {
            // Some statements contain multiple SQL separated by ;
            for single_sql in sql.split(';').map(|s| s.trim()).filter(|s| !s.is_empty()) {
                match &self.pool {
                    ConnectionPool::Postgres(pool) => {
                        sqlx::query(single_sql).execute(pool).await.map_err(|e| {
                            OrmError::SchemaError(format!("{e}\nSQL: {single_sql}"))
                        })?;
                    }
                    ConnectionPool::MySQL(pool) => {
                        sqlx::query(single_sql).execute(pool).await.map_err(|e| {
                            OrmError::SchemaError(format!("{e}\nSQL: {single_sql}"))
                        })?;
                    }
                    ConnectionPool::SQLite(pool) => {
                        sqlx::query(single_sql).execute(pool).await.map_err(|e| {
                            OrmError::SchemaError(format!("{e}\nSQL: {single_sql}"))
                        })?;
                    }
                    _ => {
                        return Err(OrmError::SchemaError(
                            "Schema operations are only supported for SQL databases".into(),
                        ));
                    }
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_column_type_depends_on_database() {
        let mut pg = TableBuilder::new("users", DatabaseType::Postgres);
        pg.id();
        assert_eq!(pg.columns[0].col_type, "BIGSERIAL PRIMARY KEY");

        let mut mysql = TableBuilder::new("users", DatabaseType::MySQL);
        mysql.id();
        assert_eq!(
            mysql.columns[0].col_type,
            "BIGINT UNSIGNED AUTO_INCREMENT PRIMARY KEY"
        );

        let mut sqlite = TableBuilder::new("users", DatabaseType::SQLite);
        sqlite.id();
        assert_eq!(
            sqlite.columns[0].col_type,
            "INTEGER PRIMARY KEY AUTOINCREMENT"
        );
    }

    #[test]
    fn basic_create_table_sql_has_not_null_by_default() {
        let mut table = TableBuilder::new("users", DatabaseType::Postgres);
        table.id();
        table.string("name", 255);
        let sql = table.to_sql();
        assert!(sql.contains("CREATE TABLE IF NOT EXISTS users"));
        assert!(sql.contains("id BIGSERIAL PRIMARY KEY"));
        assert!(sql.contains("name VARCHAR(255) NOT NULL"));
    }

    #[test]
    fn nullable_column_has_no_not_null_clause() {
        let mut table = TableBuilder::new("users", DatabaseType::Postgres);
        table.string("bio", 500).nullable();
        let sql = table.to_sql();
        assert!(sql.contains("bio VARCHAR(500)"));
        assert!(!sql.contains("bio VARCHAR(500) NOT NULL"));
    }

    #[test]
    fn default_unique_and_primary_modifiers_render() {
        let mut table = TableBuilder::new("users", DatabaseType::Postgres);
        table.string("status", 20).default("'active'");
        table.string("email", 255).unique();
        table.integer("legacy_id").primary();
        let sql = table.to_sql();
        assert!(sql.contains("status VARCHAR(20) NOT NULL DEFAULT 'active'"));
        assert!(sql.contains("email VARCHAR(255) NOT NULL UNIQUE"));
        assert!(sql.contains("legacy_id INTEGER PRIMARY KEY"));
    }

    #[test]
    fn foreign_key_renders_with_on_delete_and_on_update() {
        let mut table = TableBuilder::new("posts", DatabaseType::Postgres);
        table
            .integer("user_id")
            .references("users", "id")
            .on_delete(ForeignKeyAction::Cascade)
            .on_update(ForeignKeyAction::SetNull);
        let sql = table.to_sql();
        assert!(sql.contains(
            "FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE ON UPDATE SET NULL"
        ));
    }

    #[test]
    fn index_modifier_adds_a_create_index_statement() {
        let mut table = TableBuilder::new("posts", DatabaseType::Postgres);
        table.string("slug", 255).index();
        let sql = table.to_sql();
        assert!(sql.contains("CREATE INDEX idx_posts_slug ON posts (slug)"));
    }

    #[test]
    fn timestamps_adds_created_and_updated_at_columns() {
        let mut table = TableBuilder::new("posts", DatabaseType::SQLite);
        table.timestamps();
        assert_eq!(table.columns.len(), 2);
        assert_eq!(table.columns[0].name, "created_at");
        assert_eq!(table.columns[1].name, "updated_at");
        assert_eq!(table.columns[0].col_type, "TEXT DEFAULT (datetime('now'))");
    }

    #[test]
    fn soft_deletes_adds_nullable_deleted_at_column() {
        let mut table = TableBuilder::new("posts", DatabaseType::Postgres);
        table.soft_deletes();
        assert_eq!(table.columns[0].name, "deleted_at");
        assert!(table.columns[0].nullable);
    }

    #[test]
    fn enum_col_renders_native_enum_for_mysql_and_check_constraint_elsewhere() {
        let mut mysql = TableBuilder::new("posts", DatabaseType::MySQL);
        mysql.enum_col("status", &["draft", "published"]);
        assert!(mysql.columns[0].col_type.starts_with("ENUM("));

        let mut pg = TableBuilder::new("posts", DatabaseType::Postgres);
        pg.enum_col("status", &["draft", "published"]);
        assert!(pg.columns[0].col_type.contains("CHECK (status IN ("));
    }

    #[test]
    fn json_column_type_depends_on_database() {
        let mut pg = TableBuilder::new("t", DatabaseType::Postgres);
        pg.json("data");
        assert_eq!(pg.columns[0].col_type, "JSONB");

        let mut mysql = TableBuilder::new("t", DatabaseType::MySQL);
        mysql.json("data");
        assert_eq!(mysql.columns[0].col_type, "JSON");

        let mut sqlite = TableBuilder::new("t", DatabaseType::SQLite);
        sqlite.json("data");
        assert_eq!(sqlite.columns[0].col_type, "TEXT");
    }
}
