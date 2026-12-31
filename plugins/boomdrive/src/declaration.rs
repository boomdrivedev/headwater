//! The adapter's declaration as a computer holds it: `adapter.toml` with the
//! program's full path in the place of its name, beside the schema of its
//! configuration. millpond trusts an adapter only where its declaration names
//! the program in full, and no file of this repository can name the path of
//! one computer, so what installs the adapter has the program write both
//! files, by `headwater adapter`.

use std::fs;
use std::path::{Path, PathBuf};

use weir_capture::read_declarations;

/// The declaration's file, beside the schema's.
pub const DECLARATION: &str = "adapter.toml";
const SCHEMA: &str = "config.schema.json";

/// The adapter's name in its declaration.
const ADAPTER: &str = "headwater";

const DECLARATION_TEXT: &str = include_str!("../adapter.toml");
const SCHEMA_TEXT: &str = include_str!("../config.schema.json");

/// The start of the declaration's command, which names the program.
const BY_NAME: &str = "command = [\"headwater\"";

/// The declaration that names `program`, or why none can.
fn naming(program: &Path) -> Result<String, String> {
    if !program.is_absolute() {
        return Err(format!("{} is not a full path", program.display()));
    }
    let program = program
        .to_str()
        .ok_or_else(|| format!("{} is not UTF-8, which a declaration is", program.display()))?;
    let (before, after) = DECLARATION_TEXT
        .split_once(BY_NAME)
        .ok_or("the plugin's declaration names no program `headwater`")?;
    let program = toml::Value::from(program);
    Ok(format!("{before}command = [{program}{after}"))
}

/// Refuses a file at `path` that declares anything but headwater's adapter,
/// or that cannot be read, since writing there would lose it.
fn replaceable(path: &Path) -> Result<(), String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let declared =
        read_declarations(&text).map_err(|error| format!("{}: {error}", path.display()))?;
    match declared.iter().find(|one| one.name != ADAPTER) {
        None => Ok(()),
        Some(other) => Err(format!(
            "{} declares the adapter `{}` too, and was left as it is: name another folder",
            path.display(),
            other.name
        )),
    }
}

/// Writes the declaration that names `program`, and the schema beside it,
/// into `folder`, which it makes where there is none, and gives the
/// declaration's full path. The declaration comes last and whole, in the
/// place of the one before it, so a run never reads a part of it.
pub fn install(program: &Path, folder: &Path) -> Result<PathBuf, String> {
    let said = |path: &Path, error: std::io::Error| format!("{}: {error}", path.display());
    let folder = std::path::absolute(folder).map_err(|error| said(folder, error))?;
    let declaration = folder.join(DECLARATION);
    let text = naming(program)?;
    replaceable(&declaration)?;
    fs::create_dir_all(&folder).map_err(|error| said(&folder, error))?;
    for (path, text) in [
        (folder.join(SCHEMA), SCHEMA_TEXT),
        (declaration.clone(), &text),
    ] {
        let new = path.with_extension("new");
        fs::write(&new, text).map_err(|error| said(&new, error))?;
        fs::rename(&new, &path).map_err(|error| said(&path, error))?;
    }
    Ok(declaration)
}
