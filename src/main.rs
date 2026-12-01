use std::process::ExitCode;

mod cli;
mod formatter;
mod lexer;
mod names;
mod parser;
mod project;
mod types;

#[cfg(test)]
mod tests;

fn main() -> ExitCode {
    match cli::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
