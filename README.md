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

### Linux / macOS — single command

```bash
curl -sSf https://raw.githubusercontent.com/sahachamod/Syntera/main/install.sh | sh
```

### Windows — single command (PowerShell as Admin)

```powershell
irm https://raw.githubusercontent.com/sahachamod/Syntera/main/install.ps1 | iex
```

### What it does (both platforms)

| Step | What it installs & configures |
|------|-------------------------------|
| 1 | **System build tools** — gcc/make (Linux) or Visual Studio Build Tools (Windows) |
| 2 | **Rust toolchain** — rustc + cargo via rustup |
| 3 | **Syntara CLI** — pre-built binary or compiled from source |
| 4 | **Environment variables** — `SYNTARA_HOME`, `SYNTARA_ENV`, cargo bin in `PATH` |
| 5 | **Verification** — confirms everything works |

The installer auto-detects your Linux distro (Ubuntu/Debian, Fedora/RHEL, Arch, openSUSE, Alpine) and installs the right packages. On Windows it handles Visual Studio Build Tools + Rust + environment variables automatically.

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

### Core Commands

| Command | Description |
|---------|-------------|
| `syntara new <name>` | Create a new project (interactive setup) |
| `syntara new <name> --defaults` | Create with recommended defaults |
| `syntara serve` | Start development server (default port 3000) |
| `syntara serve --port 8080` | Start on custom port |
| `syntara build` | Compile optimized production binary |
| `syntara build --docker` | Build + generate Dockerfile |
| `syntara build --lto` | Build with link-time optimization |
| `syntara test` | Run test suite |
| `syntara test --coverage` | Run tests with coverage report |
| `syntara test --watch` | Watch mode — re-run on file changes |
| `syntara routes` | List all registered routes |
| `syntara routes --json` | Output routes as JSON |
| `syntara info` | Display framework & system information |
| `syntara init` | Initialize Syntara in existing project |
| `syntara clean` | Remove build artifacts |
| `syntara clean --all` | Remove all artifacts + node_modules + target |
| `syntara update` | Check for framework updates |
| `syntara update --check` | Check only, don't update |
| `syntara lint` | Lint project code |
| `syntara lint --fix` | Lint and auto-fix issues |
| `syntara format` | Format project code |
| `syntara format --check` | Check formatting only |
| `syntara doctor` | Diagnose common issues |

### Code Generation — `syntara generate` (alias: `syntara g`)

#### Backend Generators

| Command | Description |
|---------|-------------|
| `syntara generate controller <name>` | Generate a controller |
| `syntara generate controller <name> --api` | Generate an API-only controller |
| `syntara generate model <name>` | Generate a model |
| `syntara generate model <name> --migration` | Generate model + migration |
| `syntara generate migration <name>` | Generate a database migration |
| `syntara generate middleware <name>` | Generate a middleware |
| `syntara generate service <name>` | Generate a service |
| `syntara generate guard <name>` | Generate an auth guard |
| `syntara generate module <name>` | Generate full module (controller + service + model + dto + migration) |
| `syntara generate resource <name>` | Generate CRUD resource (controller + model + migration + service + dto + test) |
| `syntara generate resource <name> --api` | Generate API-only CRUD resource |
| `syntara generate seed <name>` | Generate a database seeder |
| `syntara generate test <name>` | Generate a test file |
| `syntara generate dto <name>` | Generate a data transfer object |
| `syntara generate validator <name>` | Generate a custom validator |
| `syntara generate event <name>` | Generate an event |
| `syntara generate listener <name>` | Generate an event listener |
| `syntara generate listener <name> --event <event>` | Generate listener for specific event |
| `syntara generate job <name>` | Generate a background job |
| `syntara generate mail <name>` | Generate a mailer |
| `syntara generate channel <name>` | Generate a WebSocket channel |

#### Frontend Layout Generators

| Command | Description |
|---------|-------------|
| `syntara generate navbar` | Generate a navbar component |
| `syntara generate sidebar` | Generate a sidebar component |
| `syntara generate header` | Generate a header component |
| `syntara generate footer` | Generate a footer component |
| `syntara generate signin` | Generate sign-in page + auth controller + migration |
| `syntara generate signup` | Generate sign-up page |

#### UI Component Generators (19 pre-designed components)

| Command | Export Function | Description |
|---------|----------------|-------------|
| `syntara generate button` | `createButton` | Button with variants (primary, secondary, danger, outline, ghost) |
| `syntara generate input` | `createInput` | Text input with label, validation, password toggle |
| `syntara generate textarea` | `createTextarea` | Textarea with character counter, auto-resize |
| `syntara generate select` | `createSelect` | Custom dropdown with search/filter support |
| `syntara generate checkbox` | `createCheckbox` | Styled checkbox with accent color |
| `syntara generate radio` | `createRadioGroup` | Radio button group |
| `syntara generate switch` | `createSwitch` | Toggle switch with animation |
| `syntara generate slider` | `createSlider` | Range slider with value display |
| `syntara generate datepicker` | `createDatePicker` | Date picker with calendar icon |
| `syntara generate timepicker` | `createTimePicker` | Time picker with clock icon |
| `syntara generate fileupload` | `createFileUpload` | Drag-and-drop file upload zone |
| `syntara generate search` | `createSearchInput` | Search input with debounce and clear |
| `syntara generate label` | `createLabel` | Styled label with required indicator |
| `syntara generate tooltip` | `createTooltip` | Hover tooltip (top/bottom/left/right) |
| `syntara generate badge` | `createBadge` | Badge with variants (success, warning, danger, info) |
| `syntara generate avatar` | `createAvatar` | Avatar with image or initials fallback |
| `syntara generate spinner` | `createSpinner` | Loading spinner animation |
| `syntara generate progress` | `createProgressBar` | Progress bar with percentage |
| `syntara generate skeleton` | `createSkeleton` | Skeleton loader (text, circle, rect) |

All UI components are generated to `frontend/src/components/ui/` and support the project's configured CSS framework.

### Database Commands — `syntara db`

| Command | Description |
|---------|-------------|
| `syntara db migrate` | Run pending migrations |
| `syntara db migrate --step 1` | Run specific number of migrations |
| `syntara db rollback` | Rollback last migration batch |
| `syntara db rollback --steps 3` | Rollback multiple batches |
| `syntara db reset` | Drop all tables and re-migrate |
| `syntara db refresh` | Reset and re-seed the database |
| `syntara db seed` | Run database seeders |
| `syntara db seed --class UserSeeder` | Run specific seeder |
| `syntara db status` | Show migration status |
| `syntara db create` | Create the database |
| `syntara db drop` | Drop the database |
| `syntara db drop --force` | Drop without confirmation |

### Key Management — `syntara key`

| Command | Description |
|---------|-------------|
| `syntara key generate` | Generate new application key |
| `syntara key generate --show` | Display key only (don't write to .env) |
| `syntara key generate --force` | Overwrite existing key |
| `syntara key rotate` | Rotate the application key |
| `syntara key jwt` | Generate JWT secret key |
| `syntara key session` | Generate session secret key |
| `syntara key csrf` | Generate CSRF secret key |
| `syntara key all` | Generate all security keys (app + JWT + session + CSRF) |
| `syntara key all --force` | Overwrite all existing keys |

### Cryptography — `syntara crypto`

| Command | Description |
|---------|-------------|
| `syntara crypto benchmark` | Benchmark hashing algorithms |
| `syntara crypto hash <password>` | Hash a password (default: Argon2) |
| `syntara crypto hash <password> -a bcrypt` | Hash with specific algorithm |
| `syntara crypto verify <password> <hash>` | Verify password against hash |
| `syntara crypto pqc-keygen` | Generate post-quantum keypair (default: Kyber) |
| `syntara crypto pqc-keygen -a dilithium` | Generate Dilithium keypair |
| `syntara crypto encrypt <data>` | Encrypt data with app key |
| `syntara crypto decrypt <data>` | Decrypt data with app key |
| `syntara crypto audit` | Audit project cryptography config |

### Deployment — `syntara deploy`

| Command | Description |
|---------|-------------|
| `syntara deploy docker` | Generate Docker deployment files |
| `syntara deploy systemd` | Generate systemd service file |
| `syntara deploy nginx --domain example.com` | Generate Nginx config |
| `syntara deploy nginx --domain example.com --ssl` | Nginx config with SSL |
| `syntara deploy terraform` | Deploy with Terraform |
| `syntara deploy ansible` | Deploy with Ansible |

### Infrastructure — `syntara infra`

| Command | Description |
|---------|-------------|
| `syntara infra status` | Show infrastructure status |
| `syntara infra docker-up` | Start Docker dev environment |
| `syntara infra docker-up -d` | Start Docker in background |
| `syntara infra docker-down` | Stop Docker containers |
| `syntara infra docker-build` | Build production Docker image |
| `syntara infra docker-logs` | View container logs |
| `syntara infra docker-logs -f` | Follow container logs |
| `syntara infra tf-init` | Initialize Terraform |
| `syntara infra tf-plan` | Plan Terraform changes |
| `syntara infra tf-apply` | Apply Terraform infrastructure |
| `syntara infra tf-destroy` | Destroy Terraform infrastructure |
| `syntara infra ansible-provision` | Run Ansible provisioning |
| `syntara infra ansible-deploy` | Run Ansible deployment |

### Environment — `syntara env`

| Command | Description |
|---------|-------------|
| `syntara env show` | Show current environment variables |
| `syntara env set <key> <value>` | Set an environment variable |
| `syntara env unset <key>` | Remove an environment variable |
| `syntara env validate` | Validate the .env file |
| `syntara env setup` | Create .env from .env.example |

### Plugins — `syntara plugin`

| Command | Description |
|---------|-------------|
| `syntara plugin list` | List installed plugins |
| `syntara plugin add <name>` | Install a plugin |
| `syntara plugin remove <name>` | Remove a plugin |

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
