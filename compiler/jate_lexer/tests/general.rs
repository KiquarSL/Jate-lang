use LiteralKind::*;
use StrPrefix::*;
use TokenKind::*;
use jate_lexer::*;

#[test]
fn test_all_tokens_with_positions() {
    let source = "'\\t' 'j' ; ^ ! != !? : :: := + - * / .. ..= . = == ( ) { } [ ] 124 3.1412 ident continue /* comment */ \"string\" // line comment";

    let expected: Vec<(TokenKind, u32, u32)> = vec![
        (Literal(Char), 0, 4), // '\t'
        (Whitespace, 4, 1),
        (Literal(Char), 5, 3), // 'j'
        (Whitespace, 8, 1),
        (Semi, 9, 1), // ;
        (Whitespace, 10, 1),
        (Caret, 11, 1), // ^
        (Whitespace, 12, 1),
        (Bang, 13, 1), // !
        (Whitespace, 14, 1),
        (Ne, 15, 2), // !=
        (Whitespace, 17, 1),
        (Unwrap, 18, 2), // !?
        (Whitespace, 20, 1),
        (Colon, 21, 1), // :
        (Whitespace, 22, 1),
        (Path, 23, 2), // ::
        (Whitespace, 25, 1),
        (Declare, 26, 2), // :=
        (Whitespace, 28, 1),
        (Plus, 29, 1), // +
        (Whitespace, 30, 1),
        (Minus, 31, 1), // -
        (Whitespace, 32, 1),
        (Star, 33, 1), // *
        (Whitespace, 34, 1),
        (Slash, 35, 1), // /
        (Whitespace, 36, 1),
        (Range, 37, 2), // ..
        (Whitespace, 39, 1),
        (RangeInclude, 40, 3), // ..=
        (Whitespace, 43, 1),
        (Dot, 44, 1), // .
        (Whitespace, 45, 1),
        (Assign, 46, 1), // =
        (Whitespace, 47, 1),
        (Eq, 48, 2), // ==
        (Whitespace, 50, 1),
        (LParen, 51, 1), // (
        (Whitespace, 52, 1),
        (RParen, 53, 1), // )
        (Whitespace, 54, 1),
        (LBrace, 55, 1), // {
        (Whitespace, 56, 1),
        (RBrace, 57, 1), // }
        (Whitespace, 58, 1),
        (LBracket, 59, 1), // [
        (Whitespace, 60, 1),
        (RBracket, 61, 1), // ]
        (Whitespace, 62, 1),
        (Literal(Int), 63, 3), // 124
        (Whitespace, 66, 1),
        (Literal(Float), 67, 6), // 3.1412
        (Whitespace, 73, 1),
        (Ident, 74, 5), // ident
        (Whitespace, 79, 1),
        (Ident, 80, 8), // continue
        (Whitespace, 88, 1),
        (BlockComment, 89, 13), // /* comment */
        (Whitespace, 102, 1),
        (Literal(String(No)), 103, 8), // "string"
        (Whitespace, 111, 1),
        (LineComment, 112, 15), // // line comment
    ];

    let tokens: Vec<Token> = tokenize(source).collect();

    assert_eq!(
        tokens.len(),
        expected.len(),
        "Number of tokens is invalis got {}, expected {}",
        tokens.len(),
        expected.len()
    );

    for (i, (tok, (exp_kind, exp_pos, exp_len))) in tokens.iter().zip(expected.iter()).enumerate() {
        assert_eq!(
            tok.kind, *exp_kind,
            "Token #{} kind: got {:?}, expected {:?}",
            i, tok.kind, exp_kind
        );
        assert_eq!(
            tok.pos, *exp_pos,
            "Token #{} pos: got {}, expected {}",
            i, tok.pos, exp_pos
        );
        assert_eq!(
            tok.len, *exp_len,
            "Token #{} len: got {}, expected {}",
            i, tok.len, exp_len
        );
    }

    // Check length of sum of tokens
    let total_len: u32 = tokens.iter().map(|t| t.len).sum();
    assert_eq!(
        total_len as usize,
        source.len(),
        "Sum length ({}) != source length ({})",
        total_len,
        source.len()
    );
}