//! `headwater adapter`, held to millpond's own reading of an adapter that it
//! trusts: its `run::vouched` takes a declaration listed by an absolute path
//! whose program is an absolute path, and its `run::run` starts that program
//! in the declaration's folder. Both read a declaration by weir-capture, as
//! these tests do.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use weir_capture::{read_declarations, Declaration};

#[allow(dead_code, reason = "these tests ask timber nothing")]
mod support;

const PLUGIN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../plugins/boomdrive");

/// A folder of the test's own, by the path the system gives it once every
/// link is followed, with a `bin` whose `headwater` is a link to the program.
fn computer() -> (tempfile::TempDir, PathBuf) {
    let scratch = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(scratch.path()).unwrap();
    fs::create_dir(root.join("bin")).unwrap();
    symlink(support::program(), root.join("bin/headwater")).unwrap();
    (scratch, root)
}

/// `program adapter --into installed`, run in `root` with its `bin` on `PATH`.
fn install(root: &Path, program: &str) -> Output {
    Command::new("/bin/sh")
        .args(["-c", "\"$0\" adapter --into installed", program])
        .current_dir(root)
        .env("PATH", root.join("bin"))
        .output()
        .unwrap()
}

fn declared(path: &Path) -> Declaration {
    let mut all = read_declarations(&fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(all.len(), 1);
    all.remove(0)
}

/// What the declaration's program prints of its version, started as millpond
/// starts it, in the declaration's folder, and found by no search.
fn version(declaration: &Path) -> String {
    let output = Command::new(&declared(declaration).command[0])
        .arg("--version")
        .current_dir(declaration.parent().unwrap())
        .env("PATH", "")
        .output()
        .unwrap();
    String::from_utf8(output.stdout).unwrap()
}

/// The path of the declaration that `output` printed, where it says that the
/// adapter was installed.
fn printed(output: &Output) -> PathBuf {
    let said = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{said}");
    let line = String::from_utf8(output.stdout.clone()).unwrap();
    PathBuf::from(line.strip_suffix('\n').unwrap())
}

#[test]
fn the_installed_adapter_is_one_that_millpond_trusts() {
    let own = declared(&Path::new(PLUGIN).join("adapter.toml"));
    assert_eq!(own.command[0], "headwater", "a path of one computer");

    for program in ["headwater", "bin/headwater", "./bin/headwater"] {
        let (_scratch, root) = computer();
        let declaration = printed(&install(&root, program));
        assert_eq!(declaration, root.join("installed/adapter.toml"));

        let installed = declared(&declaration);
        let named = Path::new(&installed.command[0]);
        assert!(named.is_absolute(), "{program}: {}", named.display());
        assert_eq!(named, root.join("bin/headwater"), "{program}");
        assert!(version(&declaration).starts_with("headwater tree "));

        // Nothing but the program differs from the plugin's own.
        let by_name = Declaration {
            command: own.command.clone(),
            ..installed.clone()
        };
        assert_eq!(by_name, own);
        assert_eq!(installed.command[1..], own.command[1..]);
        assert_eq!(
            fs::read(root.join("installed").join(&installed.config)).unwrap(),
            fs::read(Path::new(PLUGIN).join(&own.config)).unwrap()
        );
    }
}

#[test]
fn an_update_moves_the_program_that_the_installed_adapter_starts() {
    let (_scratch, root) = computer();
    let declaration = printed(&install(&root, "headwater"));

    let newer = root.join("newer");
    fs::write(&newer, "#!/bin/sh\necho headwater 9.9.9\n").unwrap();
    let mut rights = fs::metadata(&newer).unwrap().permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut rights, 0o755);
    fs::set_permissions(&newer, rights).unwrap();
    fs::remove_file(root.join("bin/headwater")).unwrap();
    symlink(&newer, root.join("bin/headwater")).unwrap();

    assert_eq!(version(&declaration), "headwater 9.9.9\n");
}

/// A path may hold a character that TOML writes in another way.
#[test]
fn a_program_in_a_folder_of_any_name_is_named_as_it_is() {
    let (_scratch, root) = computer();
    let folder = "it's a \"bin\" \\ of 'mine'";
    fs::rename(root.join("bin"), root.join(folder)).unwrap();
    let declaration = printed(&install(&root, &format!("{folder}/headwater")));
    assert_eq!(
        Path::new(&declared(&declaration).command[0]),
        root.join(folder).join("headwater")
    );
}

#[test]
fn an_install_replaces_headwaters_declaration_and_no_other() {
    let (_scratch, root) = computer();
    let path = printed(&install(&root, "headwater"));
    let first = fs::read_to_string(&path).unwrap();
    assert_eq!(printed(&install(&root, "headwater")), path);
    assert_eq!(fs::read_to_string(&path).unwrap(), first);

    let feeds =
        "\n[adapter.feeds]\ncommand = [\"/opt/feeds\"]\nconfig = \"feeds.json\"\nsecrets = []\n";
    for (held, why) in [
        (format!("{first}{feeds}"), "`feeds`"),
        ("[adapter".to_string(), "not TOML"),
    ] {
        fs::write(&path, &held).unwrap();
        let refused = install(&root, "headwater");
        assert_eq!(refused.status.code(), Some(1));
        let said = String::from_utf8(refused.stderr).unwrap();
        assert!(said.contains(why), "{said}");
        assert_eq!(fs::read_to_string(&path).unwrap(), held);
    }
}
