use crate::args::Cli;
use clap::Parser;
use std::{panic, process::ExitCode};
use uname::{CompilerOptions, frontend::Frontend, utils::Color};

mod args;

fn main() -> ExitCode {
    panic::set_hook(Box::new(internal_compiler_error));
    let cli = Cli::parse();
    let mut frontend = Frontend::new();
    frontend.set_root(cli.file.display().to_string());
    let options = CompilerOptions::from(&cli);

    match frontend.run(&options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            print_errors(cli, frontend, e);
            ExitCode::FAILURE
        }
    }
}

fn print_errors(cli: Cli, frontend: Frontend, e: anyhow::Error) {
    let color = cli.color.should_color(&std::io::stderr());
    eprint!("{}", frontend.render_diagnostics(color));

    let (hl, reset) = if color {
        (Color::BrightRed.to_string(), Color::Reset.to_string())
    } else {
        Default::default()
    };
    eprintln!("{hl}error{reset}: {e}");
}

fn internal_compiler_error(info: &panic::PanicHookInfo<'_>) {
    let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = info.payload().downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    };

    let loc = info.location().map_or("unknown location".to_string(), |l| {
        format!("{}:{}:{}", l.file(), l.line(), l.column())
    });

    eprintln!("internal compiler error: {msg}");
    eprintln!("  at {loc}");
    eprintln!("  this is an interal compiler bug, not an issue with your code");
}
