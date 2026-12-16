//! One reading of a checkout, which names its commit and whether it holds
//! changes the commit does not, and changes nothing in it.

use std::path::Path;
use std::process::Command;

use headwater_core::reading::{types_of, Types, DESCRIPTIONS};
use headwater_core::{read_repository, Files, Pin};

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

const LOCK: &str = r#"{"nodes": {
  "sluice": {"original": {"type": "github", "owner": "boomdrivedev", "repo": "sluice", "ref": "v0.97.2"}},
  "root": {"inputs": {"sluice": "sluice"}}}, "root": "root", "version": 7}"#;

/// The bytes of the checkout's files and of what git keeps of it: its
/// index, refs and configuration. The object store is left out, where git's
/// own background maintenance after the fixture's commit may write a lock.
fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in std::fs::read_dir(&at).unwrap() {
            let path = entry.unwrap().path();
            if path.ends_with(".git/objects") {
                continue;
            }
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push((path.display().to_string(), std::fs::read(&path).unwrap()));
            }
        }
    }
    files.sort();
    files
}

#[test]
fn five_and_thirty_one_a_reading_names_its_commit_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    git(repo, &["init", "-q", "-b", "main"]);
    std::fs::write(repo.join("flake.lock"), LOCK).unwrap();
    std::fs::write(
        repo.join("flake.nix"),
        "{ inputs.sluice.url = \"github:boomdrivedev/sluice/v0.97.2\"; }\n",
    )
    .unwrap();
    git(repo, &["add", "flake.lock", "flake.nix"]);
    git(repo, &["commit", "-q", "-m", "fixture"]);
    // A change the commit does not hold, made after the index was written.
    std::fs::write(
        repo.join("flake.nix"),
        "{ inputs.sluice.url = \"github:boomdrivedev/sluice/v0.97.2\"; }\n\n",
    )
    .unwrap();

    let before = snapshot(repo);
    let reading = read_repository(repo);
    let after = snapshot(repo);
    let changed: Vec<&String> = after
        .iter()
        .filter(|file| !before.contains(file))
        .map(|(path, _)| path)
        .chain(
            before
                .iter()
                .filter(|file| !after.contains(file))
                .map(|(path, _)| path),
        )
        .collect();
    assert!(
        changed.is_empty(),
        "the reading wrote in the checkout: {changed:?}"
    );

    assert!(reading
        .state
        .commit
        .as_deref()
        .is_some_and(|c| c.len() == 40));
    assert!(reading.state.changes);
    assert_eq!(reading.descriptions, vec!["nix-flake".to_string()]);
    let sluice = &reading.deps.dependencies[0];
    assert_eq!(
        sluice.identity.to_string(),
        "pkg:github/boomdrivedev/sluice"
    );
    assert_eq!(sluice.pin(), Pin::Known("0.97.2".into()));
    assert_eq!(
        sluice.declarations[0].claims,
        vec!["flake.nix:1".to_string()]
    );
}

#[test]
fn c7_a_tiers_declaration_that_does_not_read_is_named_unread() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(".config")).unwrap();
    std::fs::write(
        dir.path().join(".config/headwater.toml"),
        "[tiers.x]\nidentities = [\"sluice\"]\n",
    )
    .unwrap();
    let reading = read_repository(dir.path());
    assert_eq!(reading.deps.unread[0].location, ".config/headwater.toml");
    assert!(reading.descriptions.is_empty());
}

/// A description reads only what git tracks, as it stands: an untracked or
/// ignored file is in no view, and a tracked file changed since its commit
/// is read as changed.
#[test]
fn thirty_one_a_description_reads_only_tracked_files() {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    git(repo, &["init", "-q", "-b", "main"]);
    let write = |path: &str, text: &str| {
        let file = repo.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    write(".gitignore", "node_modules/\n");
    write(
        "package.json",
        "{\"dependencies\": {\"react\": \"^18.2.0\"}}",
    );
    write(
        "go.mod",
        "module example.com/m\n\nrequire github.com/spf13/cobra v1.8.0\n",
    );
    git(repo, &["add", ".gitignore", "package.json", "go.mod"]);
    git(repo, &["commit", "-q", "-m", "fixture"]);
    // Each untracked manifest declares a dependency no reading holds.
    write(
        "tools/package.json",
        "{\"dependencies\": {\"left-pad\": \"^1.3.0\"}}",
    );
    write(
        "node_modules/left-pad/package.json",
        "{\"dependencies\": {\"is-even\": \"^1.0.0\"}}",
    );
    write(
        "go.mod",
        "module example.com/m\n\nrequire github.com/spf13/cobra v1.8.1\n",
    );
    // An untracked lock is no lock: the flake is read by no description.
    write("flake.lock", LOCK);

    let files = Files::tracked(repo);
    assert_eq!(
        files.named("package.json").collect::<Vec<_>>(),
        vec!["package.json"]
    );
    assert!(files
        .text("go.mod")
        .is_some_and(|text| text.contains("cobra v1.8.1")));
    assert_eq!(files.text("tools/package.json"), None);

    let reading = read_repository(repo);
    assert!(reading.state.changes);
    assert_eq!(reading.descriptions, vec!["npm", "go"]);
    assert!(reading.deps.dependencies.iter().all(
        |d| !["pkg:npm/left-pad", "pkg:npm/is-even"].contains(&d.identity.to_string().as_str())
    ));
    assert!(reading.deps.unread.is_empty(), "{:?}", reading.deps.unread);
    let react = reading
        .deps
        .dependencies
        .iter()
        .find(|d| d.identity.to_string() == "pkg:npm/react")
        .unwrap();
    assert_eq!(react.declarations.len(), 1);
    assert_eq!(
        react.declarations[0].location,
        "package.json#/dependencies/react"
    );
    let cobra = reading
        .deps
        .dependencies
        .iter()
        .find(|d| d.identity.to_string() == "pkg:golang/github.com/spf13/cobra")
        .unwrap();
    assert_eq!(cobra.pin(), Pin::Known("1.8.1".into()));
}

/// A checkout whose git tracks each file given, and a tiers declaration
/// where one is given.
fn tracked(files: &[(&str, &str)], config: Option<&str>) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let repo = dir.path();
    git(repo, &["init", "-q", "-b", "main"]);
    for (path, text) in files {
        let file = repo.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
        git(repo, &["add", path]);
    }
    if let Some(config) = config {
        std::fs::create_dir_all(repo.join(".config")).unwrap();
        std::fs::write(repo.join(".config/headwater.toml"), config).unwrap();
    }
    dir
}

const PACKAGE_JSON: &str = r#"{"dependencies": {"react": "^18.2.0"}}"#;
const CARGO_TOML: &str =
    "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\n";
const WATCH: &str =
    "[[entry]]\nname = \"mise\"\npurl = \"pkg:github/jdx/mise\"\npin = \"2026.10.10\"\n";

fn identities(reading: &headwater_core::Reading) -> Vec<String> {
    reading
        .deps
        .dependencies
        .iter()
        .map(|d| d.identity.to_string())
        .collect()
}

/// With no binding, every description that recognises a tracked file reads
/// it, and the reading names each.
#[test]
fn fifty_one_a_reading_names_every_recognising_description() {
    let dir = tracked(
        &[
            ("flake.lock", LOCK),
            ("package.json", PACKAGE_JSON),
            ("Cargo.toml", CARGO_TOML),
        ],
        None,
    );
    let reading = read_repository(dir.path());
    assert_eq!(reading.descriptions, vec!["nix-flake", "npm", "cargo"]);
    assert_eq!(
        identities(&reading),
        vec![
            "pkg:cargo/serde",
            "pkg:github/boomdrivedev/sluice",
            "pkg:npm/react"
        ]
    );

    let empty = tracked(&[("README.md", "# nothing\n")], None);
    let reading = read_repository(empty.path());
    assert!(reading.descriptions.is_empty());
    assert!(reading.deps.dependencies.is_empty());
}

/// A binding that names one description binds it alone.
#[test]
fn sixty_seven_a_binding_names_one_description() {
    let dir = tracked(
        &[
            ("flake.lock", LOCK),
            ("package.json", PACKAGE_JSON),
            ("Cargo.toml", CARGO_TOML),
        ],
        Some("[binding]\ndependency_descriptions = [\"npm\"]\n"),
    );
    let reading = read_repository(dir.path());
    assert_eq!(reading.descriptions, vec!["npm"]);
    assert_eq!(identities(&reading), vec!["pkg:npm/react"]);
}

/// The binding names the dependency descriptions by their profiles' names,
/// and no other is read.
#[test]
fn sixty_seven_the_binding_names_the_dependency_descriptions() {
    let dir = tracked(
        &[
            ("flake.lock", LOCK),
            ("package.json", PACKAGE_JSON),
            ("Cargo.toml", CARGO_TOML),
            (".config/headwater-watch.toml", WATCH),
        ],
        Some("[binding]\ndependency_descriptions = [\"npm\", \"watch-list\"]\n"),
    );
    let reading = read_repository(dir.path());
    assert_eq!(reading.descriptions, vec!["npm", "watch-list"]);
    assert_eq!(
        identities(&reading),
        vec!["pkg:github/jdx/mise", "pkg:npm/react"]
    );
}

/// A description the binding names is named by the reading, whether or not
/// it finds a file the checkout tracks.
#[test]
fn sixty_seven_a_bound_description_that_finds_no_file() {
    let dir = tracked(
        &[("package.json", PACKAGE_JSON), ("Cargo.toml", CARGO_TOML)],
        Some("[binding]\ndependency_descriptions = [\"npm\", \"watch-list\"]\n"),
    );
    let reading = read_repository(dir.path());
    assert_eq!(reading.descriptions, vec!["npm", "watch-list"]);
    assert_eq!(identities(&reading), vec!["pkg:npm/react"]);
    assert!(reading.deps.unread.is_empty(), "{:?}", reading.deps.unread);
}

const DEVENV_YAML: &str =
    "inputs:\n  schemas:\n    url: github:boomdrivedev/schemas/3713d3138a934704e357f70c646e2c693f96c8ba\n    flake: false\n";
const DEVENV_LOCK: &str = r#"{"nodes": {
  "schemas": {"locked": {"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "3713d3138a934704e357f70c646e2c693f96c8ba"},
              "original": {"type": "github", "owner": "boomdrivedev", "repo": "schemas", "rev": "3713d3138a934704e357f70c646e2c693f96c8ba"}},
  "root": {"inputs": {"schemas": "schemas"}}}, "root": "root", "version": 7}"#;

/// With no binding, a checkout that tracks `devenv.lock` is read by the
/// devenv description, beside each other that recognises a file.
#[test]
fn branch_pin_reading_names_devenv_where_the_checkout_tracks_its_lock() {
    let dir = tracked(
        &[
            ("devenv.yaml", DEVENV_YAML),
            ("devenv.lock", DEVENV_LOCK),
            ("Cargo.toml", CARGO_TOML),
        ],
        None,
    );
    let reading = read_repository(dir.path());
    assert_eq!(reading.descriptions, vec!["devenv", "cargo"]);
    assert_eq!(
        identities(&reading),
        vec!["pkg:cargo/serde", "pkg:github/boomdrivedev/schemas"]
    );
    let schemas = &reading.deps.dependencies[1].declarations[0];
    assert_eq!(schemas.location, "devenv.lock#/nodes/schemas");
    assert_eq!(schemas.claims, vec!["devenv.yaml:3".to_string()]);
}

/// A binding that names `devenv` alone binds it, and no other is read.
#[test]
fn branch_pin_reading_binds_devenv_alone_where_named() {
    let dir = tracked(
        &[
            ("devenv.yaml", DEVENV_YAML),
            ("devenv.lock", DEVENV_LOCK),
            ("flake.lock", LOCK),
            ("Cargo.toml", CARGO_TOML),
        ],
        Some("[binding]\ndependency_descriptions = [\"devenv\"]\n"),
    );
    let reading = read_repository(dir.path());
    assert_eq!(reading.descriptions, vec!["devenv"]);
    assert_eq!(
        identities(&reading),
        vec!["pkg:github/boomdrivedev/schemas"]
    );
    assert!(reading.deps.unread.is_empty(), "{:?}", reading.deps.unread);
}

const WORKFLOW: &str = "name: ci
on: push
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4.2.2
      - uses: docker://alpine:3.20.3
";
const CARGO_TOML_WITH_GIT: &str = "[package]\nname = \"solo\"\nversion = \"0.1.0\"\n\n[dependencies]\nserde = \"1\"\nweir-capture = { git = \"https://github.com/boomdrivedev/weir\", rev = \"4b7bdae\" }\n";
const CARGO_LOCK: &str = r#"
version = 4

[[package]]
name = "solo"
version = "0.1.0"
dependencies = ["serde", "weir-capture"]

[[package]]
name = "serde"
version = "1.0.215"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "weir-capture"
version = "0.3.0"
source = "git+https://github.com/boomdrivedev/weir?rev=4b7bdae#4b7bdae0c1d2e3f4a5b6c7d8e9f0a1b2c3d4e5f6"
"#;
const PACKAGE_JSON_WITH_GITHUB: &str =
    r#"{"dependencies": {"react": "^18.2.0", "cli": "github:acme/cli#v1.2.0"}}"#;
const PACKAGE_LOCK: &str = r#"{"lockfileVersion": 3, "packages": {
  "": {"dependencies": {"react": "^18.2.0", "cli": "github:acme/cli#v1.2.0"}},
  "node_modules/react": {"version": "18.3.1"},
  "node_modules/cli": {"version": "1.2.0", "resolved": "git+ssh://git@github.com/acme/cli.git#4b7bdae0c1f5e3a2b9d8c7f6e5d4c3b2a1f0e9d8"}
}}"#;
const PYPROJECT: &str = r#"[project]
name = "app"
dependencies = ["fastapi>=0.110", "tool @ git+https://github.com/acme/tool.git@v1.2.0"]
"#;
const GO_MOD: &str = "module example.com/m\n\nrequire github.com/spf13/cobra v1.8.0\n";
const MISE_TOML: &str = "[tools]\n\"github:jdx/mise\" = \"2026.10.10\"\n\"cargo:cargo-deny\" = \"0.16.2\"\n\"npm:@biomejs/biome\" = \"1.9.4\"\n\"pipx:black\" = \"24.10.0\"\n\"go:golang.org/x/tools/gopls\" = \"0.16.2\"\n";
const DOCKERFILE: &str = "FROM node:22.11.0\n";

/// A checkout that tracks a file of each description, declaring a
/// dependency of each type that description can declare: each identity
/// read is of a type the description of each of its declarations can
/// declare, and each type each description but the watch list can declare
/// is read by it.
#[test]
fn unread_scope_each_identity_is_of_its_descriptions_types() {
    let dir = tracked(
        &[
            ("flake.lock", LOCK),
            ("devenv.yaml", DEVENV_YAML),
            ("devenv.lock", DEVENV_LOCK),
            (".github/workflows/ci.yml", WORKFLOW),
            ("Cargo.toml", CARGO_TOML_WITH_GIT),
            ("Cargo.lock", CARGO_LOCK),
            ("package.json", PACKAGE_JSON_WITH_GITHUB),
            ("package-lock.json", PACKAGE_LOCK),
            ("pyproject.toml", PYPROJECT),
            ("go.mod", GO_MOD),
            ("mise.toml", MISE_TOML),
            ("Dockerfile", DOCKERFILE),
            (".config/headwater-watch.toml", WATCH),
        ],
        None,
    );
    let reading = read_repository(dir.path());
    assert!(reading.deps.unread.is_empty(), "{:?}", reading.deps.unread);
    assert_eq!(
        reading.descriptions,
        DESCRIPTIONS
            .iter()
            .map(|(profile, _, _)| profile.to_string())
            .collect::<Vec<_>>()
    );
    for dependency in &reading.deps.dependencies {
        for declaration in &dependency.declarations {
            let types = types_of(&declaration.description)
                .unwrap_or_else(|| panic!("{} is no description", declaration.description));
            assert!(
                types.holds(dependency.identity.kind()),
                "{} declares {}, of a type it is not taken to declare",
                declaration.description,
                dependency.identity
            );
        }
    }
    for (profile, types, _) in DESCRIPTIONS {
        // The watch list can declare every type, and none is listed.
        let Types::Of(kinds) = types else { continue };
        for kind in kinds {
            assert!(
                reading
                    .deps
                    .dependencies
                    .iter()
                    .any(|d| d.identity.kind() == *kind
                        && d.declarations.iter().any(|x| x.description == profile)),
                "{profile} read no identity of the type {kind}"
            );
        }
    }
    assert_eq!(types_of("tiers declaration"), None);
}
