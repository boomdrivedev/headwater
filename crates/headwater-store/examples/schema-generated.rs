//! `store:schema-generated`: fails naming each file of the store's
//! `src/events/` that is not what weir's generator writes from `schema/`
//! now. It runs no test and writes nothing.

#[path = "schema-generated/check.rs"]
mod check;

use std::process::ExitCode;

fn main() -> ExitCode {
    let generated = check::generated();
    match check::differences(&check::schema(), &generated) {
        Ok(found) if found.is_empty() => {
            println!(
                "schema-generated: {} is what weir writes from the schema",
                generated.display()
            );
            ExitCode::SUCCESS
        }
        Ok(found) => {
            for difference in found {
                eprintln!("schema-generated: {difference}");
            }
            eprintln!(
                "schema-generated: rewrite it with `weir schema gen schema --rust crates/headwater-store/src/events`"
            );
            ExitCode::FAILURE
        }
        Err(why) => {
            eprintln!("schema-generated: {why}");
            ExitCode::FAILURE
        }
    }
}
