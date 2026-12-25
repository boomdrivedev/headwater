//! Whether a release's files are there: each address asked by GET, eight at
//! once, no body read. GET and never HEAD, which a registry may answer with
//! 404 for a file that is there.

use headwater_core::release_files::{FileAnswer, FileAnswers};

use crate::seams::{at_once, Http};

/// Each of `files` asked of `http`: a status of 200 to 299 says that it is
/// there, 404 that it is not, and any other, or no answer, that it is not
/// known, with why.
pub fn ask(http: &impl Http, files: &[String]) -> FileAnswers {
    let answers = at_once(files, |file| match http.status(file) {
        Ok(200..=299) => FileAnswer::There,
        Ok(404) => FileAnswer::NotThere("HTTP 404".to_string()),
        Ok(status) => FileAnswer::NotKnown(format!("HTTP {status}")),
        Err(why) => FileAnswer::NotKnown(why),
    });
    files.iter().cloned().zip(answers).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;
    use crate::seams::{key, Recorded};

    /// What asking for one file gives where its server's recorded answer is
    /// `answer`.
    fn answered(answer: Value) -> FileAnswer {
        let url = "https://github.com/acme/cli/releases/download/v1.3.0/cli-linux";
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("files");
        std::fs::create_dir(&folder).unwrap();
        let recorded = folder.join(format!("{}.json", key(url)));
        std::fs::write(recorded, answer.to_string()).unwrap();
        let mut answers = ask(&Recorded::new(root.path()), &[url.to_string()]);
        assert_eq!(answers.len(), 1);
        answers.remove(url).unwrap()
    }

    #[test]
    fn files_there_and_not_there() {
        assert_eq!(answered(json!({"status": 200})), FileAnswer::There);
        assert_eq!(answered(json!({"status": 206})), FileAnswer::There);
        assert_eq!(
            answered(json!({"status": 404})),
            FileAnswer::NotThere("HTTP 404".into())
        );
    }

    #[test]
    fn files_not_known_say_why() {
        for status in [302, 403, 410, 503] {
            assert_eq!(
                answered(json!({"status": status})),
                FileAnswer::NotKnown(format!("HTTP {status}"))
            );
        }
        assert_eq!(
            answered(json!({"error": "no route to host"})),
            FileAnswer::NotKnown("no route to host".into())
        );
    }
}
