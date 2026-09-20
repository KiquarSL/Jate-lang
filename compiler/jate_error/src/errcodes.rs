#[derive(Debug, Clone, PartialEq)]
pub enum ErrCode {
    FailedParseValue,
    UnknownEscapeSequence
}