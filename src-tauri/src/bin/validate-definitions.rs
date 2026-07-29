use std::{env, fs, process::ExitCode};

use agent_show::AgentDefinitionCatalog;

fn main() -> ExitCode {
    let mut arguments = env::args_os().skip(1);
    let path = arguments.next();
    if arguments.next().is_some() {
        eprintln!("Usage: validate-definitions [catalog.json]");
        return ExitCode::from(2);
    }

    let source = match path {
        Some(path) => match fs::read_to_string(path) {
            Ok(source) => source,
            Err(_) => {
                eprintln!("Definition catalog could not be read");
                return ExitCode::from(2);
            }
        },
        None => match AgentDefinitionCatalog::built_in() {
            Ok(catalog) => {
                print_success(&catalog);
                return ExitCode::SUCCESS;
            }
            Err(_) => {
                eprintln!("Built-in Definition catalog is invalid");
                return ExitCode::from(1);
            }
        },
    };

    match AgentDefinitionCatalog::from_json(&source) {
        Ok(catalog) => {
            print_success(&catalog);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Definition catalog is invalid: {error}");
            ExitCode::from(1)
        }
    }
}

fn print_success(catalog: &AgentDefinitionCatalog) {
    println!(
        "Definition catalog valid: schemaVersion={} agents={}",
        catalog.schema_version(),
        catalog.agents().len()
    );
}
