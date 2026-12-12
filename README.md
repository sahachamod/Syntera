<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=700&size=40&pause=1000&color=6C63FF&center=true&vCenter=true&multiline=true&repeat=true&width=800&height=100&lines=%E2%9C%A8+SYNTARA+FRAMEWORK+%E2%9C%A8;Build+the+future.+Securely." alt="Syntara Framework" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Post--Quantum-ML--KEM--1024-6C63FF?style=for-the-badge" alt="Post-Quantum" />
  <img src="https://img.shields.io/badge/Databases-100+-00C853?style=for-the-badge" alt="Databases" />
  <img src="https://img.shields.io/badge/Crypto_Modes-18-FF6B6B?style=for-the-badge" alt="Crypto Modes" />
  <img src="https://img.shields.io/badge/Infra_Modes-30+-FFA000?style=for-the-badge" alt="Infra Modes" />
  <img src="https://img.shields.io/badge/License-MIT-blue?style=for-the-badge" alt="License" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.2.0-6C63FF?style=flat-square" alt="Version" />
  <img src="https://img.shields.io/badge/build-passing-brightgreen?style=flat-square" alt="Build" />
  <img src="https://img.shields.io/badge/crates-5-purple?style=flat-square" alt="Crates" />
  <img src="https://img.shields.io/badge/CLI_Commands-21+-orange?style=flat-square" alt="CLI Commands" />
  <img src="https://img.shields.io/badge/templates-48+-orange?style=flat-square" alt="Templates" />
</p>

<br/>

<p align="center">
  <b>A production-grade, security-first full-stack web framework for Rust</b><br/>
  <sub>100+ databases &bull; 18 crypto modes (Post-Quantum / Classical / Hybrid) &bull; 30+ infrastructure modes &bull; Laravel-inspired DX</sub>
</p>

---

## Overview

**Syntara** is a batteries-included Rust web framework that ships with everything you need to build, deploy, and secure modern applications. Inspired by the developer experience of **Laravel** and **NestJS**, powered by Rust's performance and safety guarantees.

```
 Syntara Framework
 ==================

   syntara-cli          syntara-core          syntara-crypto
  +---------------+    +------------------+   +---------------------+
  | 21 CLI cmds   |    | Axum HTTP        |   | ML-KEM-1024 KEM     |
  | 48 Templates  |--->| JWT Auth         |-->| ML-DSA-87 Sigs      |
  | Code Gen      |    | RBAC Guards      |   | SLH-DSA-SHAKE       |
  | 100+ DBs      |    | Rate Limiting    |   | AES-256-GCM         |
  | 18 Crypto     |    | Email (Lettre)   |   | ChaCha20-Poly1305   |
  | 30+ Infra     |    | Prelude DX       |   | Ed25519 / X25519    |
  +---------------+    +------------------+   | Hybrid PQ+Classical |
                              |               +---------------------+
                       +------------------+   +-------------------+
                       | syntara-orm      |   | syntara-macros    |
                       |------------------|   |-------------------|
                       | 100+ databases   |   | #[controller]     |
                       | 9 categories     |   | #[model]          |
                       | Auto conn string |   | #[get/post/put]   |
                       | Pool management  |   | #[derive(Dto)]    |
                       +------------------+   +-------------------+
```

---

## Installation

### One command — installs everything

```bash
curl -sSf https://raw.githubusercontent.com/sahachamod/Syntera/main/install.sh | sh
```

That single line handles **everything** automatically:

| Step | What it does |
|------|-------------|
| 1 | Detects your OS and architecture |
| 2 | Installs **Rust** if not already installed (via rustup) |
| 3 | Downloads the **Syntara CLI** pre-built binary (or builds from source) |
| 4 | Adds `syntara` to your PATH |
| 5 | Verifies the installation |

**Works on:** Linux (x86_64, ARM64), macOS (Intel, Apple Silicon), Windows (Git Bash / WSL)

```
  ╔══════════════════════════════════════════════════╗
  ║  Syntara Framework — Complete Setup              ║
  ║  Post-quantum secure. 100+ databases.            ║
  ╚══════════════════════════════════════════════════╝

  [1/3] Checking Rust toolchain...
    ok   Rust 1.83.0 already installed

  [2/3] Installing Syntara CLI...
    ok   Syntara CLI v0.2.0 installed (pre-built binary)

  [3/3] Verifying installation...
    ok   syntara is available in PATH

  ══════════════════════════════════════════════════
    Installation complete!
  ══════════════════════════════════════════════════

    syntara new my-app
    cd my-app
    syntara serve
```

<details>
<summary><b>Other installation methods</b></summary>

#### Cargo Install (if you already have Rust)

```bash
cargo install --git https://github.com/sahachamod/Syntera.git syntara-cli
```

#### Download Binary (manual)

Pre-built binaries for every release on the [Releases page](https://github.com/sahachamod/Syntera/releases):

| Platform | Binary |
|----------|--------|
| Linux x86_64 | `syntara-x86_64-unknown-linux-gnu.tar.gz` |
| Linux x86_64 (static) | `syntara-x86_64-unknown-linux-musl.tar.gz` |
| Linux ARM64 | `syntara-aarch64-unknown-linux-gnu.tar.gz` |
| macOS Intel | `syntara-x86_64-apple-darwin.tar.gz` |
| macOS Apple Silicon | `syntara-aarch64-apple-darwin.tar.gz` |
| Windows x86_64 | `syntara-x86_64-pc-windows-msvc.zip` |

```bash
tar xzf syntara-x86_64-unknown-linux-gnu.tar.gz
sudo mv syntara /usr/local/bin/
```

#### Windows (PowerShell)

```powershell
cargo install --git https://github.com/sahachamod/Syntera.git syntara-cli
```

</details>

### Verify

```bash
syntara --version
syntara doctor
```

---

## Quick Start

```bash
# Create a new project (interactive — choose DB, crypto, infra)
syntara new my-app

# Or create with recommended defaults (PostgreSQL + ML-KEM-1024 + Full Stack)
syntara new my-app --defaults

# Navigate and serve
cd my-app
syntara serve
```

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&size=16&pause=1000&color=00C853&center=true&vCenter=true&width=600&lines=Server+running+on+http://127.0.0.1:3000;Post-quantum+crypto:+ML--KEM--1024+%2B+ML--DSA--87;Environment:+development" alt="Server Running" />
</p>

### Use as a library dependency

```toml
# Cargo.toml
[dependencies]
syntara-core   = { git = "https://github.com/sahachamod/Syntera.git", branch = "main" }
syntara-crypto = { git = "https://github.com/sahachamod/Syntera.git", branch = "main" }
syntara-orm    = { git = "https://github.com/sahachamod/Syntera.git", branch = "main" }
```

```rust
// Single import gives you everything
use syntara_core::prelude::*;
```

---

## Database Support (100+)

Syntara supports **100+ databases** across **9 categories**. The CLI generates the right connection strings, driver configs, ports, and `.env` settings automatically.

<details open>
<summary><h3>Relational Databases (SQL)</h3></summary>

| Database | Driver | Default Port |
|----------|--------|-------------|
| **PostgreSQL** | `postgres` | 5432 |
| **MySQL** | `mysql` | 3306 |
| **MariaDB** | `mysql` | 3306 |
| **SQLite** | `sqlite` | embedded |
| **Microsoft SQL Server** | `mssql` | 1433 |
| **Oracle Database** | `oracle` | 1521 |
| **IBM Db2** | `db2` | 50000 |
| **CockroachDB** | `postgres` | 26257 |
| **TiDB** | `mysql` | 4000 |
| **YugabyteDB** | `postgres` | 5433 |
| **Amazon Aurora** (PG/MySQL) | `postgres`/`mysql` | 5432/3306 |
| **SAP HANA** | `saphana` | 30015 |
| **Firebird** | `firebird` | 3050 |
| **H2 Database** | `h2` | 9092 |
| **Apache Derby** | `derby` | 1527 |
| **Informix** | `informix` | 9088 |
| **Sybase ASE** | `sybase` | 5000 |
| **Teradata** | `teradata` | 1025 |
| **Vertica** | `vertica` | 5433 |
| **SingleStore (MemSQL)** | `mysql` | 3306 |

</details>

<details>
<summary><h3>NoSQL / Document Databases</h3></summary>

| Database | Driver | Default Port |
|----------|--------|-------------|
| **MongoDB** | `mongodb` | 27017 |
| **CouchDB** | `couchdb` | 5984 |
| **Couchbase** | `couchbase` | 8091 |
| **RavenDB** | `ravendb` | 8080 |
| **FerretDB** | `mongodb` | 27017 |
| **Amazon DocumentDB** | `mongodb` | 27017 |
| **MarkLogic** | `marklogic` | 8000 |
| **Azure Cosmos DB** (MongoDB API) | `mongodb` | 10255 |
| **Google Cloud Firestore** | `firestore` | cloud |

</details>

<details>
<summary><h3>Key-Value Databases</h3></summary>

| Database | Driver | Default Port |
|----------|--------|-------------|
| **Redis** | `redis` | 6379 |
| **Amazon DynamoDB** | `dynamodb` | cloud |
| **Aerospike** | `aerospike` | 3000 |
| **LevelDB** | `leveldb` | embedded |
| **RocksDB** | `rocksdb` | embedded |
| **FoundationDB** | `foundationdb` | 4500 |
| **etcd** | `etcd` | 2379 |
| **Hazelcast** | `hazelcast` | 5701 |
| **Riak KV** | `riak` | 8098 |
| **Berkeley DB** | `berkeleydb` | embedded |

</details>

<details>
<summary><h3>Graph Databases</h3></summary>

| Database | Driver | Default Port |
|----------|--------|-------------|
| **Neo4j** | `neo4j` | 7687 |
| **Amazon Neptune** | `neptune` | 8182 |
| **ArangoDB** | `arangodb` | 8529 |
| **JanusGraph** | `janusgraph` | 8182 |
| **TigerGraph** | `tigergraph` | 9000 |
| **Dgraph** | `dgraph` | 9080 |
| **Memgraph** | `neo4j` | 7687 |
| **OrientDB** | `orientdb` | 2424 |
| **TypeDB** | `typedb` | 1729 |
| **NebulaGraph** | `nebulagraph` | 9669 |

</details>

<details>
<summary><h3>Time-Series Databases</h3></summary>

| Database | Driver | Default Port |
|----------|--------|-------------|
| **InfluxDB** | `influxdb` | 8086 |
| **TimescaleDB** | `postgres` | 5432 |
| **QuestDB** | `postgres` | 8812 |
| **VictoriaMetrics** | `victoriametrics` | 8428 |
| **Prometheus** | `prometheus` | 9090 |
| **Apache IoTDB** | `iotdb` | 6667 |
| **TDengine** | `tdengine` | 6030 |
| **OpenTSDB** | `opentsdb` | 4242 |
| **Graphite** | `graphite` | 2003 |
| **M3DB** | `m3db` | 7201 |

</details>

<details>
<summary><h3>Search & Analytics Databases</h3></summary>

| Database | Driver | Default Port |
|----------|--------|-------------|
| **Elasticsearch** | `elasticsearch` | 9200 |
| **OpenSearch** | `opensearch` | 9200 |
| **Apache Solr** | `solr` | 8983 |
| **ClickHouse** | `clickhouse` | 8123 |
| **Apache Druid** | `druid` | 8888 |
| **Apache Pinot** | `pinot` | 9000 |
| **Snowflake** | `snowflake` | 443 |
| **Google BigQuery** | `bigquery` | cloud |
| **Amazon Redshift** | `postgres` | 5439 |
| **Databricks** | `databricks` | 443 |
| **DuckDB** | `duckdb` | embedded |

</details>

<details>
<summary><h3>Cloud-Managed Databases</h3></summary>

| Database | Driver | Default Port |
|----------|--------|-------------|
| **Amazon RDS** (PG/MySQL) | `postgres`/`mysql` | 5432/3306 |
| **Azure SQL Database** | `mssql` | 1433 |
| **Azure Cosmos DB** (SQL API) | `cosmosdb` | 443 |
| **Google Cloud SQL** | `postgres` | 5432 |
| **Google Cloud Spanner** | `spanner` | cloud |
| **Oracle Autonomous Database** | `oracle` | 1522 |
| **MongoDB Atlas** | `mongodb` | 27017 |
| **Supabase** | `postgres` | 5432 |
| **Neon** (Serverless PG) | `postgres` | 5432 |
| **PlanetScale** | `mysql` | 3306 |
| **CockroachDB Cloud** | `postgres` | 26257 |
| **Aiven** | `postgres` | 5432 |

</details>

<details>
<summary><h3>Embedded & Legacy Databases</h3></summary>

**Embedded:** SQLite, DuckDB, RocksDB, LevelDB, LMDB, Realm, Berkeley DB, PouchDB

**Legacy & Enterprise:** IBM IMS, Sybase IQ, Ingres, ADABAS, InterSystems IRIS, Apache Cassandra, ScyllaDB, RethinkDB

</details>

---

## Cryptography (18 Modes)

Syntara ships with **18 cryptography configurations** across 4 categories. Every mode includes KEM (key encapsulation), digital signatures, and symmetric encryption.

<div align="center">

```
╔══════════════════════════════════════════════════════════════════════╗
║                       SYNTARA CRYPTO SUITE                          ║
╠══════════════════════════════════════════════════════════════════════╣
║                                                                      ║
║  POST-QUANTUM (NIST Standardized)                                    ║
║  ├── ML-KEM-1024 + ML-DSA-87 .................. [Recommended]       ║
║  ├── ML-KEM-768  + ML-DSA-65 .................. Level 3             ║
║  ├── ML-KEM-512  + ML-DSA-44 .................. Level 1             ║
║  ├── SLH-DSA-SHAKE-256f ....................... Fast signatures     ║
║  └── SLH-DSA-SHAKE-256s ....................... Small signatures    ║
║                                                                      ║
║  CLASSICAL                                                           ║
║  ├── AES-256-GCM + Ed25519 .................... Fast & standard     ║
║  ├── AES-256-GCM + ECDSA P-384 ................ NIST curves        ║
║  ├── AES-256-GCM + RSA-4096 ................... Legacy compat      ║
║  ├── ChaCha20-Poly1305 + Ed25519 .............. Mobile-optimized   ║
║  └── AES-256-GCM + X25519 ..................... Key agreement      ║
║                                                                      ║
║  HYBRID (Post-Quantum + Classical)                                   ║
║  ├── ML-KEM-1024 + X25519 ..................... Dual KEM            ║
║  ├── ML-KEM-768  + X25519 ..................... Balanced            ║
║  ├── ML-KEM-1024 + X25519 + AES-256-GCM ....... Triple layer      ║
║  ├── ML-DSA-87   + Ed25519 .................... Dual signatures    ║
║  └── SLH-DSA     + Ed25519 .................... Hash-based hybrid  ║
║                                                                      ║
║  ADVANCED                                                            ║
║  ├── AES-256-GCM + ML-KEM-1024 + ML-DSA-87 ... Full PQ suite      ║
║  ├── XChaCha20-Poly1305 + ML-KEM-1024 ......... Extended nonce     ║
║  └── ChaCha20-Poly1305 + ML-KEM-768 + ML-DSA-65  Balanced PQ      ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

</div>

> **Why Post-Quantum?** NIST has standardized ML-KEM (Kyber) and ML-DSA (Dilithium) as quantum-resistant algorithms. Syntara defaults to the highest security level (ML-KEM-1024 + ML-DSA-87), protecting against both classical and quantum threats.

---

## Infrastructure Modes (30+)

<div align="center">

```
╔══════════════════════════════════════════════════════════════════════╗
║                     INFRASTRUCTURE MODES                             ║
╠══════════════════════════════════════════════════════════════════════╣
║                                                                      ║
║  FULL AUTOMATION                                                     ║
║  > Full Stack (Docker + Terraform + Ansible)       [Recommended]    ║
║    Enterprise Stack (Kubernetes + Terraform + Ansible)              ║
║    Cloud Native (Terraform + Kubernetes + Helm)                     ║
║    GitOps (Kubernetes + ArgoCD + Helm)                               ║
║                                                                      ║
║  CONTAINERIZATION                                                    ║
║    Docker Only                 Podman + Podman Compose               ║
║    Docker Compose              Containerd / OCI Runtime              ║
║    Kubernetes (Self-Managed)   K3s (Lightweight K8s)                ║
║    Minikube (Local K8s)                                              ║
║                                                                      ║
║  CLOUD INFRASTRUCTURE                                                ║
║    AWS (Terraform + Ansible)   Google Cloud (TF + Ansible)          ║
║    Microsoft Azure (TF + Ans)  Multi-Cloud (AWS+Azure+GCP)         ║
║    DigitalOcean (TF + Ansible) OpenStack                            ║
║                                                                      ║
║  CONFIGURATION MANAGEMENT                                            ║
║    Ansible Only     Terraform Only     Pulumi                       ║
║    OpenTofu         Chef / Puppet                                   ║
║                                                                      ║
║  SERVER DEPLOYMENT                                                   ║
║    Manual (No containers)   Linux Bare Metal   Linux VPS            ║
║    Windows Server           Nginx + Systemd                         ║
║                                                                      ║
║  DEVELOPMENT & TESTING                                               ║
║    Local Development   Vagrant (VMs)   Multipass   Hybrid           ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

</div>

Each mode auto-generates the appropriate:
- **Docker**: Dockerfile, Compose, Nginx config, Makefile
- **Terraform**: VPC, subnets, database, app service, ALB, TLS
- **Ansible**: Security hardening, database setup, app deployment, monitoring
- **Kubernetes**: Deployments, Services, Kustomize overlays (dev/prod)

---

## Project Scaffolding

<div align="center">

```
 ╔══════════════════════════════════════════════════════════════════════╗
 ║                                                                      ║
 ║   $ syntara new my-awesome-app                                       ║
 ║                                                                      ║
 ║   ✨ Creating new Syntara project: my-awesome-app                    ║
 ║                                                                      ║
 ║   ? Select database category:                                        ║
 ║     > Relational (SQL)         Key-Value                             ║
 ║       NoSQL (Document)         Time-Series                           ║
 ║       Graph                    Search & Analytics                    ║
 ║       Cloud-Managed            Embedded                              ║
 ║       Legacy & Enterprise                                            ║
 ║                                                                      ║
 ║   ? Select Relational (SQL) database:                                ║
 ║     > PostgreSQL [Recommended]   CockroachDB                         ║
 ║       MySQL                      TiDB                                ║
 ║       MariaDB                    YugabyteDB                          ║
 ║       SQLite                     Amazon Aurora                       ║
 ║       Microsoft SQL Server       SAP HANA                            ║
 ║       Oracle Database            ... 10 more                         ║
 ║                                                                      ║
 ║   ? Select cryptography category:                                    ║
 ║     > POST-QUANTUM    CLASSICAL    HYBRID    ADVANCED                ║
 ║                                                                      ║
 ║   ? Select POST-QUANTUM algorithm:                                   ║
 ║     > ML-KEM-1024 + ML-DSA-87 [Recommended]                         ║
 ║       ML-KEM-768  + ML-DSA-65                                        ║
 ║       ML-KEM-512  + ML-DSA-44                                        ║
 ║       SLH-DSA-SHAKE-256f                                             ║
 ║       SLH-DSA-SHAKE-256s                                             ║
 ║                                                                      ║
 ║   ? Select infrastructure category:                                  ║
 ║     > Full Automation    Cloud Infrastructure                        ║
 ║       Containerization   Configuration Management                    ║
 ║       Server Deployment  Development & Testing                       ║
 ║                                                                      ║
 ║   ████████████████████████████████████████ 100%                      ║
 ║                                                                      ║
 ║   ✅ Project my-awesome-app created successfully!                     ║
 ║                                                                      ║
 ║   ⚙  Configuration:                                                  ║
 ║      Database:       postgres (postgres)                              ║
 ║      Crypto:         pqc-mlkem1024-mldsa87                            ║
 ║        KEM:          ml-kem-1024                                      ║
 ║        Signature:    ml-dsa-87                                        ║
 ║        Cipher:       aes-256-gcm                                      ║
 ║      Infrastructure: fullstack                                        ║
 ║                                                                      ║
 ╚══════════════════════════════════════════════════════════════════════╝
```

</div>

---

## CLI Commands

<div align="center">

| Command | Description |
|---------|-------------|
| `syntara new <name>` | Create a new project with interactive setup |
| `syntara new <name> --defaults` | Create with recommended defaults |
| `syntara generate <type> <name>` | Generate components (18 types) |
| `syntara serve` | Start development server with hot-reload |
| `syntara build` | Compile optimized production binary |
| `syntara test` | Run test suite |
| `syntara db migrate` | Run pending database migrations |
| `syntara db seed` | Seed database with test data |
| `syntara db rollback` | Rollback last migration |
| `syntara routes` | List all registered routes |
| `syntara crypto generate-keypair` | Generate encryption keypairs |
| `syntara crypto hash` | Hash a password |
| `syntara crypto encrypt` | Encrypt data |
| `syntara key generate` | Generate new application key |
| `syntara doctor` | Run health check |
| `syntara infra docker-up` | Start Docker containers |
| `syntara infra tf-plan` | Preview Terraform changes |
| `syntara infra ansible-deploy` | Deploy via Ansible |
| `syntara deploy` | Production deployment |
| `syntara env` | Manage environment variables |
| `syntara lint` | Lint project code |

</div>

### Generate Types (18)

```
controller   model       migration   middleware   service    guard
dto          validator   event       listener     job        mail
channel      test        seed        module       resource   policy
```

---

## Project Structure (Laravel-Inspired)

```
my-app/
├── Cargo.toml                        # Dependencies & build config
├── syntara.toml                      # Framework configuration
├── .env                              # Environment variables
│
├── src/                              # ── Rust Source (compiled) ──
│   ├── main.rs                       # Entry point
│   ├── lib.rs                        # Library root
│   │
│   ├── app/                          # ← Laravel's app/
│   │   ├── http/
│   │   │   ├── controllers/          # Request handlers
│   │   │   ├── middleware/           # HTTP middleware
│   │   │   └── requests/            # Form validation DTOs
│   │   ├── models/                   # Eloquent-style models
│   │   ├── services/                 # Business logic layer
│   │   ├── events/                   # Domain events
│   │   ├── listeners/                # Event listeners
│   │   ├── jobs/                     # Background/queued jobs
│   │   ├── mail/                     # Mailable classes
│   │   ├── guards/                   # Auth guards
│   │   ├── policies/                 # Authorization policies
│   │   └── providers/                # Service providers
│   │
│   ├── config/                       # ← Laravel's config/
│   │   ├── app.rs      database.rs   auth.rs
│   │   ├── crypto.rs   mail.rs       cors.rs
│   │
│   ├── routes/                       # ← Laravel's routes/
│   │   ├── web.rs                    # Web routes (session, CSRF)
│   │   └── api.rs                    # API routes (stateless, JWT)
│   │
│   └── bootstrap/                    # ← Laravel's bootstrap/
│       └── app.rs                    # Application bootstrapping
│
├── database/                         # Migrations, seeders, factories
├── resources/                        # Views, CSS, JS, translations
├── public/                           # Static assets
├── storage/                          # Logs, cache, uploads
├── tests/                            # Unit, integration, e2e tests
├── frontend/                         # SPA frontend (Vite)
│
├── docker/                           # Docker configs (if selected)
├── infra/                            # Terraform + Ansible (if selected)
│   ├── terraform/
│   └── ansible/
├── k8s/                              # Kubernetes manifests (if selected)
│   ├── base/
│   └── overlays/
└── Makefile
```

---

## Code Examples

### App Bootstrap (using Prelude)

```rust
use syntara_core::prelude::*;

pub async fn create_app() -> Router {
    let config = Config::load();
    let state = AppState::new(config.clone());

    SyntaraRouter::new()
        .route("/", get(home_controller::index))
        .route("/health", get(health_controller::check))
        .nest("/api", api_routes())
        .with_state(state)
}
```

### Controller

```rust
use syntara_core::prelude::*;

pub async fn index() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "framework": "Syntara",
        "crypto": "ML-KEM-1024 + ML-DSA-87"
    }))
}
```

### Post-Quantum Encryption

```rust
use syntara_crypto::pqc::{PqcKem, PqcSigner};

// Generate quantum-resistant keypair
let (public_key, secret_key) = PqcKem::keypair();

// Encapsulate a shared secret
let (ciphertext, shared_secret) = PqcKem::encapsulate(&public_key)?;

// Sign with ML-DSA-87
let (sign_pk, sign_sk) = PqcSigner::keypair();
let signature = PqcSigner::sign(b"important data", &sign_sk)?;
assert!(PqcSigner::verify(b"important data", &signature, &sign_pk)?);
```

---

## Generated Configuration

When you run `syntara new`, the CLI generates fully configured files:

### `.env`
```env
DB_DRIVER=postgres
DB_TYPE=postgres
DB_CONNECTION_STRING=postgres://{user}:{pass}@{host}:{port}/{db}
DB_HOST=127.0.0.1
DB_PORT=5432

CRYPTO_MODE=pqc-mlkem1024-mldsa87
CRYPTO_KEM=ml-kem-1024
CRYPTO_SIGN=ml-dsa-87
CRYPTO_CIPHER=aes-256-gcm
```

### `syntara.toml`
```toml
[database]
type = "postgres"
driver = "postgres"
host = "127.0.0.1"
port = 5432

[crypto]
mode = "pqc-mlkem1024-mldsa87"
kem = "ml-kem-1024"
sign = "ml-dsa-87"
cipher = "aes-256-gcm"
```

---

## Framework Architecture

<div align="center">

| Crate | Purpose |
|-------|---------|
| **syntara-cli** | CLI tool: project scaffolding, code generation, 21 commands |
| **syntara-core** | HTTP framework: Axum, JWT auth, RBAC, rate limiting, email |
| **syntara-crypto** | Cryptography: ML-KEM, ML-DSA, SLH-DSA, AES, ChaCha20, Ed25519 |
| **syntara-orm** | Database: multi-driver ORM, migrations, query builder |
| **syntara-macros** | Proc macros: `#[controller]`, `#[model]`, `#[guard]`, derive macros |

</div>

---

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

---

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&size=14&pause=1000&color=6C63FF&center=true&vCenter=true&width=600&lines=Built+with+%E2%9D%A4%EF%B8%8F+and+Rust+%F0%9F%A6%80;Quantum-resistant+by+default+%F0%9F%94%90;100%2B+databases.+18+crypto+modes.+30%2B+infra+modes.;Ship+faster.+Stay+secure.+%F0%9F%9A%80" alt="Footer" />
</p>

<p align="center">
  <a href="https://github.com/sahachamod/Syntera/stargazers">
    <img src="https://img.shields.io/github/stars/sahachamod/Syntera?style=social" alt="Stars" />
  </a>
  <a href="https://github.com/sahachamod/Syntera/network/members">
    <img src="https://img.shields.io/github/forks/sahachamod/Syntera?style=social" alt="Forks" />
  </a>
</p>
