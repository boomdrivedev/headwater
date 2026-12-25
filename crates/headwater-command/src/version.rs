//! What `headwater --version` prints after the program's name: the version
//! that headwater's installer wrote in `headwater.version` beside the
//! executable (a-tool-reads-its-version-from-the-package-that-installed-it),
//! then the tree and the build that the program hands this library
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::fs;
use std::path::Path;

use headwater_store::open;
use weir_resident::version::Version;

/// The file beside the executable in which an installer writes the version.
const FILE: &str = "headwater.version";

/// What the program names its build by.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    /// The tree id of the checkout that the program was built from.
    pub tree: &'static str,
    /// `<compiler> for <target>`.
    pub built_by: &'static str,
}

impl Build {
    /// The build as the store's tables are named by it
    /// (every-copy-of-a-stores-tables-names-the-build-that-filled-them).
    pub(crate) fn of_store(self) -> open::Build {
        open::Build::new(self.tree, self.built_by)
    }
}

/// The line of `build`, installed as `version` where that is known, with no
/// program's name, which clap writes before it.
pub(crate) fn line(build: Build, version: Option<&Version>) -> String {
    let Build { tree, built_by } = build;
    match version {
        Some(version) => format!("{version}, tree {tree}, built by {built_by}"),
        None => format!("tree {tree}, built by {built_by}"),
    }
}

/// The version that the installer of `executable` wrote in the folder that
/// holds it, once every link to it is followed. A file that is missing, or
/// that holds anything but one line of a version, gives none.
pub(crate) fn installed(executable: &Path) -> Option<Version> {
    let executable = fs::canonicalize(executable).ok()?;
    let text = fs::read_to_string(executable.with_file_name(FILE)).ok()?;
    Version::parse(text.strip_suffix('\n').unwrap_or(&text))
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;

    const BUILD: Build = Build {
        tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        built_by: "rustc 0.0.0 for a-test",
    };

    const WITH_NO_VERSION: &str =
        "tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test";

    fn line_of(executable: &Path) -> String {
        line(BUILD, installed(executable).as_ref())
    }

    /// The version is read beside the program itself, through each link to
    /// it, and not beside a link.
    #[test]
    fn an_installed_headwater_names_its_version_first() {
        let scratch = tempfile::tempdir().unwrap();
        let (package, bin) = (scratch.path().join("package"), scratch.path().join("bin"));
        fs::create_dir_all(&package).unwrap();
        fs::create_dir_all(&bin).unwrap();
        fs::write(package.join("headwater"), "").unwrap();
        symlink(package.join("headwater"), scratch.path().join("headwater")).unwrap();
        symlink("../headwater", bin.join("headwater")).unwrap();
        fs::write(bin.join(FILE), "9.9.9\n").unwrap();
        assert_eq!(line_of(&bin.join("headwater")), WITH_NO_VERSION);

        for text in ["0.7.0-bolt.a-bolt.2\n", "0.7.0-bolt.a-bolt.2"] {
            fs::write(package.join(FILE), text).unwrap();
            assert_eq!(
                line_of(&bin.join("headwater")),
                format!("0.7.0-bolt.a-bolt.2, {WITH_NO_VERSION}")
            );
        }
    }

    #[test]
    fn a_file_that_holds_no_one_version_gives_none() {
        let scratch = tempfile::tempdir().unwrap();
        let executable = scratch.path().join("headwater");
        fs::write(&executable, "").unwrap();
        for text in [
            "",
            "\n",
            "v0.7.0\n",
            "0.7.0+build.7\n",
            "0.7.0\n0.8.0\n",
            "0.7.0\n\n",
            " 0.7.0\n",
            "0.7\n",
        ] {
            fs::write(scratch.path().join(FILE), text).unwrap();
            assert_eq!(line_of(&executable), WITH_NO_VERSION, "{text:?}");
        }
    }
}
