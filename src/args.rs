use clap::Parser;
use std::io::{self, IsTerminal};
use std::path::PathBuf;
use uname::{CompilerOptions, Verbosity};

impl From<&Cli> for CompilerOptions {
    fn from(c: &Cli) -> Self {
        CompilerOptions {
            emit_tokens: c.emit_tokens.into(),
            emit_ast: c.emit_ast.into(),
            color: c.color.should_color(&io::stdout()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum ColorChoice {
    Auto,
    Always,
    Never,
}

// args.rs
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum VerbosityArg {
    None,
    Low,
    High,
}

#[derive(Parser)]
#[command(name = "uname", version, about = "a compiler")]
pub struct Cli {
    /// file to compile
    pub file: PathBuf,

    /// Debug the token stream
    #[arg(
    long,
    value_enum,
    default_value_t = VerbosityArg::None,
    num_args = 0..=1,
    default_missing_value = "low",
    )]
    pub emit_tokens: VerbosityArg,

    /// Debug the AST
    #[arg(
    long,
    value_enum,
    default_value_t = VerbosityArg::None,
    num_args = 0..=1,
    default_missing_value = "low",
    )]
    pub emit_ast: VerbosityArg,

    /// colored diagnostics
    #[arg(long, value_enum, default_value_t = ColorChoice::Auto)]
    pub color: ColorChoice,
}

impl From<VerbosityArg> for Verbosity {
    fn from(v: VerbosityArg) -> Self {
        match v {
            VerbosityArg::None => Verbosity::None,
            VerbosityArg::Low => Verbosity::Low,
            VerbosityArg::High => Verbosity::High,
        }
    }
}

impl ColorChoice {
    pub fn should_color(&self, stream: &impl IsTerminal) -> bool {
        match self {
            Self::Always => true,
            Self::Never => false,
            Self::Auto => {
                stream.is_terminal() && std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
            }
        }
    }
}
