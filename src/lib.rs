pub mod frontend;
pub mod utils;

pub struct CompilerOptions {
    pub emit_tokens: Verbosity,
    pub emit_ast: Verbosity,
    pub color: bool,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Verbosity {
    None,
    Low,
    High,
}
