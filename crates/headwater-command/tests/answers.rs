//! The files of `answers/` are what `headwater capture` prints, byte for
//! byte, so a tool that tests its reader on them reads what headwater writes.

use std::collections::BTreeMap;
use std::path::Path;

#[path = "support/answers.rs"]
mod answers;

/// Each file under `folder`, by its path from it, with its bytes.
fn kept(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(next) = folders.pop() {
        for entry in std::fs::read_dir(&next).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(folder).unwrap().display().to_string();
                files.insert(name, std::fs::read(path).unwrap());
            }
        }
    }
    files
}

/// Each sort of line has its file and no file is of another, each the bytes
/// that the command prints. `moon run command:answers` makes them anew.
#[test]
fn answers_are_what_a_capture_prints() {
    let (kept, made) = (kept(&answers::folder()), answers::made());
    let names = |files: &BTreeMap<String, Vec<u8>>| files.keys().cloned().collect::<Vec<_>>();
    assert_eq!(names(&kept), names(&made));
    for (name, printed) in &made {
        assert_eq!(
            String::from_utf8_lossy(&kept[name]),
            String::from_utf8_lossy(printed),
            "answers/{name} is not what headwater prints: `moon run command:answers` makes it anew"
        );
    }
}
