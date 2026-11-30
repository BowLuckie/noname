use crate::Verbosity;
use crate::frontend::lexer::TokenRenderer;
use crate::{CompilerOptions, utils::Color};
use anyhow::{Context, anyhow};
use std::{
    collections::{HashSet, VecDeque},
    fmt::Write,
    fs, io,
    path::{Path, PathBuf},
};

mod common;
mod lexer;
mod parser;

pub use common::{
    CompileError, CompileFailed, Ctx, Diagnostic, ErrorKind, FileId, Interner, Literals, Severity,
    SourceFile, SourceMap, Span, Spanned, StrId, Sym,
};
pub use lexer::{Suffix, Token, TokenKind};
pub use parser::{Item, ItemKind, Module};

pub type PathLoaderFn = Box<dyn Fn(&Path) -> io::Result<String>>;

pub struct Frontend {
    sources: SourceMap,
    ctx: Ctx,
    root: Option<PathBuf>,
    loader: PathLoaderFn,
    out: Box<dyn io::Write>,
}

impl Frontend {
    pub fn new() -> Self {
        Self::with_loader(|p| fs::read_to_string(p))
    }

    pub fn with_output(mut self, out: impl io::Write + 'static) -> Self {
        self.out = Box::new(out);
        self
    }

    pub fn add_file(&mut self, name: impl Into<PathBuf>, text: impl Into<String>) -> FileId {
        self.sources.add(name.into(), text.into())
    }

    /// Lex a file already added with [`Frontend::add_file`].
    pub fn lex(&mut self, file: FileId) -> Vec<Token> {
        lexer::lex(&self.sources, file, &mut self.ctx)
    }

    /// Parse a token stream into a module
    pub fn parse(&mut self, tokens: &[Token], file: FileId) -> Module {
        parser::parse(tokens, file, &mut self.ctx)
    }

    pub fn ctx(&self) -> &Ctx {
        &self.ctx
    }

    pub fn run(&mut self, opts: &CompilerOptions) -> anyhow::Result<()> {
        // TODO: when parsing, collect all the includes and queue those files for lexing and parsing
        // avoiding cyclic imports

        let root = self.root.clone().context("no root loaded")?;
        let mut queue: VecDeque<PathBuf> = VecDeque::from([root]);
        let mut seen: HashSet<PathBuf> = HashSet::new();
        let mut modules: Vec<Module> = Vec::new();

        while let Some(path) = queue.pop_front() {
            let cannon = path.canonicalize().unwrap_or(path);

            if seen.contains(&cannon) {
                continue;
            }
            seen.insert(cannon.clone());

            let text = match (self.loader)(&cannon) {
                Ok(s) => s,
                Err(e) => {
                    self.io_error(format!(
                        "could not load file {} with error {e}",
                        cannon.display()
                    ));
                    return Err(anyhow!("error"));
                }
            };

            let id = self.sources.add(cannon, text);
            let tokens = self.lex(id);
            self.emit_tokens(opts, &tokens)?;

            let module = self.parse(&tokens, id);
            self.emit_ast(opts, module)?;
        }

        if self.ctx.has_error() {
            return Err(CompileFailed {
                errors: self.ctx.error_count(),
            }
            .into());
        }

        Ok(())
    }

    fn emit_tokens(
        &mut self,
        opts: &CompilerOptions,
        tokens: &Vec<Spanned<TokenKind>>,
    ) -> anyhow::Result<()> {
        if opts.emit_tokens > Verbosity::None {
            let (hl, reset) = if opts.color {
                (Color::Green.to_string(), Color::Reset.to_string())
            } else {
                Default::default()
            };
            writeln!(self.out, "{hl}Output tokens{reset}")?;
            writeln!(
                self.out,
                "{}",
                TokenRenderer::new(
                    tokens,
                    &self.sources,
                    &self.ctx,
                    opts.color,
                    opts.emit_tokens
                )
            )?;
        };
        Ok(())
    }

    pub fn set_root(&mut self, path: impl Into<PathBuf>) {
        self.root = Some(path.into());
    }

    fn with_loader(loader: impl Fn(&Path) -> io::Result<String> + 'static) -> Frontend {
        Frontend {
            loader: Box::new(loader),
            sources: Default::default(),
            ctx: Default::default(),
            root: Default::default(),
            out: Box::new(io::stdout()),
        }
    }

    pub fn render_diagnostics(&self, color: bool) -> String {
        let mut out = String::new();
        for d in &self.ctx.diags {
            let _ = writeln!(out, "{}", d.render(&self.sources, color));
        }

        out
    }

    fn emit_ast(&self, opts: &CompilerOptions, module: Module) -> anyhow::Result<()> {
        if opts.emit_ast > Verbosity::None {
            eprintln!("todo: emit_ast")
        }

        Ok(())
    }

    fn io_error(&mut self, msg: String) {
        self.ctx
            .diags
            .push(Diagnostic::error(Span::new(0, 0), ErrorKind::Io, msg));
    }
}

impl Default for Frontend {
    fn default() -> Self {
        Self::new()
    }
}
