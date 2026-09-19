mod parser;

#[cfg(test)]
mod tests;

pub use parser::{StmtItem, parse};

#[allow(unused_imports)]
pub(crate) use {
    parser::AstCursor,
    parser::{escape_symbol, word_to_char, word_to_float, word_to_int, word_to_string},
};
