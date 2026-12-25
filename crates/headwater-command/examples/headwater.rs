//! The command line as a program with a build's name of its own, which the
//! library's tests start in place of `headwater`, whose own is another at
//! each commit.

use std::process::ExitCode;

fn main() -> ExitCode {
    headwater_command::main(headwater_command::Build {
        tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
        built_by: "rustc 0.0.0 for a-test",
    })
}
