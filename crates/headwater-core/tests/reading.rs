//! One reading of a checkout, which names its commit and whether it holds
//! changes the commit does not, and changes nothing in it.

use std::path::Path;
use std::process::Command;

use headwater_core::{
    read_repository, read_with_base, BaseSettings, DependencyChannel, Files, Identity, Pin,
};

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

/// A checkout's reading reads its flake under its binding: the closed
/// `boomdrive` binary, a file of boomdrive-cloud's component `boomdrive`,
/// is boomdrive-cloud's pin where `.config/headwater.toml` names that
/// component.
#[test]
fn component_archive_a_checkouts_reading_takes_its_binding() {
    let url = "https://registry.timber.dev/boomdrive/boomdrive/boomdrivedev/boomdrive-cloud/boomdrive-v1.4.0/boomdrive-aarch64-darwin.tar.gz";
    let lock = format!(
        r#"{{"nodes": {{
  "boomdrive-aarch64-darwin": {{"flake": false,
    "locked": {{"narHash": "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=", "type": "tarball", "url": "{url}"}},
    "original": {{"type": "tarball", "url": "{url}"}}}},
  "root": {{"inputs": {{"boomdrive-aarch64-darwin": "boomdrive-aarch64-darwin"}}}}}},
  "root": "root", "version": 7}}"#
    );
    let nix = format!("{{\n  inputs.boomdrive-aarch64-darwin = {{\n    url = \"{url}\";\n    flake = false;\n  }};\n}}\n");
    let dir = tracked(
        &[("flake.lock", &lock), ("flake.nix", &nix)],
        Some("[[timber]]\nidentities = [\"pkg:github/boomdrivedev/boomdrive-cloud\"]\nchannel = \"stable\"\ncomponent = \"boomdrive\"\n"),
    );
    let reading = read_repository(dir.path());
    assert!(reading.deps.unread.is_empty(), "{:?}", reading.deps.unread);
    assert_eq!(
        identities(&reading),
        vec!["pkg:github/boomdrivedev/boomdrive-cloud"]
    );
    let closed = &reading.deps.dependencies[0];
    assert_eq!(closed.pin(), Pin::Known("1.4.0".into()));
    assert_eq!(
        closed.declarations[0].claims,
        vec!["flake.nix:3".to_string()]
    );
}

/// Writes each file of `files` in the checkout `repo`, and has git track it.
fn write_tracked(repo: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let file = repo.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
        git(repo, &["add", name]);
    }
}

/// A checkout whose one commit, on `main`, holds `files`.
fn committed(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q", "-b", "main"]);
    write_tracked(dir.path(), files);
    git(dir.path(), &["commit", "-q", "-m", "fixture"]);
    dir
}

const SETTINGS: &str = ".config/headwater.toml";

/// cli's archive, a file of the component `cli` of acme's tools.
const COMPONENTS_ARCHIVE: &str = r#"{"nodes": {
  "cli": {"flake": false, "original": {"type": "tarball",
    "url": "https://registry.timber.dev/acme/acme/acme/tools/v1.3.0/cli-x86_64-linux.tar.gz"}},
  "root": {"inputs": {"cli": "cli"}}}, "root": "root", "version": 7}"#;

const COMPONENT: &str = "[[timber]]\nidentities = [\"pkg:github/acme/tools\"]\nchannel = \"stable\"\ncomponent = \"cli\"\n";

/// The change adds the entry that names the archive's component, and moves
/// nothing: the base's archive is read as a pin of the tool too.
#[test]
fn base_reading_reads_both_sides_under_one_binding() {
    let dir = committed(&[("flake.lock", COMPONENTS_ARCHIVE), (SETTINGS, "")]);
    write_tracked(dir.path(), &[(SETTINGS, COMPONENT)]);
    let (reading, base) = read_with_base(dir.path(), "main").unwrap();
    assert_eq!(base.revision, "main");
    assert_eq!(Some(&base.commit), reading.state.commit.as_ref());
    assert_eq!(reading.deps.dependencies.len(), 1);
    assert_eq!(base.deps, reading.deps);
    assert_eq!(reading.deps, read_repository(dir.path()).deps);
}

#[test]
fn base_reading_with_no_settings_binds_what_the_checkout_binds() {
    let dir = committed(&[
        ("flake.lock", LOCK),
        (
            "go.mod",
            "module m\n\nrequire github.com/spf13/cobra v1.8.0\n",
        ),
    ]);
    write_tracked(
        dir.path(),
        &[(
            SETTINGS,
            "[binding]\ndependency_descriptions = [\"nix-flake\"]\n",
        )],
    );
    let (reading, base) = read_with_base(dir.path(), "main").unwrap();
    assert_eq!(base.settings, BaseSettings::None);
    assert_eq!(reading, read_repository(dir.path()));
    assert_eq!(base.descriptions, vec!["nix-flake".to_string()]);
    assert_eq!(base.deps, reading.deps);
}

#[test]
fn base_reading_with_refused_settings_says_why() {
    let dir = committed(&[("flake.lock", LOCK), (SETTINGS, "[[git]]\n")]);
    write_tracked(dir.path(), &[(SETTINGS, "")]);
    let (reading, base) = read_with_base(dir.path(), "main").unwrap();
    let BaseSettings::Refused(why) = &base.settings else {
        panic!("not refused: {:?}", base.settings)
    };
    assert!(why.contains("gives no branch"), "{why}");
    assert_eq!(reading, read_repository(dir.path()));
}

#[test]
fn base_reading_keeps_a_component_taken_out() {
    let dir = committed(&[("flake.lock", COMPONENTS_ARCHIVE), (SETTINGS, COMPONENT)]);
    write_tracked(dir.path(), &[(SETTINGS, "")]);
    assert!(read_repository(dir.path()).deps.dependencies.is_empty());
    let (reading, base) = read_with_base(dir.path(), "main").unwrap();
    let tools = Identity::github("acme", "tools");
    assert_eq!(reading.deps.dependencies[0].identity, tools);
    assert_eq!(base.deps, reading.deps);
    assert_eq!(
        reading.config.dependency_channel(&tools),
        Some(DependencyChannel::Timber {
            channel: "stable".into(),
            component: Some("cli".into())
        })
    );
    assert_eq!(reading.config.own_dependency_channel(&tools), None);
}

/// git gives a link in the place of `.config` as a link, and not the
/// settings behind it.
#[test]
fn base_reading_with_a_link_for_the_settings_folder_refuses_them() {
    let dir = committed(&[("flake.lock", LOCK), ("shared/headwater.toml", "")]);
    std::os::unix::fs::symlink("shared", dir.path().join(".config")).unwrap();
    git(dir.path(), &["add", ".config"]);
    git(dir.path(), &["commit", "-q", "-m", "link"]);
    let (_, base) = read_with_base(dir.path(), "main").unwrap();
    assert_eq!(
        base.settings,
        BaseSettings::Refused(".config is not a folder".into())
    );
}
