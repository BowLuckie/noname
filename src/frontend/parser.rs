#[allow(dead_code)]
use crate::frontend::{Ctx, FileId, Token};

mod ast;
pub use ast::{Item, ItemKind, Module};

struct Parser<'ctx> {
    ctx: &'ctx mut Ctx,
    tokens: &'ctx [Token],
    file: FileId,
    pos: usize,
}

pub(crate) fn parse(tokens: &[Token], file: FileId, ctx: &mut Ctx) -> Module {
    let mut p = Parser {
        ctx,
        tokens,
        file,
        pos: 0,
    };
    p.run()
}

impl Parser<'_> {
    pub fn run(&mut self) -> ast::Module {
        todo!()
    }
}
