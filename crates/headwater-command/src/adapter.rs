//! `headwater adapter`: the plugin's adapter written onto this computer, its
//! declaration naming this program by its full path.

use std::env;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use headwater_boomdrive::declaration;

/// The full path by which this process was started, its links not followed.
/// An update moves such a link, a Nix profile's or Homebrew's, to the new
/// program, and the file that the link leads to today may be gone by then.
fn started_as() -> Result<PathBuf, String> {
    let running = env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|error| format!("this program's own file: {error}"))?;
    let name = env::args_os().next().unwrap_or_default();
    let path = env::var_os("PATH").unwrap_or_default();
    find(&name, &path, &running).ok_or_else(|| {
        format!(
            "it was started as `{}`, which leads to no {}: start it by its full path",
            name.display(),
            running.display()
        )
    })
}

/// The full path that `name` stands for, by itself where it is a path and in
/// a folder of `path` where it is a bare name, that leads to the program
/// `running`.
fn find(name: &OsStr, path: &OsStr, running: &Path) -> Option<PathBuf> {
    let named = Path::new(name);
    let places = if named.components().count() > 1 {
        vec![named.to_path_buf()]
    } else {
        env::split_paths(path).map(|dir| dir.join(named)).collect()
    };
    places
        .into_iter()
        .find(|place| fs::canonicalize(place).is_ok_and(|file| file == running))
        .and_then(|place| std::path::absolute(place).ok())
}

/// Writes the adapter into `folder`, and gives its declaration's full path.
pub(crate) fn install(folder: &Path) -> Result<PathBuf, String> {
    declaration::install(&started_as()?, folder)
}
