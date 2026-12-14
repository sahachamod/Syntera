# Changelog

All notable changes to this project are documented in this file. The format
is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

## [Unreleased]

### Added
- `syntara-orm`: `Model`'s default CRUD methods (`find`, `all`, `create`,
  `update_record`, `delete_record`, `count`) and `SoftDelete`'s
  `soft_delete`/`restore` now execute real SQL against Postgres, MySQL and
  SQLite connections, instead of building SQL and discarding it.
- Unit and integration test coverage across `syntara-core`, `syntara-crypto`
  and `syntara-orm`, including an in-memory SQLite integration suite.
- Doc comments on the main public types across all library crates.
- CI now runs `check`/`test` on Linux, macOS and Windows, and `clippy` with
  `--all-targets` (it previously never linted test code).
- `syntara db seed [--class <name>]` now actually runs the project's
  seeders (real `syntara_orm::seeder::Seeder`/`SeederRunner`), by shelling
  out to `cargo run -- --seed`, since seeders are project-specific Rust
  code the CLI binary has no way to load directly. `syntara db refresh`
  now calls it too, matching what it already claimed to do.
- `syntara generate factory <name>`, backed by the real
  `syntara_orm::seeder::Factory` (there was previously no generator for
  it at all).
- `syntara-cli/tests/generate_compiles.rs`: scaffolds a real project, runs
  one of every `syntara generate` component plus a `#[model]`-decorated
  struct, checks that each generated module was registered in its
  `mod.rs`, and runs `cargo check --all-targets` against the result — a
  regression test for the class of bug fixed below, where generated code
  looked plausible but never compiled.
- `syntara-macros/tests/macros.rs`: each macro exercised against the real
  downstream type it claims to implement (including a real axum request
  through a `#[guard]`-generated middleware function), not just checked
  for "compiles".
- `syntara generate` adds `pub mod <name>;` to the target directory's
  `mod.rs` itself (controllers, models, services, requests, middleware,
  guards, events, listeners, jobs, mail, seeders, factories).
- `syntara-orm`: `Model::uuid_primary_key()`. When it is true, `create`
  generates the key if the data has none, and string ids are bound as
  UUIDs. `#[model]` sets it for a `Uuid` (or `Option<Uuid>`) key field.
- `syntara-orm`: `QueryBuilder::where_op`, `try_build_sql` and
  `try_build_count_sql`, and `Value::Uuid`/`Value::DateTime`.
- `syntara-orm/tests/postgres_integration.rs`: CRUD, soft-delete and query
  placeholder tests against a real PostgreSQL server; they run when
  `SYNTARA_TEST_POSTGRES_URL` is set.

### Changed
- `syntara-core`: `router`, `request`, `response` and `middleware` moved under
  an `http` submodule. The flat `syntara_core::router`/`request`/`response`/
  `middleware` paths still work via re-exports.
- Generated projects now pin `syntara-core`/`syntara-macros` to a specific
  commit instead of tracking `branch = "main"`, so an in-progress push to
  this repo can't break an already-scaffolded project's next `cargo build`.
- README: clarified that only 5 of the "100+" listed database drivers have
  a real `connect()` in `syntara-orm`, and only 3 of those (`postgres`,
  `mysql`, `sqlite`) have working `Model` CRUD — the rest are accepted by
  the project wizard for naming/defaults but aren't implemented.

### Fixed
- `syntara-core`: JWT `Claims.custom` field failed to round-trip — tokens
  minted by the framework's own helpers could not validate against their own
  `validate_token` call, because the field was missing `#[serde(default)]`.
- `syntara-orm`: all three drivers' row conversion misread SQL `NULL` as an
  empty string and misread untyped/computed columns (e.g. `COUNT(*)`),
  because `sqlx-sqlite`'s `try_get::<String, _>` silently returns `Ok("")`
  for a `NULL` value instead of erroring.
- Every `syntara generate <component>` template referenced APIs that don't
  exist in `syntara-core`/`syntara-orm` (an imagined Express-style
  Request/Response, a nonexistent `syntara_orm::prelude`, a
  `#[derive(Model)]` macro, `DatabaseConnection`/`AppError`/`SeederError`/
  `JobContext`/`Mailable`/`ChannelContext` types, a `TestApp` test harness)
  — none of it compiled. Rewrote `controller`/`model`/`service`/`dto`/
  `validator`/`guard`/`middleware`/`test`/`seed`/`listener`/`job`/`mail`/
  `channel` against the real APIs; `syntara_core::prelude` now re-exports
  enough (response helpers, validation, events/jobs/mail/websocket types,
  `Seeder`/`Factory`, `async_trait`) that generated code needs only
  `use syntara_core::prelude::*`.
- `syntara-macros` was published and documented (`#[controller]`,
  `#[model]`, `#[guard]`) but unusable: `#[model]` generated an `impl
  Model` missing required methods and referenced `syntara_orm` by a path
  that doesn't resolve in a generated project; `#[guard]` read role checks
  off an implicit `user` variable that doesn't exist in the real
  request-handling flow; `derive(Event)` implemented a trait named
  `EventTrait`, which doesn't exist. Fixed `#[model]`, `#[guard]` and
  `derive(Event)` to match the real APIs, and removed `#[get]`/`#[post]`/
  `#[put]`/`#[patch]`/`#[delete]`/`#[middleware]`, which had no real
  integration point to delegate to and were either no-ops or referenced
  concepts (route dispatch by attribute, middleware "priority") nothing
  else in the framework implements.
- `DatabaseConfig::connection_url()` ignored the configured sqlite `path`
  and used the generic `database` name as the file path instead — a
  generated app using sqlite could migrate successfully and then fail
  every query with "no such table", because it was connecting to a
  different file than the one it had just migrated.
- `to_plural()` (used for table/model names) turned an already-plural
  word into a double-plural ("posts" → "postses") instead of leaving it
  alone; `syntara-macros`' own copy of the same logic had the same bug.
- `syntara generate test <name>` wrote to `tests/unit/`, a path Cargo's
  integration-test discovery doesn't scan — every CLI-generated test,
  however correct, was silently never compiled or run. `syntara generate
  seed`/`factory` had the same bug one level worse: `database/seeders`
  and `database/factories` (no `src/`) were never part of the compiled
  crate at all. All three now land under `src/`.
- Consolidated the duplicate `ApiResponse`/`ResponseBuilder` definitions
  in `syntara_core::controller` and `syntara_core::http::response`.
- `install.ps1`: force TLS 1.2, since stock/older Windows PowerShell can fail
  every download with "Could not create SSL/TLS secure channel" without it.
- `install.ps1`: quote the VS Build Tools log path, which broke when a
  Windows username contains a space.
- `install.sh`: replace bash-only `${VAR:0:12}` substring syntax with
  POSIX-portable `cut`, since `/bin/sh` is `dash` (not bash) on most
  Debian/Ubuntu systems.
- `syntara-core`: `SyntaraRouter::resource` registered its item routes as
  `{id}` (axum 0.8 syntax), which axum 0.7 treats as a literal path, so
  `GET`/`PUT`/`DELETE /<resource>/<id>` always returned 404. They now use
  `:id`.
- `syntara-orm`: on PostgreSQL, `create` failed for every model with
  timestamps ("column created_at is of type timestamp with time zone but
  expression is of type text"), and `find`/`update_record`/`delete_record`
  failed for UUID keys ("operator does not exist: uuid = text"), because
  timestamps and UUIDs were bound as text. They are now bound as native
  values, and `NULL` is rendered as a SQL literal. The drivers also decode
  `UUID`, `TIMESTAMP(TZ)`, `DATE`, `TIME` and `INT2` columns.
- `syntara-orm`: a `WHERE` clause after an `IS NULL` condition got the
  wrong `$n` placeholder number on PostgreSQL, so the query failed.
- `syntara-orm`: an unknown `where_clause` operator silently became `=`;
  it is now an error.
- `syntara-orm`: `update_record` on PostgreSQL returns `NotFound` when no
  row matches, like the other drivers.
- `syntara generate`: PascalCase names were flattened (`BlogPost` became
  `Blogpost`).
- `install.ps1`: the Windows installer could finish without installing the
  CLI. It assumed MSVC even when Rust uses the GNU toolchain (which needs
  no Visual Studio), ignored `CARGO_HOME`, tried an unelevated silent
  Visual Studio install that cannot succeed, and hid why the pre-built
  download failed. It now detects the toolchain, uses `CARGO_HOME`, asks
  for elevation through UAC, reports download errors, verifies the
  download against `SHA256SUMS.txt`, and builds from the checkout when run
  from a clone.
- `install.ps1`: the pre-built download depended on `api.github.com`, which
  allows 60 unauthenticated requests an hour per IP address, so on a shared
  office network it could fail and leave machines without Visual Studio
  with no CLI at all. When the API fails, it now reads the latest release's
  tag from github.com's `/releases/latest` redirect and downloads from there.
- Generated projects pinned `syntara-core`/`syntara-macros` to `deae5f9`,
  which predates the router, PostgreSQL and query-builder fixes above, so
  new apps still had those bugs. They now pin `8c712a3`.
- Release workflow: the Windows binary is linked with a static C runtime,
  so it no longer needs the Visual C++ Redistributable.

## [0.2.3]

### Fixed
- Flatten downloaded release artifacts before checksumming in the release
  workflow.

## [0.2.2]

### Added
- Single-command installers for Windows, macOS and Linux with automatic
  Rust/toolchain setup, auto-configured security keys (JWT, sessions, CSRF),
  database-aware scaffolding, CSS/UI framework selection, 19 pre-designed UI
  components, and a Laravel-style welcome page.

### Fixed
- Numerous installer robustness fixes for `irm | iex` single-command use on
  Windows, and a proper macOS installer with Homebrew support.
- Scaffolding bugs: secrets leaking into `.env.example`, unused dependencies
  in generated projects, missing database-specific dependencies, and
  workspace conflicts when scaffolding inside an existing workspace.

## [0.2.1]

### Added
- Single-line installer with automatic Rust setup.

### Fixed
- Windows build error from an ambiguous `rng.gen()` call.

## [0.2.0]

### Added
- Initial multi-crate framework: Laravel/NestJS-inspired project scaffolding,
  full database/crypto/infrastructure support, install scripts, and CI/CD
  with multi-platform releases.

## [0.1.0]

### Added
- Initial release.
