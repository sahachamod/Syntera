//! Regression test for the bug this crate shipped for a while: every
//! `syntara generate <component>` template referenced APIs that don't exist
//! in syntara-core/syntara-orm, so the generated code never compiled. The
//! unit tests in `templates::tests` only checked that handlebars could
//! render a template, not that the result is valid, type-correct Rust —
//! that's what let the problem through. This scaffolds a real project,
//! runs one of every generator against it, wires up the manual
//! registrations the CLI's own output asks for, and runs `cargo check`
//! against the result.

use std::fs;
use std::path::Path;
use std::process::Command;

fn syntara_bin() -> &'static str {
    env!("CARGO_BIN_EXE_syntara")
}

fn run(dir: &Path, args: &[&str]) -> std::process::Output {
    let output = Command::new(syntara_bin())
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap_or_else(|e| panic!("failed to run `syntara {}`: {e}", args.join(" ")));
    assert!(
        output.status.success(),
        "`syntara {}` failed:\nstdout: {}\nstderr: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

fn append(path: &Path, line: &str) {
    let mut content =
        fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    content.push('\n');
    content.push_str(line);
    content.push('\n');
    fs::write(path, content).unwrap_or_else(|e| panic!("writing {}: {e}", path.display()));
}

#[test]
fn generated_project_with_one_of_every_component_compiles() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("syntara-cli has a parent dir")
        .to_path_buf();

    let scratch = tempfile::tempdir().expect("create scratch dir");
    let project_name = "gentest";
    let project_dir = scratch.path().join(project_name);

    run(scratch.path(), &["new", project_name, "--defaults"]);

    // Point at the local workspace instead of the published git dependency,
    // and at an on-disk sqlite db instead of postgres, so `cargo check`
    // doesn't need network access or a running database.
    let cargo_toml_path = project_dir.join("Cargo.toml");
    let cargo_toml = fs::read_to_string(&cargo_toml_path).unwrap();
    let syntara_core_path = workspace_root.join("syntara-core");
    let patched = regex_replace_dependency_line(&cargo_toml, &syntara_core_path);
    fs::write(&cargo_toml_path, patched).unwrap();

    let syntara_toml_path = project_dir.join("syntara.toml");
    let syntara_toml = fs::read_to_string(&syntara_toml_path).unwrap();
    let patched = syntara_toml.replace(
        &format!(
            "[database]\ntype = \"postgres\"\ndriver = \"postgres\"\ndatabase = \"{project_name}\"\nusername = \"syntara\"\npassword = \"\"\nhost = \"127.0.0.1\"\nport = 5432\npool_size = 10\ntimeout = 30"
        ),
        &format!(
            "[database]\ntype = \"sqlite\"\ndriver = \"sqlite\"\ndatabase = \"{project_name}\"\npath = \"database/{project_name}.db\"\nusername = \"syntara\"\npassword = \"\"\npool_size = 10\ntimeout = 30"
        ),
    );
    assert_ne!(
        patched, syntara_toml,
        "expected syntax of syntara.toml's [database] section to match what `syntara new` generates"
    );
    fs::write(&syntara_toml_path, patched).unwrap();

    // One full resource (controller + model + service + dto + migration + test).
    run(&project_dir, &["generate", "resource", "post"]);
    append(&project_dir.join("src/app/models/mod.rs"), "pub mod post;");
    append(
        &project_dir.join("src/app/http/controllers/mod.rs"),
        "pub mod post;",
    );
    append(
        &project_dir.join("src/app/http/requests/mod.rs"),
        "pub mod post;",
    );

    // One of every other standalone generator, each under a name that
    // doesn't collide with "post" in its own output directory.
    run(&project_dir, &["generate", "guard", "widget"]);
    append(
        &project_dir.join("src/app/guards/mod.rs"),
        "pub mod widget;",
    );

    run(&project_dir, &["generate", "middleware", "widget"]);
    append(
        &project_dir.join("src/app/http/middleware/mod.rs"),
        "pub mod widget;",
    );

    run(&project_dir, &["generate", "event", "widget_created"]);
    append(
        &project_dir.join("src/app/events/mod.rs"),
        "pub mod widget_created;",
    );

    run(
        &project_dir,
        &[
            "generate",
            "listener",
            "widget_listener",
            "--event",
            "widget_created",
        ],
    );
    append(
        &project_dir.join("src/app/listeners/mod.rs"),
        "pub mod widget_listener;",
    );

    run(&project_dir, &["generate", "job", "send_widget"]);
    append(
        &project_dir.join("src/app/jobs/mod.rs"),
        "pub mod send_widget;",
    );

    run(&project_dir, &["generate", "mail", "widget_mail"]);
    append(
        &project_dir.join("src/app/mail/mod.rs"),
        "pub mod widget_mail;",
    );

    run(&project_dir, &["generate", "channel", "chat"]);
    append(
        &project_dir.join("src/app/http/controllers/mod.rs"),
        "pub mod chat;",
    );

    run(&project_dir, &["generate", "validator", "widget"]);
    append(
        &project_dir.join("src/app/http/requests/mod.rs"),
        "pub mod widget;",
    );

    // seed/factory need a matching model (by design — see their templates'
    // header comments), so they target "post" rather than "widget".
    run(&project_dir, &["generate", "seed", "post"]);
    append(
        &project_dir.join("src/database/seeders/mod.rs"),
        "pub mod post;",
    );

    run(&project_dir, &["generate", "factory", "post"]);
    append(
        &project_dir.join("src/database/factories/mod.rs"),
        "pub mod post;",
    );

    let check = Command::new("cargo")
        .args(["check", "--all-targets"])
        .current_dir(&project_dir)
        .output()
        .expect("run cargo check");

    assert!(
        check.status.success(),
        "generated project failed to compile:\n{}",
        String::from_utf8_lossy(&check.stderr)
    );
}

/// Replaces the `syntara-core = { git = ... }` dependency line with a path
/// dependency, without pulling in a regex crate just for this one line.
fn regex_replace_dependency_line(cargo_toml: &str, syntara_core_path: &Path) -> String {
    cargo_toml
        .lines()
        .map(|line| {
            if line.starts_with("syntara-core") {
                format!(
                    "syntara-core = {{ path = {:?} }}",
                    syntara_core_path.display().to_string()
                )
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}
