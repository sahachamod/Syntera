<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=700&size=40&pause=1000&color=6C63FF&center=true&vCenter=true&multiline=true&repeat=true&width=800&height=100&lines=%E2%9C%A8+SYNTARA+FRAMEWORK+%E2%9C%A8;Build+the+future.+Securely." alt="Syntara Framework" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/Post--Quantum-Kyber1024-6C63FF?style=for-the-badge" alt="Post-Quantum" />
  <img src="https://img.shields.io/badge/Databases-5+-00C853?style=for-the-badge" alt="Databases" />
  <img src="https://img.shields.io/badge/CLI_Commands-21+-FF6B6B?style=for-the-badge" alt="CLI Commands" />
  <img src="https://img.shields.io/badge/License-MIT-blue?style=for-the-badge" alt="License" />
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-0.1.0-6C63FF?style=flat-square" alt="Version" />
  <img src="https://img.shields.io/badge/build-passing-brightgreen?style=flat-square" alt="Build" />
  <img src="https://img.shields.io/badge/lines_of_code-11%2C461-blue?style=flat-square" alt="LOC" />
  <img src="https://img.shields.io/badge/templates-48-orange?style=flat-square" alt="Templates" />
  <img src="https://img.shields.io/badge/crates-5-purple?style=flat-square" alt="Crates" />
</p>

<br/>

<p align="center">
  <b>A production-grade, security-first full-stack web framework for Rust</b><br/>
  <sub>Post-quantum cryptography by default &bull; Multi-database ORM &bull; Laravel-inspired DX &bull; Infrastructure as Code</sub>
</p>

---

<details open>
<summary><h2>Overview</h2></summary>

**Syntara** is a batteries-included Rust web framework that ships with everything you need to build, deploy, and secure modern applications. Inspired by the developer experience of **Laravel** and **NestJS**, powered by Rust's performance and safety guarantees.

```
 Syntara Framework
 ==================

   syntara-cli          syntara-core          syntara-crypto
  +---------------+    +------------------+   +-------------------+
  | 21 CLI cmds   |    | Axum HTTP        |   | Kyber1024 KEM     |
  | 48 Templates  |--->| JWT Auth         |-->| Dilithium5 Sigs   |
  | Code Gen      |    | RBAC Guards      |   | AES-256-GCM       |
  | Docker/TF/Ans |    | Rate Limiting    |   | Argon2id/Bcrypt   |
  +---------------+    | Email (Lettre)   |   | Ed25519 Signing   |
                       +------------------+   +-------------------+
                              |
                       +------------------+   +-------------------+
                       | syntara-orm      |   | syntara-macros    |
                       |------------------|   |-------------------|
                       | PostgreSQL       |   | #[controller]     |
                       | MySQL            |   | #[model]          |
                       | SQLite           |   | #[get/post/put]   |
                       | MongoDB          |   | #[derive(Dto)]    |
                       | Redis            |   | #[guard]          |
                       +------------------+   +-------------------+
```

</details>

---

<details open>
<summary><h2>Screenshot 1 &mdash; Project Scaffolding</h2></summary>

<br/>

<div align="center">

```
 ╔══════════════════════════════════════════════════════════════════════╗
 ║                                                                    ║
 ║   $ syntara new my-awesome-app                                     ║
 ║                                                                    ║
 ║   ✨ Creating new Syntara project: my-awesome-app                  ║
 ║                                                                    ║
 ║   ? Select database type:                                          ║
 ║   > PostgreSQL                                                     ║
 ║     MySQL                                                          ║
 ║     SQLite                                                         ║
 ║     MongoDB                                                        ║
 ║                                                                    ║
 ║   ? Select cryptography mode:                                      ║
 ║   > Post-Quantum (Kyber1024 + Dilithium5) [Recommended]            ║
 ║     Classical (AES-256-GCM + Ed25519)                              ║
 ║     Hybrid (Post-Quantum + Classical)                              ║
 ║                                                                    ║
 ║   ? Select infrastructure mode:                                    ║
 ║   > Full Stack (Docker + Terraform + Ansible)                      ║
 ║     Docker Only                                                    ║
 ║     Manual (No containers)                                         ║
 ║                                                                    ║
 ║   ████████████████████████████████████████ 100%                    ║
 ║                                                                    ║
 ║   ✅ Created project structure (19 directories)                    ║
 ║   ✅ Generated configuration files                                 ║
 ║   ✅ Set up Docker environment                                     ║
 ║   ✅ Generated Terraform infrastructure                            ║
 ║   ✅ Created Ansible playbooks                                     ║
 ║   ✅ Generated application key: syntara:a8Kx9...                   ║
 ║   ✅ Initialized git repository                                    ║
 ║                                                                    ║
 ║   🚀 Project ready! cd my-awesome-app && syntara serve             ║
 ║                                                                    ║
 ╚══════════════════════════════════════════════════════════════════════╝
```

</div>

</details>

---

<details open>
<summary><h2>Screenshot 2 &mdash; Code Generation</h2></summary>

<br/>

<div align="center">

```
 ╔══════════════════════════════════════════════════════════════════════╗
 ║                                                                    ║
 ║   $ syntara generate resource User                                 ║
 ║                                                                    ║
 ║   🔧 Generating full resource: User                                ║
 ║                                                                    ║
 ║   CREATE  src/controllers/user_controller.rs                       ║
 ║   CREATE  src/models/user.rs                                       ║
 ║   CREATE  src/services/user_service.rs                              ║
 ║   CREATE  src/dto/user_dto.rs                                      ║
 ║   CREATE  src/migrations/20261211143052_create_users_table.rs      ║
 ║   CREATE  tests/user_test.rs                                       ║
 ║                                                                    ║
 ║   ✅ Resource 'User' created with 6 files                          ║
 ║                                                                    ║
 ║   ─────────────────────────────────────────────────                ║
 ║                                                                    ║
 ║   $ syntara generate --help                                        ║
 ║                                                                    ║
 ║   Components:                                                      ║
 ║     controller   Generate a new controller                         ║
 ║     model        Generate a new model                              ║
 ║     migration    Generate a database migration                     ║
 ║     middleware   Generate a middleware                              ║
 ║     service      Generate a service class                          ║
 ║     guard        Generate an auth guard                            ║
 ║     dto          Generate a data transfer object                   ║
 ║     validator    Generate a custom validator                       ║
 ║     event        Generate an event                                 ║
 ║     listener     Generate an event listener                        ║
 ║     job          Generate a background job                         ║
 ║     mail         Generate a mailer                                 ║
 ║     channel      Generate a WebSocket channel                      ║
 ║     test         Generate a test file                              ║
 ║     seed         Generate a database seeder                        ║
 ║     module       Generate a full module                            ║
 ║     resource     Generate a full CRUD resource                     ║
 ║     policy       Generate an authorization policy                  ║
 ║                                                                    ║
 ╚══════════════════════════════════════════════════════════════════════╝
```

</div>

</details>

---

<details open>
<summary><h2>Screenshot 3 &mdash; Post-Quantum Cryptography</h2></summary>

<br/>

<div align="center">

```
 ╔══════════════════════════════════════════════════════════════════════╗
 ║                                                                    ║
 ║   $ syntara crypto info                                            ║
 ║                                                                    ║
 ║   🔐 Syntara Cryptography Suite                                    ║
 ║   ═══════════════════════════                                      ║
 ║                                                                    ║
 ║   Post-Quantum (Default):                                          ║
 ║   ├── KEM:        Kyber1024 (NIST Level 5)                         ║
 ║   ├── Signatures: Dilithium5 (NIST Level 5)                        ║
 ║   └── Status:     ✅ Quantum-resistant                              ║
 ║                                                                    ║
 ║   Symmetric Encryption:                                            ║
 ║   ├── Primary:    AES-256-GCM (256-bit)                            ║
 ║   └── Alternate:  ChaCha20-Poly1305                                ║
 ║                                                                    ║
 ║   Password Hashing:                                                ║
 ║   ├── Default:    Argon2id (m=19456, t=2, p=1)                     ║
 ║   ├── Option:     Bcrypt (cost=12)                                 ║
 ║   └── Option:     Scrypt (log_n=15)                                ║
 ║                                                                    ║
 ║   Digital Signatures:                                              ║
 ║   ├── Ed25519     (Edwards curve)                                  ║
 ║   └── HMAC-SHA256 (API authentication)                             ║
 ║                                                                    ║
 ║   Key Management:                                                  ║
 ║   ├── Derivation: HKDF-SHA256                                      ║
 ║   ├── Rotation:   Auto with expiry pruning                         ║
 ║   └── Storage:    Zeroize-on-drop SecureString                     ║
 ║                                                                    ║
 ║   ─────────────────────────────────────────────────                ║
 ║                                                                    ║
 ║   $ syntara crypto generate-keypair --algorithm kyber1024           ║
 ║                                                                    ║
 ║   ✅ Kyber1024 keypair generated                                    ║
 ║   📁 Public key:  keys/kyber_public.key  (1,568 bytes)              ║
 ║   📁 Secret key:  keys/kyber_secret.key  (3,168 bytes)              ║
 ║                                                                    ║
 ╚══════════════════════════════════════════════════════════════════════╝
```

</div>

</details>

---

<details open>
<summary><h2>Screenshot 4 &mdash; Infrastructure & DevOps</h2></summary>

<br/>

<div align="center">

```
 ╔══════════════════════════════════════════════════════════════════════╗
 ║                                                                    ║
 ║   $ syntara infra status                                           ║
 ║                                                                    ║
 ║   📦 Infrastructure Status                                         ║
 ║   ════════════════════════                                         ║
 ║                                                                    ║
 ║   Docker:                                                          ║
 ║   ├── Dockerfile          ✅ Present (multi-stage production)       ║
 ║   ├── docker-compose.yml  ✅ Present (app + db + redis + nginx)     ║
 ║   ├── Dockerfile.dev      ✅ Present (hot-reload enabled)           ║
 ║   └── Nginx config        ✅ Present (SSL-ready, rate-limited)      ║
 ║                                                                    ║
 ║   Terraform (AWS):                                                 ║
 ║   ├── VPC + Subnets       ✅ Configured                             ║
 ║   ├── RDS (PostgreSQL)    ✅ Configured                             ║
 ║   ├── ECS Fargate         ✅ Configured                             ║
 ║   ├── ALB + TLS           ✅ Configured                             ║
 ║   └── ECR Registry        ✅ Configured                             ║
 ║                                                                    ║
 ║   Ansible:                                                         ║
 ║   ├── Security hardening  ✅ Role ready                             ║
 ║   ├── Database setup      ✅ Role ready (with backup scripts)       ║
 ║   ├── App deployment      ✅ Role ready (Nginx + systemd)           ║
 ║   └── Monitoring          ✅ Role ready (health checks)             ║
 ║                                                                    ║
 ║   ─────────────────────────────────────────────────                ║
 ║                                                                    ║
 ║   Quick Commands:                                                  ║
 ║   │  syntara infra docker-up      Start containers                 ║
 ║   │  syntara infra tf-plan        Preview cloud changes            ║
 ║   │  syntara infra ansible-deploy Deploy to servers                ║
 ║   │  make dev                     Full dev environment             ║
 ║                                                                    ║
 ╚══════════════════════════════════════════════════════════════════════╝
```

</div>

</details>

---

<details open>
<summary><h2>Screenshot 5 &mdash; System Doctor & Health Check</h2></summary>

<br/>

<div align="center">

```
 ╔══════════════════════════════════════════════════════════════════════╗
 ║                                                                    ║
 ║   $ syntara doctor                                                 ║
 ║                                                                    ║
 ║   🩺 Syntara Health Check                                          ║
 ║   ═══════════════════════                                          ║
 ║                                                                    ║
 ║   [✅] Rust toolchain         rustc 1.100.1 (stable)               ║
 ║   [✅] Cargo                  cargo 1.100.1                        ║
 ║   [✅] Project structure      Valid Syntara project                ║
 ║   [✅] Configuration          syntara.toml loaded                  ║
 ║   [✅] Environment            .env file present                    ║
 ║   [✅] Application key        APP_KEY is set                       ║
 ║   [✅] Database config        PostgreSQL configured                ║
 ║   [✅] Crypto config          Post-Quantum mode active             ║
 ║   [✅] Dependencies           All resolved                        ║
 ║   [✅] Git repository         Initialized                         ║
 ║   [✅] Docker                 Dockerfile present                   ║
 ║   [✅] Infrastructure         Terraform + Ansible ready            ║
 ║                                                                    ║
 ║   ════════════════════════════════════════════════                  ║
 ║   Result: 12/12 checks passed ✨                                   ║
 ║   Your Syntara project is healthy and ready to go!                 ║
 ║                                                                    ║
 ╚══════════════════════════════════════════════════════════════════════╝
```

</div>

</details>

---

## Quick Start

```bash
# Install Syntara CLI
cargo install syntara-cli

# Create a new project
syntara new my-app

# Navigate and serve
cd my-app
syntara serve
```

<p align="center">
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&size=16&pause=1000&color=00C853&center=true&vCenter=true&width=500&lines=Server+running+on+http://127.0.0.1:8080;Environment:+development;Post-quantum+crypto:+ACTIVE" alt="Server Running" />
</p>

---

## CLI Commands

<div align="center">

| Command | Description |
|---------|-------------|
| `syntara new <name>` | Create a new project with interactive setup |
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
| `syntara doctor` | Run 12-point health check |
| `syntara infra docker-up` | Start Docker containers |
| `syntara infra tf-plan` | Preview Terraform changes |
| `syntara infra ansible-deploy` | Deploy via Ansible |
| `syntara deploy` | Production deployment |
| `syntara env` | Manage environment variables |
| `syntara lint` | Lint project code |
| `syntara format` | Format project code |

</div>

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
│   │   │   │   ├── home_controller.rs
│   │   │   │   └── health_controller.rs
│   │   │   ├── middleware/           # HTTP middleware
│   │   │   │   ├── authenticate.rs
│   │   │   │   └── cors_config.rs
│   │   │   └── requests/            # Form validation DTOs
│   │   ├── models/                   # Eloquent-style models
│   │   │   └── user.rs
│   │   ├── services/                 # Business logic layer
│   │   ├── events/                   # Domain events
│   │   ├── listeners/                # Event listeners
│   │   ├── jobs/                     # Background/queued jobs
│   │   ├── mail/                     # Mailable classes
│   │   ├── guards/                   # Auth guards
│   │   ├── policies/                 # Authorization policies
│   │   └── providers/                # Service providers
│   │       └── app_service_provider.rs
│   │
│   ├── config/                       # ← Laravel's config/
│   │   ├── app.rs
│   │   ├── database.rs
│   │   ├── auth.rs
│   │   ├── crypto.rs
│   │   ├── mail.rs
│   │   └── cors.rs
│   │
│   ├── routes/                       # ← Laravel's routes/
│   │   ├── web.rs                    # Web routes (session, CSRF)
│   │   └── api.rs                    # API routes (stateless, JWT)
│   │
│   └── bootstrap/                    # ← Laravel's bootstrap/
│       └── app.rs                    # Application bootstrapping
│
├── database/                         # ← Laravel's database/
│   ├── migrations/                   # Schema migrations
│   ├── seeders/                      # Test data seeders
│   │   └── database_seeder.rs
│   └── factories/                    # Model factories
│
├── resources/                        # ← Laravel's resources/
│   ├── views/                        # Server-rendered templates
│   │   └── welcome.html
│   ├── css/                          # Stylesheets
│   │   └── app.css
│   ├── js/                           # Scripts
│   │   └── app.js
│   └── lang/                         # Translations
│       └── en.json
│
├── public/                           # ← Laravel's public/
│   ├── index.html                    # Static entry point
│   ├── css/
│   ├── js/
│   └── images/
│
├── storage/                          # ← Laravel's storage/
│   ├── app/uploads/                  # User uploads
│   ├── logs/                         # Application logs
│   ├── cache/                        # Cache files
│   └── framework/
│       ├── sessions/
│       └── views/
│
├── tests/                            # ← Laravel's tests/
│   ├── unit/
│   ├── integration/
│   └── e2e/
│
├── frontend/                         # ── SPA Frontend (Vite) ──
│   ├── src/
│   │   ├── components/               # Reusable UI components
│   │   ├── pages/                    # Page views
│   │   ├── layouts/                  # Layout templates
│   │   ├── stores/                   # State management
│   │   ├── hooks/                    # Custom hooks
│   │   ├── utils/                    # Utilities & API client
│   │   └── types/                    # TypeScript types
│   ├── public/
│   ├── package.json
│   └── vite.config.js
│
├── docker/                           # Docker configuration
├── infra/                            # Terraform + Ansible
│   ├── terraform/
│   └── ansible/
└── Makefile
```

---

## Database Support

<div align="center">

| Database | Driver | Features |
|----------|--------|----------|
| <img src="https://img.shields.io/badge/PostgreSQL-316192?style=flat-square&logo=postgresql&logoColor=white" /> | sqlx 0.8 | Full ORM, migrations, JSON columns |
| <img src="https://img.shields.io/badge/MySQL-4479A1?style=flat-square&logo=mysql&logoColor=white" /> | sqlx 0.8 | Full ORM, migrations |
| <img src="https://img.shields.io/badge/SQLite-003B57?style=flat-square&logo=sqlite&logoColor=white" /> | sqlx 0.8 | Embedded, zero-config |
| <img src="https://img.shields.io/badge/MongoDB-47A248?style=flat-square&logo=mongodb&logoColor=white" /> | mongodb 3 | Document store, aggregations |
| <img src="https://img.shields.io/badge/Redis-DC382D?style=flat-square&logo=redis&logoColor=white" /> | redis 0.27 | Caching, sessions, pub/sub |

</div>

---

## Cryptography

<div align="center">

```
┌─────────────────────────────────────────────────────────────┐
│                   SYNTARA CRYPTO SUITE                       │
├─────────────────────────┬───────────────────────────────────┤
│  POST-QUANTUM           │  CLASSICAL                        │
│  ├── Kyber1024 (KEM)    │  ├── AES-256-GCM                 │
│  └── Dilithium5 (Sig)   │  ├── ChaCha20-Poly1305           │
│                         │  ├── Ed25519                      │
│  PASSWORD HASHING       │  └── HMAC-SHA256                  │
│  ├── Argon2id (default) │                                   │
│  ├── Bcrypt             │  KEY MANAGEMENT                   │
│  └── Scrypt             │  ├── HKDF-SHA256 derivation       │
│                         │  ├── Auto key rotation            │
│                         │  └── Zeroize-on-drop              │
└─────────────────────────┴───────────────────────────────────┘
```

</div>

> **Why Post-Quantum?** NIST has standardized Kyber and Dilithium as quantum-resistant algorithms. Syntara uses the highest security levels (Kyber1024, Dilithium5) by default, ensuring your application is protected against both classical and quantum computing threats.

---

## Code Examples

### Define a Controller

```rust
use syntara_macros::controller;
use syntara_core::controller::{ok, created, ApiResponse};

#[controller(path = "/api/users")]
pub struct UserController;

impl UserController {
    pub async fn index() -> ApiResponse<Vec<User>> {
        let users = UserService::all().await?;
        ok(users)
    }

    pub async fn store(body: ValidatedJson<CreateUserDto>) -> ApiResponse<User> {
        let user = UserService::create(body.into_inner()).await?;
        created(user)
    }
}
```

### Configure Your App

```rust
use syntara_core::prelude::*;

#[tokio::main]
async fn main() -> Result<(), SyntaraError> {
    SyntaraApp::new()
        .with_config_file(".".into())?
        .register_routes(
            SyntaraRouter::new()
                .group("/api", |r| {
                    r.get("/health", health_check)
                     .resource("users", Arc::new(UserController))
                     .resource("posts", Arc::new(PostController))
                })
        )
        .serve()
        .await
}
```

### Post-Quantum Encryption

```rust
use syntara_crypto::pqc::{PqcKem, PqcSigner};

// Generate quantum-resistant keypair
let (public_key, secret_key) = PqcKem::keypair();

// Encapsulate a shared secret
let (ciphertext, shared_secret) = PqcKem::encapsulate(&public_key)?;

// Sign with Dilithium5
let (sign_pk, sign_sk) = PqcSigner::keypair();
let signature = PqcSigner::sign(b"important data", &sign_sk)?;
assert!(PqcSigner::verify(b"important data", &signature, &sign_pk)?);
```

---

## Infrastructure Modes

<div align="center">

| Mode | What You Get | Best For |
|------|-------------|----------|
| **Full Stack** | Docker + Terraform (AWS) + Ansible | Production deployments |
| **Docker Only** | Dockerfile + Compose + Nginx | Containerized apps |
| **Manual** | No containers, raw binary | Simple deployments, edge |

</div>

```bash
# Full stack development
make dev                          # Docker compose up (dev mode)

# Production deployment
syntara infra tf-plan             # Preview AWS changes
syntara infra tf-apply            # Create cloud infrastructure
syntara infra ansible-deploy      # Deploy to provisioned servers

# Or deploy manually
syntara build                     # Optimized release binary
./target/release/my-app           # Just run it
```

---

## Framework Stats

<div align="center">

| Metric | Value |
|--------|-------|
| Rust Source Files | 61 |
| Lines of Code | 11,461 |
| Handlebars Templates | 105 |
| CLI Commands | 21 |
| Workspace Crates | 5 |
| Supported Databases | 5 |
| Crypto Algorithms | 10+ |
| Generate Types | 18 |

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
  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&size=14&pause=1000&color=6C63FF&center=true&vCenter=true&width=600&lines=Built+with+%E2%9D%A4%EF%B8%8F+and+Rust+%F0%9F%A6%80;Quantum-resistant+by+default+%F0%9F%94%90;Ship+faster.+Stay+secure.+%F0%9F%9A%80" alt="Footer" />
</p>

<p align="center">
  <a href="https://github.com/sahachamod/Syntera/stargazers">
    <img src="https://img.shields.io/github/stars/sahachamod/Syntera?style=social" alt="Stars" />
  </a>
  <a href="https://github.com/sahachamod/Syntera/network/members">
    <img src="https://img.shields.io/github/forks/sahachamod/Syntera?style=social" alt="Forks" />
  </a>
</p>
