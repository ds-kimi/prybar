//! `prybar`: Source engine model and package tool for people and agents.

mod cli;
mod output;
mod run;
mod update;

use clap::Parser;

fn main() -> std::process::ExitCode {
    let cli = match cli::Cli::try_parse() {
        Ok(cli) => cli,
        Err(e) => return refused(&e),
    };
    let out = output::Output {
        json: cli.json,
        quiet: cli.quiet,
    };
    let notice = update::Notice::start(&cli.command, &out);
    let code = run::run(cli.command, &out);
    notice.finish();
    std::process::ExitCode::from(code)
}

/// Bad arguments: clap's text on stderr as always, and with `--json` the
/// same error document as any other failure, so stdout is never empty.
fn refused(e: &clap::Error) -> std::process::ExitCode {
    let _ = e.print();
    let mut args = std::env::args_os().skip(1).take_while(|a| a != "--");
    if e.use_stderr() && args.any(|a| a == "--json") {
        let text = e.to_string();
        let message = text.trim().trim_start_matches("error: ").to_owned();
        let out = output::Output {
            json: true,
            quiet: true,
        };
        out.error(&prybar_service::ServiceError::Usage(message));
    }
    std::process::ExitCode::from(u8::try_from(e.exit_code()).unwrap_or(2))
}
