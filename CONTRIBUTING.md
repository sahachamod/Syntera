# Contributing to Syntara

Thanks for considering a contribution. This covers how the workspace is laid
out, how to build and test it, and what CI expects from a pull request.

## Workspace layout

Syntara is a Cargo workspace of five crates:

| Crate            | Purpose                                                |
|-------------------|---------------------------------------------------------|
| `syntara-cli`     | The `syntara` binary: `new`, `generate`, `serve`, etc.  |
| `syntara-core`    | Axum-based HTTP framework: routing, auth, validation, middleware, mail, jobs |
| `syntara-crypto`  | Encryption, hashing, key management, PQC, signing       |
| `syntara-orm`     | Multi-database ORM: query builder, schema DSL, migrations, models |
| `syntara-macros`  | Proc macros shared by the other crates                  |

`templates/` at the workspace root holds the Handlebars (`.hbs`) files that
`syntara new` and `syntara generate` render into a scaffolded project. They
are not Rust source and aren't compiled as part of this workspace — if you
change one, generate a test project (`syntara new /tmp/test-app`) and build
it to confirm the rendered output still compiles.

## Building and testing

```sh
cargo build --workspace
cargo test --workspace
```

Before opening a PR, run the same checks CI runs:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo doc --workspace --no-deps
```

CI runs `check` and `test` on Linux, macOS and Windows, and `clippy`/`fmt` on
Linux. A PR that doesn't pass all four locally will fail CI.

## Submitting a change

1. Keep PRs focused — one logical change per PR is easier to review than a
   bundle of unrelated fixes.
2. Add tests for new behavior and for any bug you fix. Prefer a unit test
   (`#[cfg(test)] mod tests` in the same file) unless the change needs a real
   connection, in which case add it to `syntara-orm/tests/` against SQLite's
   `sqlite::memory:` — no external database or Docker required.
3. Add or update doc comments (`///`) on any public item you add or change.
4. Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/):
   `fix: ...`, `feat: ...`, `docs: ...`, `test: ...`, `ci: ...`, `refactor: ...`.
5. Open the PR against `main` and describe what changed and why, not just what.

## Reporting bugs

Open an issue with the command or code that triggers it, what you expected,
and what happened instead. For a panic or build failure, include the full
output and your `rustc --version`.
