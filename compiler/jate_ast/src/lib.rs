//! Declarations of AST nodes

mod expr;
mod stmt;

pub type Ident = String;
pub type Block = Vec<stmt::Stmt>;

use std::fmt;

#[derive(Debug, Clone)]
pub struct Argument {
    ident: String,
    ty: jate_ast_ir::Type,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub pos: u32,
    pub len: u32
}

#[macro_export]
macro_rules! pos {
    ($pos: expr, $len: expr) => {
        $crate::jate_ast::Position {
            pos: $pos,
            len: $len
        }
    };
}

pub use expr::{BinOp, Expr, ExprKind, UnOp};
pub use stmt::{
    AssignOp, ClassField, ClassIdent, ClassMethod, ClassType, FunctionBase, IdentNode, Stmt,
    StmtKind, TraitMethod,
};

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.pos, self.pos + self.len)
    }
}