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

### Changed
- `syntara-core`: `router`, `request`, `response` and `middleware` moved under
  an `http` submodule. The flat `syntara_core::router`/`request`/`response`/
  `middleware` paths still work via re-exports.

### Fixed
- `syntara-core`: JWT `Claims.custom` field failed to round-trip — tokens
  minted by the framework's own helpers could not validate against their own
  `validate_token` call, because the field was missing `#[serde(default)]`.
- `syntara-orm`: all three drivers' row conversion misread SQL `NULL` as an
  empty string and misread untyped/computed columns (e.g. `COUNT(*)`),
  because `sqlx-sqlite`'s `try_get::<String, _>` silently returns `Ok("")`
  for a `NULL` value instead of erroring.
- `install.ps1`: force TLS 1.2, since stock/older Windows PowerShell can fail
  every download with "Could not create SSL/TLS secure channel" without it.
- `install.ps1`: quote the VS Build Tools log path, which broke when a
  Windows username contains a space.
- `install.sh`: replace bash-only `${VAR:0:12}` substring syntax with
  POSIX-portable `cut`, since `/bin/sh` is `dash` (not bash) on most
  Debian/Ubuntu systems.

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
