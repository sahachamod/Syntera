use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::Context;
use console::style;
use dialoguer::{theme::ColorfulTheme, Select};
use indicatif::{ProgressBar, ProgressStyle};

use crate::templates::{ProjectData, TemplateEngine};

// ═══════════════════════════════════════════════════════════════
//  DATABASE DEFINITIONS
// ═══════════════════════════════════════════════════════════════

struct DbOption {
    label: &'static str,
    key: &'static str,
    driver: &'static str,
    default_port: u16,
    conn_string: &'static str,
}

struct DbCategory {
    name: &'static str,
    databases: &'static [DbOption],
}

const DB_CATEGORIES: &[DbCategory] = &[
    DbCategory {
        name: "Relational (SQL)",
        databases: &[
            DbOption {
                label: "PostgreSQL [Recommended]",
                key: "postgres",
                driver: "postgres",
                default_port: 5432,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "MySQL",
                key: "mysql",
                driver: "mysql",
                default_port: 3306,
                conn_string: "mysql://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "MariaDB",
                key: "mariadb",
                driver: "mysql",
                default_port: 3306,
                conn_string: "mysql://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "SQLite",
                key: "sqlite",
                driver: "sqlite",
                default_port: 0,
                conn_string: "sqlite://{db}.db",
            },
            DbOption {
                label: "Microsoft SQL Server",
                key: "mssql",
                driver: "mssql",
                default_port: 1433,
                conn_string: "mssql://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Oracle Database",
                key: "oracle",
                driver: "oracle",
                default_port: 1521,
                conn_string: "oracle://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "IBM Db2",
                key: "db2",
                driver: "db2",
                default_port: 50000,
                conn_string: "db2://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "CockroachDB",
                key: "cockroachdb",
                driver: "postgres",
                default_port: 26257,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}?sslmode=verify-full",
            },
            DbOption {
                label: "TiDB",
                key: "tidb",
                driver: "mysql",
                default_port: 4000,
                conn_string: "mysql://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "YugabyteDB",
                key: "yugabytedb",
                driver: "postgres",
                default_port: 5433,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Amazon Aurora (PostgreSQL)",
                key: "aurora-pg",
                driver: "postgres",
                default_port: 5432,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}?sslmode=require",
            },
            DbOption {
                label: "Amazon Aurora (MySQL)",
                key: "aurora-mysql",
                driver: "mysql",
                default_port: 3306,
                conn_string: "mysql://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "SAP HANA",
                key: "saphana",
                driver: "saphana",
                default_port: 30015,
                conn_string: "hana://{user}:{pass}@{host}:{port}",
            },
            DbOption {
                label: "Firebird",
                key: "firebird",
                driver: "firebird",
                default_port: 3050,
                conn_string: "firebird://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "H2 Database",
                key: "h2",
                driver: "h2",
                default_port: 9092,
                conn_string: "h2://{host}:{port}/{db}",
            },
            DbOption {
                label: "Apache Derby",
                key: "derby",
                driver: "derby",
                default_port: 1527,
                conn_string: "derby://{host}:{port}/{db}",
            },
            DbOption {
                label: "Informix",
                key: "informix",
                driver: "informix",
                default_port: 9088,
                conn_string: "informix://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Sybase ASE",
                key: "sybase",
                driver: "sybase",
                default_port: 5000,
                conn_string: "sybase://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Teradata",
                key: "teradata",
                driver: "teradata",
                default_port: 1025,
                conn_string: "teradata://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Vertica",
                key: "vertica",
                driver: "vertica",
                default_port: 5433,
                conn_string: "vertica://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "SingleStore (MemSQL)",
                key: "singlestore",
                driver: "mysql",
                default_port: 3306,
                conn_string: "mysql://{user}:{pass}@{host}:{port}/{db}",
            },
        ],
    },
    DbCategory {
        name: "NoSQL (Document)",
        databases: &[
            DbOption {
                label: "MongoDB",
                key: "mongodb",
                driver: "mongodb",
                default_port: 27017,
                conn_string: "mongodb://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "CouchDB",
                key: "couchdb",
                driver: "couchdb",
                default_port: 5984,
                conn_string: "http://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Couchbase",
                key: "couchbase",
                driver: "couchbase",
                default_port: 8091,
                conn_string: "couchbase://{host}",
            },
            DbOption {
                label: "RavenDB",
                key: "ravendb",
                driver: "ravendb",
                default_port: 8080,
                conn_string: "http://{host}:{port}",
            },
            DbOption {
                label: "FerretDB (Postgres-backed Mongo)",
                key: "ferretdb",
                driver: "mongodb",
                default_port: 27017,
                conn_string: "mongodb://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Amazon DocumentDB",
                key: "documentdb",
                driver: "mongodb",
                default_port: 27017,
                conn_string:
                    "mongodb://{user}:{pass}@{host}:{port}/{db}?tls=true&retryWrites=false",
            },
            DbOption {
                label: "MarkLogic",
                key: "marklogic",
                driver: "marklogic",
                default_port: 8000,
                conn_string: "http://{user}:{pass}@{host}:{port}",
            },
            DbOption {
                label: "Azure Cosmos DB (MongoDB API)",
                key: "cosmosdb-mongo",
                driver: "mongodb",
                default_port: 10255,
                conn_string: "mongodb://{user}:{pass}@{host}:{port}/{db}?ssl=true",
            },
            DbOption {
                label: "Google Cloud Firestore",
                key: "firestore",
                driver: "firestore",
                default_port: 0,
                conn_string: "firestore://project={db}",
            },
        ],
    },
    DbCategory {
        name: "Key-Value",
        databases: &[
            DbOption {
                label: "Redis",
                key: "redis",
                driver: "redis",
                default_port: 6379,
                conn_string: "redis://{host}:{port}",
            },
            DbOption {
                label: "Amazon DynamoDB",
                key: "dynamodb",
                driver: "dynamodb",
                default_port: 0,
                conn_string: "dynamodb://region={host}",
            },
            DbOption {
                label: "Aerospike",
                key: "aerospike",
                driver: "aerospike",
                default_port: 3000,
                conn_string: "aerospike://{host}:{port}",
            },
            DbOption {
                label: "LevelDB (Embedded)",
                key: "leveldb",
                driver: "leveldb",
                default_port: 0,
                conn_string: "leveldb://{db}",
            },
            DbOption {
                label: "RocksDB (Embedded)",
                key: "rocksdb",
                driver: "rocksdb",
                default_port: 0,
                conn_string: "rocksdb://{db}",
            },
            DbOption {
                label: "FoundationDB",
                key: "foundationdb",
                driver: "foundationdb",
                default_port: 4500,
                conn_string: "fdb://{host}:{port}",
            },
            DbOption {
                label: "etcd",
                key: "etcd",
                driver: "etcd",
                default_port: 2379,
                conn_string: "etcd://{host}:{port}",
            },
            DbOption {
                label: "Hazelcast",
                key: "hazelcast",
                driver: "hazelcast",
                default_port: 5701,
                conn_string: "hazelcast://{host}:{port}",
            },
            DbOption {
                label: "Riak KV",
                key: "riak",
                driver: "riak",
                default_port: 8098,
                conn_string: "riak://{host}:{port}",
            },
            DbOption {
                label: "Berkeley DB (Embedded)",
                key: "berkeleydb",
                driver: "berkeleydb",
                default_port: 0,
                conn_string: "berkeleydb://{db}",
            },
        ],
    },
    DbCategory {
        name: "Graph",
        databases: &[
            DbOption {
                label: "Neo4j",
                key: "neo4j",
                driver: "neo4j",
                default_port: 7687,
                conn_string: "bolt://{user}:{pass}@{host}:{port}",
            },
            DbOption {
                label: "Amazon Neptune",
                key: "neptune",
                driver: "neptune",
                default_port: 8182,
                conn_string: "wss://{host}:{port}/gremlin",
            },
            DbOption {
                label: "ArangoDB (Multi-model)",
                key: "arangodb",
                driver: "arangodb",
                default_port: 8529,
                conn_string: "http://{user}:{pass}@{host}:{port}",
            },
            DbOption {
                label: "JanusGraph",
                key: "janusgraph",
                driver: "janusgraph",
                default_port: 8182,
                conn_string: "ws://{host}:{port}/gremlin",
            },
            DbOption {
                label: "TigerGraph",
                key: "tigergraph",
                driver: "tigergraph",
                default_port: 9000,
                conn_string: "http://{host}:{port}",
            },
            DbOption {
                label: "Dgraph",
                key: "dgraph",
                driver: "dgraph",
                default_port: 9080,
                conn_string: "dgraph://{host}:{port}",
            },
            DbOption {
                label: "Memgraph",
                key: "memgraph",
                driver: "neo4j",
                default_port: 7687,
                conn_string: "bolt://{user}:{pass}@{host}:{port}",
            },
            DbOption {
                label: "OrientDB (Multi-model)",
                key: "orientdb",
                driver: "orientdb",
                default_port: 2424,
                conn_string: "remote:{host}:{port}/{db}",
            },
            DbOption {
                label: "TypeDB",
                key: "typedb",
                driver: "typedb",
                default_port: 1729,
                conn_string: "typedb://{host}:{port}",
            },
            DbOption {
                label: "NebulaGraph",
                key: "nebulagraph",
                driver: "nebulagraph",
                default_port: 9669,
                conn_string: "nebula://{host}:{port}",
            },
        ],
    },
    DbCategory {
        name: "Time-Series",
        databases: &[
            DbOption {
                label: "InfluxDB",
                key: "influxdb",
                driver: "influxdb",
                default_port: 8086,
                conn_string: "http://{host}:{port}",
            },
            DbOption {
                label: "TimescaleDB (PostgreSQL)",
                key: "timescaledb",
                driver: "postgres",
                default_port: 5432,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "QuestDB",
                key: "questdb",
                driver: "postgres",
                default_port: 8812,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "VictoriaMetrics",
                key: "victoriametrics",
                driver: "victoriametrics",
                default_port: 8428,
                conn_string: "http://{host}:{port}",
            },
            DbOption {
                label: "Prometheus",
                key: "prometheus",
                driver: "prometheus",
                default_port: 9090,
                conn_string: "http://{host}:{port}",
            },
            DbOption {
                label: "Apache IoTDB",
                key: "iotdb",
                driver: "iotdb",
                default_port: 6667,
                conn_string: "iotdb://{host}:{port}",
            },
            DbOption {
                label: "TDengine",
                key: "tdengine",
                driver: "tdengine",
                default_port: 6030,
                conn_string: "taos://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "OpenTSDB",
                key: "opentsdb",
                driver: "opentsdb",
                default_port: 4242,
                conn_string: "http://{host}:{port}",
            },
            DbOption {
                label: "Graphite",
                key: "graphite",
                driver: "graphite",
                default_port: 2003,
                conn_string: "graphite://{host}:{port}",
            },
            DbOption {
                label: "M3DB",
                key: "m3db",
                driver: "m3db",
                default_port: 7201,
                conn_string: "http://{host}:{port}",
            },
        ],
    },
    DbCategory {
        name: "Search & Analytics",
        databases: &[
            DbOption {
                label: "Elasticsearch",
                key: "elasticsearch",
                driver: "elasticsearch",
                default_port: 9200,
                conn_string: "http://{user}:{pass}@{host}:{port}",
            },
            DbOption {
                label: "OpenSearch",
                key: "opensearch",
                driver: "opensearch",
                default_port: 9200,
                conn_string: "https://{user}:{pass}@{host}:{port}",
            },
            DbOption {
                label: "Apache Solr",
                key: "solr",
                driver: "solr",
                default_port: 8983,
                conn_string: "http://{host}:{port}/solr",
            },
            DbOption {
                label: "ClickHouse",
                key: "clickhouse",
                driver: "clickhouse",
                default_port: 8123,
                conn_string: "clickhouse://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Apache Druid",
                key: "druid",
                driver: "druid",
                default_port: 8888,
                conn_string: "http://{host}:{port}",
            },
            DbOption {
                label: "Apache Pinot",
                key: "pinot",
                driver: "pinot",
                default_port: 9000,
                conn_string: "http://{host}:{port}",
            },
            DbOption {
                label: "Snowflake",
                key: "snowflake",
                driver: "snowflake",
                default_port: 443,
                conn_string: "snowflake://{user}:{pass}@{host}/{db}",
            },
            DbOption {
                label: "Google BigQuery",
                key: "bigquery",
                driver: "bigquery",
                default_port: 0,
                conn_string: "bigquery://project={host}&dataset={db}",
            },
            DbOption {
                label: "Amazon Redshift",
                key: "redshift",
                driver: "postgres",
                default_port: 5439,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Databricks",
                key: "databricks",
                driver: "databricks",
                default_port: 443,
                conn_string: "databricks://{host}:{port}/{db}",
            },
            DbOption {
                label: "DuckDB (Embedded)",
                key: "duckdb",
                driver: "duckdb",
                default_port: 0,
                conn_string: "duckdb://{db}.duckdb",
            },
        ],
    },
    DbCategory {
        name: "Cloud-Managed",
        databases: &[
            DbOption {
                label: "Amazon RDS (PostgreSQL)",
                key: "rds-pg",
                driver: "postgres",
                default_port: 5432,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}?sslmode=require",
            },
            DbOption {
                label: "Amazon RDS (MySQL)",
                key: "rds-mysql",
                driver: "mysql",
                default_port: 3306,
                conn_string: "mysql://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Azure SQL Database",
                key: "azuresql",
                driver: "mssql",
                default_port: 1433,
                conn_string: "mssql://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Azure Cosmos DB (SQL API)",
                key: "cosmosdb-sql",
                driver: "cosmosdb",
                default_port: 443,
                conn_string: "https://{host}:{port}",
            },
            DbOption {
                label: "Google Cloud SQL (PostgreSQL)",
                key: "cloudsql-pg",
                driver: "postgres",
                default_port: 5432,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Google Cloud Spanner",
                key: "spanner",
                driver: "spanner",
                default_port: 0,
                conn_string: "spanner://projects/{host}/instances/{db}",
            },
            DbOption {
                label: "Oracle Autonomous Database",
                key: "oracle-auto",
                driver: "oracle",
                default_port: 1522,
                conn_string: "oracle://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "MongoDB Atlas",
                key: "atlas",
                driver: "mongodb",
                default_port: 27017,
                conn_string: "mongodb+srv://{user}:{pass}@{host}/{db}",
            },
            DbOption {
                label: "Supabase (PostgreSQL)",
                key: "supabase",
                driver: "postgres",
                default_port: 5432,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Neon (Serverless PostgreSQL)",
                key: "neon",
                driver: "postgres",
                default_port: 5432,
                conn_string: "postgres://{user}:{pass}@{host}/{db}?sslmode=require",
            },
            DbOption {
                label: "PlanetScale (MySQL)",
                key: "planetscale",
                driver: "mysql",
                default_port: 3306,
                conn_string: "mysql://{user}:{pass}@{host}/{db}?sslmode=require",
            },
            DbOption {
                label: "CockroachDB Cloud",
                key: "cockroachdb-cloud",
                driver: "postgres",
                default_port: 26257,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}?sslmode=verify-full",
            },
            DbOption {
                label: "Aiven (Multi-DB)",
                key: "aiven",
                driver: "postgres",
                default_port: 5432,
                conn_string: "postgres://{user}:{pass}@{host}:{port}/{db}?sslmode=require",
            },
        ],
    },
    DbCategory {
        name: "Embedded",
        databases: &[
            DbOption {
                label: "SQLite (Embedded SQL)",
                key: "sqlite",
                driver: "sqlite",
                default_port: 0,
                conn_string: "sqlite://{db}.db",
            },
            DbOption {
                label: "DuckDB (Embedded Analytics)",
                key: "duckdb",
                driver: "duckdb",
                default_port: 0,
                conn_string: "duckdb://{db}.duckdb",
            },
            DbOption {
                label: "RocksDB (Embedded KV)",
                key: "rocksdb",
                driver: "rocksdb",
                default_port: 0,
                conn_string: "rocksdb://{db}",
            },
            DbOption {
                label: "LevelDB (Embedded KV)",
                key: "leveldb",
                driver: "leveldb",
                default_port: 0,
                conn_string: "leveldb://{db}",
            },
            DbOption {
                label: "LMDB (Embedded KV)",
                key: "lmdb",
                driver: "lmdb",
                default_port: 0,
                conn_string: "lmdb://{db}",
            },
            DbOption {
                label: "Realm (Mobile)",
                key: "realm",
                driver: "realm",
                default_port: 0,
                conn_string: "realm://{db}",
            },
            DbOption {
                label: "Berkeley DB",
                key: "berkeleydb",
                driver: "berkeleydb",
                default_port: 0,
                conn_string: "berkeleydb://{db}",
            },
            DbOption {
                label: "PouchDB (Browser/Node)",
                key: "pouchdb",
                driver: "pouchdb",
                default_port: 0,
                conn_string: "pouchdb://{db}",
            },
        ],
    },
    DbCategory {
        name: "Legacy & Enterprise",
        databases: &[
            DbOption {
                label: "IBM IMS",
                key: "ims",
                driver: "ims",
                default_port: 0,
                conn_string: "ims://{host}",
            },
            DbOption {
                label: "Sybase IQ",
                key: "sybase-iq",
                driver: "sybase",
                default_port: 2638,
                conn_string: "sybase://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Ingres",
                key: "ingres",
                driver: "ingres",
                default_port: 21064,
                conn_string: "ingres://{host}:{port}/{db}",
            },
            DbOption {
                label: "ADABAS",
                key: "adabas",
                driver: "adabas",
                default_port: 0,
                conn_string: "adabas://{host}",
            },
            DbOption {
                label: "InterSystems IRIS",
                key: "iris",
                driver: "iris",
                default_port: 1972,
                conn_string: "iris://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "Apache Cassandra",
                key: "cassandra",
                driver: "cassandra",
                default_port: 9042,
                conn_string: "cassandra://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "ScyllaDB (Cassandra-compatible)",
                key: "scylladb",
                driver: "cassandra",
                default_port: 9042,
                conn_string: "cassandra://{user}:{pass}@{host}:{port}/{db}",
            },
            DbOption {
                label: "RethinkDB",
                key: "rethinkdb",
                driver: "rethinkdb",
                default_port: 28015,
                conn_string: "rethinkdb://{host}:{port}/{db}",
            },
        ],
    },
];

// ═══════════════════════════════════════════════════════════════
//  CRYPTOGRAPHY DEFINITIONS
// ═══════════════════════════════════════════════════════════════

struct CryptoOption {
    label: &'static str,
    key: &'static str,
    kem: &'static str,
    sign: &'static str,
    cipher: &'static str,
    category: &'static str,
}

const CRYPTO_OPTIONS: &[CryptoOption] = &[
    // ── Post-Quantum ──
    CryptoOption {
        label: "Post-Quantum (ML-KEM-1024 + ML-DSA-87) [Recommended]",
        key: "pqc-mlkem1024-mldsa87",
        kem: "ml-kem-1024",
        sign: "ml-dsa-87",
        cipher: "aes-256-gcm",
        category: "POST-QUANTUM",
    },
    CryptoOption {
        label: "Post-Quantum (ML-KEM-768 + ML-DSA-65)",
        key: "pqc-mlkem768-mldsa65",
        kem: "ml-kem-768",
        sign: "ml-dsa-65",
        cipher: "aes-256-gcm",
        category: "POST-QUANTUM",
    },
    CryptoOption {
        label: "Post-Quantum (ML-KEM-512 + ML-DSA-44)",
        key: "pqc-mlkem512-mldsa44",
        kem: "ml-kem-512",
        sign: "ml-dsa-44",
        cipher: "aes-256-gcm",
        category: "POST-QUANTUM",
    },
    CryptoOption {
        label: "Post-Quantum (SLH-DSA-SHAKE-256f)",
        key: "pqc-slhdsa-256f",
        kem: "ml-kem-1024",
        sign: "slh-dsa-shake-256f",
        cipher: "aes-256-gcm",
        category: "POST-QUANTUM",
    },
    CryptoOption {
        label: "Post-Quantum (SLH-DSA-SHAKE-256s)",
        key: "pqc-slhdsa-256s",
        kem: "ml-kem-1024",
        sign: "slh-dsa-shake-256s",
        cipher: "aes-256-gcm",
        category: "POST-QUANTUM",
    },
    // ── Classical ──
    CryptoOption {
        label: "Classical (AES-256-GCM + Ed25519)",
        key: "classical-ed25519",
        kem: "x25519",
        sign: "ed25519",
        cipher: "aes-256-gcm",
        category: "CLASSICAL",
    },
    CryptoOption {
        label: "Classical (AES-256-GCM + ECDSA P-384)",
        key: "classical-p384",
        kem: "ecdh-p384",
        sign: "ecdsa-p384",
        cipher: "aes-256-gcm",
        category: "CLASSICAL",
    },
    CryptoOption {
        label: "Classical (AES-256-GCM + RSA-4096)",
        key: "classical-rsa4096",
        kem: "rsa-4096",
        sign: "rsa-4096",
        cipher: "aes-256-gcm",
        category: "CLASSICAL",
    },
    CryptoOption {
        label: "Classical (ChaCha20-Poly1305 + Ed25519)",
        key: "classical-chacha-ed25519",
        kem: "x25519",
        sign: "ed25519",
        cipher: "chacha20-poly1305",
        category: "CLASSICAL",
    },
    CryptoOption {
        label: "Classical (AES-256-GCM + X25519)",
        key: "classical-x25519",
        kem: "x25519",
        sign: "ed25519",
        cipher: "aes-256-gcm",
        category: "CLASSICAL",
    },
    // ── Hybrid ──
    CryptoOption {
        label: "Hybrid (ML-KEM-1024 + X25519)",
        key: "hybrid-mlkem1024-x25519",
        kem: "ml-kem-1024+x25519",
        sign: "ml-dsa-87+ed25519",
        cipher: "aes-256-gcm",
        category: "HYBRID",
    },
    CryptoOption {
        label: "Hybrid (ML-KEM-768 + X25519)",
        key: "hybrid-mlkem768-x25519",
        kem: "ml-kem-768+x25519",
        sign: "ml-dsa-65+ed25519",
        cipher: "aes-256-gcm",
        category: "HYBRID",
    },
    CryptoOption {
        label: "Hybrid (ML-KEM-1024 + X25519 + AES-256-GCM)",
        key: "hybrid-mlkem1024-x25519-aes",
        kem: "ml-kem-1024+x25519",
        sign: "ml-dsa-87+ed25519",
        cipher: "aes-256-gcm",
        category: "HYBRID",
    },
    CryptoOption {
        label: "Hybrid (ML-DSA-87 + Ed25519)",
        key: "hybrid-mldsa87-ed25519",
        kem: "ml-kem-1024+x25519",
        sign: "ml-dsa-87+ed25519",
        cipher: "aes-256-gcm",
        category: "HYBRID",
    },
    CryptoOption {
        label: "Hybrid (SLH-DSA + Ed25519)",
        key: "hybrid-slhdsa-ed25519",
        kem: "ml-kem-1024+x25519",
        sign: "slh-dsa-shake-256f+ed25519",
        cipher: "aes-256-gcm",
        category: "HYBRID",
    },
    // ── Advanced ──
    CryptoOption {
        label: "AES-256-GCM + ML-KEM-1024 + ML-DSA-87",
        key: "advanced-aes-mlkem-mldsa",
        kem: "ml-kem-1024",
        sign: "ml-dsa-87",
        cipher: "aes-256-gcm",
        category: "ADVANCED",
    },
    CryptoOption {
        label: "XChaCha20-Poly1305 + ML-KEM-1024",
        key: "advanced-xchacha-mlkem",
        kem: "ml-kem-1024",
        sign: "ml-dsa-87",
        cipher: "xchacha20-poly1305",
        category: "ADVANCED",
    },
    CryptoOption {
        label: "ChaCha20-Poly1305 + ML-KEM-768 + ML-DSA-65",
        key: "advanced-chacha-mlkem768",
        kem: "ml-kem-768",
        sign: "ml-dsa-65",
        cipher: "chacha20-poly1305",
        category: "ADVANCED",
    },
];

// ═══════════════════════════════════════════════════════════════
//  INFRASTRUCTURE DEFINITIONS
// ═══════════════════════════════════════════════════════════════

struct InfraOption {
    label: &'static str,
    key: &'static str,
    has_docker: bool,
    has_terraform: bool,
    has_ansible: bool,
    has_k8s: bool,
}

struct InfraCategory {
    name: &'static str,
    options: &'static [InfraOption],
}

const INFRA_CATEGORIES: &[InfraCategory] = &[
    InfraCategory {
        name: "Full Automation",
        options: &[
            InfraOption {
                label: "Full Stack (Docker + Terraform + Ansible) [Recommended]",
                key: "fullstack",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "Enterprise Stack (Kubernetes + Terraform + Ansible)",
                key: "enterprise",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: true,
            },
            InfraOption {
                label: "Cloud Native (Terraform + Kubernetes + Helm)",
                key: "cloud-native",
                has_docker: true,
                has_terraform: true,
                has_ansible: false,
                has_k8s: true,
            },
            InfraOption {
                label: "GitOps (Kubernetes + ArgoCD + Helm)",
                key: "gitops",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: true,
            },
        ],
    },
    InfraCategory {
        name: "Containerization",
        options: &[
            InfraOption {
                label: "Docker Only",
                key: "docker",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Docker Compose",
                key: "docker-compose",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Podman + Podman Compose",
                key: "podman",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Containerd / OCI Runtime",
                key: "containerd",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Kubernetes (Self-Managed)",
                key: "k8s-self",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: true,
            },
            InfraOption {
                label: "K3s (Lightweight Kubernetes)",
                key: "k3s",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: true,
            },
            InfraOption {
                label: "Minikube (Local Kubernetes)",
                key: "minikube",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: true,
            },
        ],
    },
    InfraCategory {
        name: "Cloud Infrastructure",
        options: &[
            InfraOption {
                label: "AWS (Terraform + Ansible)",
                key: "aws",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "Microsoft Azure (Terraform + Ansible)",
                key: "azure",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "Google Cloud (Terraform + Ansible)",
                key: "gcp",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "Multi-Cloud (AWS + Azure + GCP)",
                key: "multi-cloud",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "DigitalOcean (Terraform + Ansible)",
                key: "digitalocean",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "OpenStack",
                key: "openstack",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: false,
            },
        ],
    },
    InfraCategory {
        name: "Configuration Management",
        options: &[
            InfraOption {
                label: "Ansible Only",
                key: "ansible-only",
                has_docker: false,
                has_terraform: false,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "Terraform Only",
                key: "terraform-only",
                has_docker: false,
                has_terraform: true,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Pulumi (Infrastructure as Code)",
                key: "pulumi",
                has_docker: false,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "OpenTofu (Infrastructure as Code)",
                key: "opentofu",
                has_docker: false,
                has_terraform: true,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Chef / Puppet",
                key: "chef-puppet",
                has_docker: false,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
        ],
    },
    InfraCategory {
        name: "Server Deployment",
        options: &[
            InfraOption {
                label: "Manual (No containers)",
                key: "manual",
                has_docker: false,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Linux Bare Metal",
                key: "bare-metal",
                has_docker: false,
                has_terraform: false,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "Linux VPS",
                key: "vps",
                has_docker: true,
                has_terraform: false,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "Windows Server",
                key: "windows",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Nginx + Systemd",
                key: "nginx-systemd",
                has_docker: false,
                has_terraform: false,
                has_ansible: true,
                has_k8s: false,
            },
        ],
    },
    InfraCategory {
        name: "Development & Testing",
        options: &[
            InfraOption {
                label: "Local Development Environment",
                key: "local-dev",
                has_docker: true,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Vagrant (Virtual Machines)",
                key: "vagrant",
                has_docker: false,
                has_terraform: false,
                has_ansible: true,
                has_k8s: false,
            },
            InfraOption {
                label: "Multipass (Ubuntu VMs)",
                key: "multipass",
                has_docker: false,
                has_terraform: false,
                has_ansible: false,
                has_k8s: false,
            },
            InfraOption {
                label: "Hybrid (Local + Cloud)",
                key: "hybrid",
                has_docker: true,
                has_terraform: true,
                has_ansible: true,
                has_k8s: false,
            },
        ],
    },
];

// ═══════════════════════════════════════════════════════════════
//  INTERACTIVE MENU HELPERS
// ═══════════════════════════════════════════════════════════════

pub fn select_database() -> anyhow::Result<(String, String, u16, String)> {
    let theme = ColorfulTheme::default();
    let cat_names: Vec<&str> = DB_CATEGORIES.iter().map(|c| c.name).collect();

    println!(
        "\n  {}  {}\n",
        style("DATABASE").cyan().bold(),
        style("Select your database").dim()
    );

    let cat_idx = Select::with_theme(&theme)
        .with_prompt("Select database category")
        .items(&cat_names)
        .default(0)
        .interact()?;

    let category = &DB_CATEGORIES[cat_idx];
    let db_labels: Vec<&str> = category.databases.iter().map(|d| d.label).collect();

    let db_idx = Select::with_theme(&theme)
        .with_prompt(format!("Select {} database", category.name))
        .items(&db_labels)
        .default(0)
        .interact()?;

    let db = &category.databases[db_idx];
    Ok((
        db.key.to_string(),
        db.driver.to_string(),
        db.default_port,
        db.conn_string.to_string(),
    ))
}

pub fn select_crypto() -> anyhow::Result<(String, String, String, String)> {
    let theme = ColorfulTheme::default();
    let categories = ["POST-QUANTUM", "CLASSICAL", "HYBRID", "ADVANCED"];

    println!(
        "\n  {}  {}\n",
        style("CRYPTOGRAPHY").cyan().bold(),
        style("Select cryptography mode").dim()
    );

    let cat_idx = Select::with_theme(&theme)
        .with_prompt("Select cryptography category")
        .items(&categories)
        .default(0)
        .interact()?;

    let selected_cat = categories[cat_idx];
    let filtered: Vec<&CryptoOption> = CRYPTO_OPTIONS
        .iter()
        .filter(|c| c.category == selected_cat)
        .collect();
    let labels: Vec<&str> = filtered.iter().map(|c| c.label).collect();

    let crypto_idx = Select::with_theme(&theme)
        .with_prompt(format!("Select {} algorithm", selected_cat))
        .items(&labels)
        .default(0)
        .interact()?;

    let crypto = filtered[crypto_idx];
    Ok((
        crypto.key.to_string(),
        crypto.kem.to_string(),
        crypto.sign.to_string(),
        crypto.cipher.to_string(),
    ))
}

fn select_infra() -> anyhow::Result<(String, bool, bool, bool, bool)> {
    let theme = ColorfulTheme::default();
    let cat_names: Vec<&str> = INFRA_CATEGORIES.iter().map(|c| c.name).collect();

    println!(
        "\n  {}  {}\n",
        style("INFRASTRUCTURE").cyan().bold(),
        style("Select infrastructure mode").dim()
    );

    let cat_idx = Select::with_theme(&theme)
        .with_prompt("Select infrastructure category")
        .items(&cat_names)
        .default(0)
        .interact()?;

    let category = &INFRA_CATEGORIES[cat_idx];
    let labels: Vec<&str> = category.options.iter().map(|o| o.label).collect();

    let infra_idx = Select::with_theme(&theme)
        .with_prompt(format!("Select {} mode", category.name))
        .items(&labels)
        .default(0)
        .interact()?;

    let infra = &category.options[infra_idx];
    Ok((
        infra.key.to_string(),
        infra.has_docker,
        infra.has_terraform,
        infra.has_ansible,
        infra.has_k8s,
    ))
}

// ═══════════════════════════════════════════════════════════════
//  CSS / UI FRAMEWORK DEFINITIONS
// ═══════════════════════════════════════════════════════════════

struct CssOption {
    label: &'static str,
    key: &'static str,
    npm_deps: &'static str,
    npm_dev_deps: &'static str,
    category: &'static str,
}

const CSS_OPTIONS: &[CssOption] = &[
    // ── Utility-First ──
    CssOption {
        label: "Tailwind CSS [Recommended]",
        key: "tailwind",
        npm_deps: "",
        npm_dev_deps: "tailwindcss @tailwindcss/vite",
        category: "Utility-First",
    },
    CssOption {
        label: "UnoCSS",
        key: "unocss",
        npm_deps: "",
        npm_dev_deps: "unocss",
        category: "Utility-First",
    },
    CssOption {
        label: "Windi CSS",
        key: "windicss",
        npm_deps: "",
        npm_dev_deps: "windicss vite-plugin-windicss",
        category: "Utility-First",
    },
    CssOption {
        label: "Tachyons",
        key: "tachyons",
        npm_deps: "tachyons",
        npm_dev_deps: "",
        category: "Utility-First",
    },
    // ── Component Frameworks ──
    CssOption {
        label: "Bootstrap 5",
        key: "bootstrap",
        npm_deps: "bootstrap @popperjs/core",
        npm_dev_deps: "sass",
        category: "Component Frameworks",
    },
    CssOption {
        label: "Bulma",
        key: "bulma",
        npm_deps: "bulma",
        npm_dev_deps: "sass",
        category: "Component Frameworks",
    },
    CssOption {
        label: "Foundation",
        key: "foundation",
        npm_deps: "foundation-sites",
        npm_dev_deps: "sass",
        category: "Component Frameworks",
    },
    CssOption {
        label: "Semantic UI",
        key: "semantic-ui",
        npm_deps: "fomantic-ui-css",
        npm_dev_deps: "",
        category: "Component Frameworks",
    },
    CssOption {
        label: "UIkit",
        key: "uikit",
        npm_deps: "uikit",
        npm_dev_deps: "",
        category: "Component Frameworks",
    },
    CssOption {
        label: "Primer CSS (GitHub)",
        key: "primer",
        npm_deps: "@primer/css",
        npm_dev_deps: "",
        category: "Component Frameworks",
    },
    // ── Modern / Minimal ──
    CssOption {
        label: "Pico CSS",
        key: "pico",
        npm_deps: "@picocss/pico",
        npm_dev_deps: "",
        category: "Modern / Minimal",
    },
    CssOption {
        label: "Open Props",
        key: "open-props",
        npm_deps: "open-props",
        npm_dev_deps: "postcss postcss-jit-props",
        category: "Modern / Minimal",
    },
    CssOption {
        label: "Water.css",
        key: "water",
        npm_deps: "water.css",
        npm_dev_deps: "",
        category: "Modern / Minimal",
    },
    CssOption {
        label: "MVP.css",
        key: "mvp",
        npm_deps: "",
        npm_dev_deps: "",
        category: "Modern / Minimal",
    },
    CssOption {
        label: "Simple.css",
        key: "simple",
        npm_deps: "simpledotcss",
        npm_dev_deps: "",
        category: "Modern / Minimal",
    },
    // ── CSS-in-JS / Preprocessors ──
    CssOption {
        label: "Sass / SCSS",
        key: "sass",
        npm_deps: "",
        npm_dev_deps: "sass",
        category: "Preprocessors",
    },
    CssOption {
        label: "Less",
        key: "less",
        npm_deps: "",
        npm_dev_deps: "less",
        category: "Preprocessors",
    },
    CssOption {
        label: "Stylus",
        key: "stylus",
        npm_deps: "",
        npm_dev_deps: "stylus",
        category: "Preprocessors",
    },
    CssOption {
        label: "PostCSS (with plugins)",
        key: "postcss",
        npm_deps: "",
        npm_dev_deps: "postcss autoprefixer postcss-nesting",
        category: "Preprocessors",
    },
    // ── None ──
    CssOption {
        label: "Plain CSS (no framework)",
        key: "none",
        npm_deps: "",
        npm_dev_deps: "",
        category: "None",
    },
];

pub fn select_css() -> anyhow::Result<(String, String, String)> {
    let theme = ColorfulTheme::default();
    let categories: Vec<&str> = {
        let mut cats = Vec::new();
        for opt in CSS_OPTIONS {
            if !cats.contains(&opt.category) {
                cats.push(opt.category);
            }
        }
        cats
    };

    println!(
        "\n  {}  {}\n",
        style("STYLING").cyan().bold(),
        style("Select CSS / UI framework").dim()
    );

    let cat_idx = Select::with_theme(&theme)
        .with_prompt("Select styling category")
        .items(&categories)
        .default(0)
        .interact()?;

    let selected_cat = categories[cat_idx];
    let filtered: Vec<&CssOption> = CSS_OPTIONS
        .iter()
        .filter(|c| c.category == selected_cat)
        .collect();
    let labels: Vec<&str> = filtered.iter().map(|c| c.label).collect();

    let css_idx = Select::with_theme(&theme)
        .with_prompt(format!("Select {} framework", selected_cat))
        .items(&labels)
        .default(0)
        .interact()?;

    let css = filtered[css_idx];
    Ok((
        css.key.to_string(),
        css.npm_deps.to_string(),
        css.npm_dev_deps.to_string(),
    ))
}

// ═══════════════════════════════════════════════════════════════
//  MAIN EXECUTE
// ═══════════════════════════════════════════════════════════════

pub async fn execute(name: &str, defaults: bool) -> anyhow::Result<()> {
    let project_path = Path::new(name);

    if project_path.exists() {
        anyhow::bail!("Directory '{}' already exists", name);
    }

    println!(
        "\n{} Creating new Syntara project: {}\n",
        style("✨").cyan().bold(),
        style(name).green().bold()
    );

    // ── Gather configuration ──
    let (
        db_type,
        db_driver,
        db_port,
        db_conn_string,
        crypto_mode,
        crypto_kem,
        crypto_sign,
        crypto_cipher,
        infra_mode,
        has_docker,
        has_terraform,
        has_ansible,
        has_k8s,
        css_framework,
        css_npm_deps,
        css_npm_dev_deps,
    ) = if defaults {
        (
            "postgres".into(),
            "postgres".into(),
            5432u16,
            "postgres://{user}:{pass}@{host}:{port}/{db}".into(),
            "pqc-mlkem1024-mldsa87".into(),
            "ml-kem-1024".into(),
            "ml-dsa-87".into(),
            "aes-256-gcm".into(),
            "fullstack".into(),
            true,
            true,
            true,
            false,
            "tailwind".into(),
            String::new(),
            "tailwindcss @tailwindcss/vite".into(),
        )
    } else {
        let (db_type, db_driver, db_port, db_conn_string) = select_database()?;
        let (crypto_mode, crypto_kem, crypto_sign, crypto_cipher) = select_crypto()?;
        let (infra_mode, has_docker, has_terraform, has_ansible, has_k8s) = select_infra()?;
        let (css_framework, css_npm_deps, css_npm_dev_deps) = select_css()?;
        (
            db_type,
            db_driver,
            db_port,
            db_conn_string,
            crypto_mode,
            crypto_kem,
            crypto_sign,
            crypto_cipher,
            infra_mode,
            has_docker,
            has_terraform,
            has_ansible,
            has_k8s,
            css_framework,
            css_npm_deps,
            css_npm_dev_deps,
        )
    };

    // `conn_string` above is a *display* pattern (e.g. "postgres://{user}:{pass}@{host}:{port}/{db}"),
    // not a real URL — substitute in the values this scaffold actually uses so
    // `.env`'s DB_CONNECTION_STRING is something a generated app can really connect with.
    let db_conn_string = if db_driver == "sqlite" {
        format!("sqlite://database/{name}.db")
    } else {
        db_conn_string
            .replace("{user}", "syntara")
            .replace("{pass}", "")
            .replace("{host}", "127.0.0.1")
            .replace("{port}", &db_port.to_string())
            .replace("{db}", name)
    };

    let total_steps: u64 = 12
        + if has_docker { 1 } else { 0 }
        + if has_terraform { 1 } else { 0 }
        + if has_ansible { 1 } else { 0 };

    let pb = ProgressBar::new(total_steps);
    pb.set_style(
        ProgressStyle::default_bar()
            .template("{spinner:.cyan} [{bar:30.cyan/dim}] {pos}/{len} {msg}")
            .unwrap()
            .progress_chars("█▓░"),
    );

    // ── Step 1: Create directory structure ──
    pb.set_message("Creating directory structure...");
    let dirs = [
        "src/app/http/controllers",
        "src/app/http/middleware",
        "src/app/http/requests",
        "src/app/models",
        "src/app/services",
        "src/app/events",
        "src/app/listeners",
        "src/app/jobs",
        "src/app/mail",
        "src/app/guards",
        "src/app/policies",
        "src/app/providers",
        "src/config",
        "src/routes",
        "src/bootstrap",
        "migrations",
        "src/database/seeders",
        "database/factories",
        "resources/views",
        "resources/css",
        "resources/js",
        "resources/lang",
        "public/css",
        "public/js",
        "public/images",
        "storage/app/uploads",
        "storage/logs",
        "storage/cache",
        "storage/framework/sessions",
        "storage/framework/views",
        "tests/unit",
        "tests/integration",
        "tests/e2e",
        "frontend/src/components",
        "frontend/src/pages",
        "frontend/src/layouts",
        "frontend/src/stores",
        "frontend/src/hooks",
        "frontend/src/utils",
        "frontend/src/types",
        "frontend/src/assets/css",
        "frontend/public",
    ];
    for dir in &dirs {
        fs::create_dir_all(project_path.join(dir))?;
    }
    pb.inc(1);

    // ── Step 2: Generate security keys ──
    pb.set_message("Generating security keys...");
    let app_key = generate_app_key();
    let jwt_secret = generate_secret(64);
    let session_secret = generate_secret(48);
    let csrf_secret = generate_secret(32);
    pb.inc(1);

    let data = ProjectData {
        project_name: name.to_string(),
        crate_name: name.replace('-', "_"),
        db_type: db_type.clone(),
        db_driver: db_driver.clone(),
        db_port,
        db_conn_string: db_conn_string.clone(),
        crypto_mode: crypto_mode.clone(),
        crypto_kem: crypto_kem.clone(),
        crypto_sign: crypto_sign.clone(),
        crypto_cipher: crypto_cipher.clone(),
        app_key,
        infra_mode: infra_mode.clone(),
        has_docker,
        has_terraform,
        has_ansible,
        has_k8s,
        css_framework: css_framework.clone(),
        css_npm_deps: css_npm_deps.clone(),
        css_npm_dev_deps: css_npm_dev_deps.clone(),
        app_port: 3000,
        jwt_secret,
        session_secret,
        csrf_secret,
    };

    // ── Step 3: Initialize template engine ──
    pb.set_message("Initializing template engine...");
    let engine = TemplateEngine::new()?;
    pb.inc(1);

    // ── Step 4: Write core project files ──
    pb.set_message("Writing project files...");
    for (template, output) in TemplateEngine::project_templates() {
        let content = engine
            .render(template, &data)
            .with_context(|| format!("Failed to render template: {}", template))?;
        let out_path = project_path.join(output);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }
        fs::write(&out_path, content)
            .with_context(|| format!("Failed to write: {}", out_path.display()))?;
    }
    pb.inc(2);

    // ── Step 5: Write backend app structure ──
    pb.set_message("Scaffolding backend architecture...");
    for (template, output) in TemplateEngine::backend_templates() {
        let content = engine
            .render(template, &data)
            .with_context(|| format!("Failed to render template: {}", template))?;
        let out_path = project_path.join(output);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }
        fs::write(&out_path, content)
            .with_context(|| format!("Failed to write: {}", out_path.display()))?;
    }
    pb.inc(2);

    // ── Step 6: Write frontend structure ──
    pb.set_message("Scaffolding frontend architecture...");
    for (template, output) in TemplateEngine::frontend_templates() {
        let content = engine
            .render(template, &data)
            .with_context(|| format!("Failed to render template: {}", template))?;
        let out_path = project_path.join(output);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }
        fs::write(&out_path, content)
            .with_context(|| format!("Failed to write: {}", out_path.display()))?;
    }
    pb.inc(1);

    // ── Step 7: Write resources & storage ──
    pb.set_message("Setting up resources & storage...");
    for (template, output) in TemplateEngine::resource_templates() {
        let content = engine
            .render(template, &data)
            .with_context(|| format!("Failed to render template: {}", template))?;
        let out_path = project_path.join(output);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }
        fs::write(&out_path, content)
            .with_context(|| format!("Failed to write: {}", out_path.display()))?;
    }
    for dir in &[
        "storage/app/uploads",
        "storage/logs",
        "storage/cache",
        "storage/framework/sessions",
        "storage/framework/views",
        "database/factories",
    ] {
        fs::write(project_path.join(dir).join(".gitkeep"), "")?;
    }
    pb.inc(1);

    // ── Step 8: Docker infrastructure ──
    if has_docker {
        pb.set_message("Generating Docker configuration...");
        fs::create_dir_all(project_path.join("docker"))
            .with_context(|| "Failed to create docker directory")?;
        for (template, output) in TemplateEngine::docker_templates() {
            let content = engine
                .render(template, &data)
                .with_context(|| format!("Failed to render template: {}", template))?;
            let out_path = project_path.join(output);
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
            }
            fs::write(&out_path, content)
                .with_context(|| format!("Failed to write: {}", out_path.display()))?;
        }
        pb.inc(1);
    }

    // ── Step 9: Terraform ──
    if has_terraform {
        pb.set_message("Generating Terraform infrastructure...");
        let tf_dirs = [
            "infra/terraform/modules/networking",
            "infra/terraform/modules/database",
            "infra/terraform/modules/app",
        ];
        for d in &tf_dirs {
            fs::create_dir_all(project_path.join(d))?;
        }
        for (template, output) in TemplateEngine::terraform_templates() {
            let content = engine.render(template, &data)?;
            let out_path = project_path.join(output);
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&out_path, content)?;
        }
        pb.inc(1);
    }

    // ── Step 10: Ansible ──
    if has_ansible {
        pb.set_message("Generating Ansible playbooks...");
        let ansible_dirs = [
            "infra/ansible/inventory",
            "infra/ansible/group_vars",
            "infra/ansible/roles/security/tasks",
            "infra/ansible/roles/app/tasks",
            "infra/ansible/roles/database/tasks",
            "infra/ansible/roles/monitoring/tasks",
        ];
        for d in &ansible_dirs {
            fs::create_dir_all(project_path.join(d))?;
        }
        for (template, output) in TemplateEngine::ansible_templates() {
            let content = engine.render(template, &data)?;
            let out_path = project_path.join(output);
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&out_path, content)?;
        }
        pb.inc(1);
    }

    // ── Step 11: Kubernetes ──
    if has_k8s {
        pb.set_message("Generating Kubernetes manifests...");
        let k8s_dirs = ["k8s/base", "k8s/overlays/dev", "k8s/overlays/prod"];
        for d in &k8s_dirs {
            fs::create_dir_all(project_path.join(d))?;
        }
        // K8s manifests are generated inline since we don't have templates yet
        let deployment = format!(
            "apiVersion: apps/v1\nkind: Deployment\nmetadata:\n  name: {}\n  labels:\n    app: {}\nspec:\n  replicas: 2\n  selector:\n    matchLabels:\n      app: {}\n  template:\n    metadata:\n      labels:\n        app: {}\n    spec:\n      containers:\n      - name: {}\n        image: {}:latest\n        ports:\n        - containerPort: {}\n        env:\n        - name: SYNTARA_ENV\n          value: production\n",
            name, name, name, name, name, name, data.app_port
        );
        fs::write(project_path.join("k8s/base/deployment.yaml"), &deployment)?;

        let service = format!(
            "apiVersion: v1\nkind: Service\nmetadata:\n  name: {}\nspec:\n  selector:\n    app: {}\n  ports:\n  - port: 80\n    targetPort: {}\n  type: ClusterIP\n",
            name, name, data.app_port
        );
        fs::write(project_path.join("k8s/base/service.yaml"), &service)?;

        let kustomization = format!(
            "apiVersion: kustomize.config.k8s.io/v1beta1\nkind: Kustomization\nresources:\n  - deployment.yaml\n  - service.yaml\ncommonLabels:\n  app: {}\n",
            name
        );
        fs::write(
            project_path.join("k8s/base/kustomization.yaml"),
            &kustomization,
        )?;
    }
    pb.inc(1);

    // ── Step 12: Initialize git ──
    pb.set_message("Initializing git repository...");
    let _ = Command::new("git")
        .arg("init")
        .current_dir(project_path)
        .output();
    pb.inc(1);

    // ── Step 13: Finalize ──
    pb.set_message("Finalizing...");
    let env_content = fs::read_to_string(project_path.join(".env"))
        .with_context(|| format!("Failed to read {}", project_path.join(".env").display()))?;
    let env_example: String = env_content
        .lines()
        .map(|line| {
            if let Some(key) = line.split('=').next() {
                match key {
                    "APP_KEY" | "JWT_SECRET" | "SESSION_SECRET" | "CSRF_SECRET" => {
                        format!("{}=", key)
                    }
                    _ => line.to_string(),
                }
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(project_path.join(".env.example"), env_example).with_context(|| {
        format!(
            "Failed to write {}",
            project_path.join(".env.example").display()
        )
    })?;
    pb.inc(1);

    pb.finish_and_clear();

    // ═══════════════════════════════════════════════════════════
    //  SUCCESS OUTPUT
    // ═══════════════════════════════════════════════════════════

    println!();
    println!(
        "  {} Project {} created successfully!\n",
        style("✅").green().bold(),
        style(name).green().bold()
    );

    println!("  {}  Configuration:", style("⚙").cyan());
    println!(
        "     Database:       {} ({})",
        style(&db_type).cyan(),
        style(&db_driver).dim()
    );
    println!("     Crypto:         {}", style(&crypto_mode).cyan());
    println!("       KEM:          {}", style(&crypto_kem).dim());
    println!("       Signature:    {}", style(&crypto_sign).dim());
    println!("       Cipher:       {}", style(&crypto_cipher).dim());
    println!("     Infrastructure: {}", style(&infra_mode).cyan());
    if has_k8s {
        println!("       Kubernetes:   {}", style("enabled").green());
    }
    println!("     CSS Framework:  {}", style(&css_framework).cyan());
    println!();

    println!("  {}  Project Structure:", style("📁").cyan());
    println!("     src/app/           Application code (controllers, models, services)");
    println!("     src/config/        Configuration files");
    println!("     src/routes/        Route definitions (web.rs, api.rs)");
    println!("     src/bootstrap/     Application bootstrapping");
    println!("     database/          Migrations, seeders, factories");
    println!("     resources/         Views, CSS, JS, translations");
    println!("     public/            Static assets served directly");
    println!("     storage/           Logs, cache, uploads");
    println!("     tests/             Unit, integration, e2e tests");
    println!("     frontend/          SPA frontend (Vite-powered)");
    if has_docker {
        println!("     docker/            Docker configuration");
    }
    if has_terraform {
        println!("     infra/terraform/   Cloud infrastructure");
    }
    if has_ansible {
        println!("     infra/ansible/     Server provisioning");
    }
    if has_k8s {
        println!("     k8s/               Kubernetes manifests");
    }
    println!();

    println!("  {}  Get started:", style("🚀").cyan());
    println!("     cd {}", name);
    if has_docker {
        println!("     make dev                              Start with Docker (hot reload)");
    }
    println!("     syntara serve                         Start dev server");
    println!("     cd frontend && npm install && npm run dev   Start frontend");
    println!();

    println!("  {}  Generate code:", style("🔧").cyan());
    println!("     syntara generate controller <name>    app/http/controllers/");
    println!("     syntara generate model <name>         app/models/");
    println!("     syntara generate service <name>       app/services/");
    println!("     syntara generate resource <name>      Full CRUD (6 files)");
    println!("     syntara generate migration <name>     migrations/");
    println!();

    Ok(())
}

fn generate_app_key() -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let key: Vec<u8> = (0..32).map(|_| rng.gen::<u8>()).collect();
    format!("syntara:{}", base64_encode(&key))
}

fn generate_secret(bytes: usize) -> String {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let key: Vec<u8> = (0..bytes).map(|_| rng.gen::<u8>()).collect();
    base64_encode(&key)
}

fn base64_encode(data: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::templates::{ProjectData, TemplateEngine};

    fn test_data(css: &str) -> ProjectData {
        ProjectData {
            project_name: "test-app".into(),
            crate_name: "test_app".into(),
            db_type: "postgres".into(),
            db_driver: "postgres".into(),
            db_port: 5432,
            db_conn_string: "postgres://u:p@h:5432/db".into(),
            crypto_mode: "pqc-mlkem1024-mldsa87".into(),
            crypto_kem: "ml-kem-1024".into(),
            crypto_sign: "ml-dsa-87".into(),
            crypto_cipher: "aes-256-gcm".into(),
            app_key: "syntara:test".into(),
            app_port: 3000,
            jwt_secret: "jwt_test".into(),
            session_secret: "session_test".into(),
            csrf_secret: "csrf_test".into(),
            infra_mode: "fullstack".into(),
            has_docker: true,
            has_terraform: true,
            has_ansible: true,
            has_k8s: false,
            css_framework: css.into(),
            css_npm_deps: String::new(),
            css_npm_dev_deps: String::new(),
        }
    }

    #[test]
    fn all_css_frameworks_render_all_templates() {
        let css_keys: Vec<&str> = CSS_OPTIONS.iter().map(|o| o.key).collect();
        let engine = TemplateEngine::new().expect("template engine init");

        for css in &css_keys {
            let data = test_data(css);
            for (tmpl, out) in TemplateEngine::project_templates() {
                engine
                    .render(tmpl, &data)
                    .unwrap_or_else(|e| panic!("[{}] {}: {}", css, out, e));
            }
            for (tmpl, out) in TemplateEngine::backend_templates() {
                engine
                    .render(tmpl, &data)
                    .unwrap_or_else(|e| panic!("[{}] {}: {}", css, out, e));
            }
            for (tmpl, out) in TemplateEngine::frontend_templates() {
                engine
                    .render(tmpl, &data)
                    .unwrap_or_else(|e| panic!("[{}] {}: {}", css, out, e));
            }
            for (tmpl, out) in TemplateEngine::resource_templates() {
                engine
                    .render(tmpl, &data)
                    .unwrap_or_else(|e| panic!("[{}] {}: {}", css, out, e));
            }
            for (tmpl, out) in TemplateEngine::docker_templates() {
                engine
                    .render(tmpl, &data)
                    .unwrap_or_else(|e| panic!("[{}] {}: {}", css, out, e));
            }
            for (tmpl, out) in TemplateEngine::terraform_templates() {
                engine
                    .render(tmpl, &data)
                    .unwrap_or_else(|e| panic!("[{}] {}: {}", css, out, e));
            }
            for (tmpl, out) in TemplateEngine::ansible_templates() {
                engine
                    .render(tmpl, &data)
                    .unwrap_or_else(|e| panic!("[{}] {}: {}", css, out, e));
            }
        }
    }

    #[test]
    fn all_database_drivers_render() {
        let dbs = [
            "postgres",
            "mysql",
            "sqlite",
            "mongodb",
            "redis",
            "duckdb",
            "leveldb",
            "rocksdb",
            "lmdb",
            "berkeleydb",
        ];
        let engine = TemplateEngine::new().expect("template engine init");

        for db in &dbs {
            let mut data = test_data("tailwind");
            data.db_driver = db.to_string();
            data.db_type = db.to_string();
            for (tmpl, out) in TemplateEngine::project_templates() {
                engine
                    .render(tmpl, &data)
                    .unwrap_or_else(|e| panic!("[{}] {}: {}", db, out, e));
            }
        }
    }
}
