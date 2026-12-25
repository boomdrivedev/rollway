//! `command:schema-generated`: fails naming each file of the store's events,
//! the rules' `src/events/`, that is not what weir's generator writes now
//! from `stores/rollway/` of the published schemas that the devenv shell
//! pins, and fails naming `ROLLWAY_PUBLISHED_SCHEMAS` where it is unset. It
//! runs no test and writes nothing.

#[path = "schema-generated/check.rs"]
mod check;

use std::process::ExitCode;

fn main() -> ExitCode {
    let generated = check::generated();
    let schema = match check::schema() {
        Ok(schema) => schema,
        Err(why) => {
            eprintln!("schema-generated: {why}");
            return ExitCode::FAILURE;
        }
    };
    match check::differences(&schema, &generated) {
        Ok(found) if found.is_empty() => {
            println!(
                "schema-generated: {} is what weir writes from {}",
                generated.display(),
                schema.display()
            );
            ExitCode::SUCCESS
        }
        Ok(found) => {
            for difference in found {
                eprintln!("schema-generated: {difference}");
            }
            eprintln!(
                "schema-generated: rewrite it with `weir schema gen \"$ROLLWAY_PUBLISHED_SCHEMAS/stores/rollway\" --rust crates/rules/src/events`"
            );
            ExitCode::FAILURE
        }
        Err(why) => {
            eprintln!("schema-generated: {why}");
            ExitCode::FAILURE
        }
    }
}
