//! Makes the files of `answers/` anew: what `headwater capture` prints, one
//! file for each sort of its lines. `moon run command:answers` runs it, and
//! the test `answers` fails while a file differs.

#[path = "../tests/support/answers.rs"]
mod answers;

fn main() -> std::io::Result<()> {
    // Each is made before the folder goes, so a failure leaves it as it was.
    let (folder, files) = (answers::folder(), answers::made());
    if folder.exists() {
        std::fs::remove_dir_all(&folder)?;
    }
    for (path, bytes) in files {
        let file = folder.join(path);
        std::fs::create_dir_all(file.parent().expect("a file lies in a folder"))?;
        std::fs::write(file, bytes)?;
    }
    Ok(())
}
