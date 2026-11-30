use crate::frontend::{FileId, Span, Spanned, StrId};

pub type Item = Spanned<ItemKind>;

pub enum ItemKind {
    Include(StrId),
}

pub struct Module {
    pub file: FileId,
    pub items: Vec<Item>,
}

impl Module {
    pub fn includes(&self) -> impl Iterator<Item = (StrId, Span)> + '_ {
        self.items.iter().map(|i| match i.kind {
            ItemKind::Include(path) => (path, i.span),
        })
    }
}
