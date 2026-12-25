//! The `headwater` program run once. Its line is compared with the values
//! that its own build gave this test, so the test reads no commit of the
//! repository.

use std::process::Command;

#[test]
fn the_program_names_its_tree() {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("--version")
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
    let line = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        line,
        format!(
            "headwater tree {}, built by {}\n",
            env!("HEADWATER_TREE"),
            env!("HEADWATER_BUILD")
        )
    );
    assert!(env!("HEADWATER_BUILD").starts_with("rustc "));
    assert!(env!("HEADWATER_BUILD").contains(" for "));
    // The version of a manifest that names none.
    assert!(!line.contains("0.0.0"), "{line}");
}
