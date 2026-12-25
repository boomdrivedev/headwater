//! The `headwater` program: the name of its build, which this package's
//! build script gives, handed to the library that holds the command line. A
//! commit compiles this package again, so it holds nothing else
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

use std::process::ExitCode;

fn main() -> ExitCode {
    headwater_command::main(headwater_command::Build {
        tree: env!("HEADWATER_TREE"),
        built_by: env!("HEADWATER_BUILD"),
    })
}
