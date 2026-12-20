#[derive(Debug, Clone, PartialEq)]
enum TokenKind {
    LeftParen = 0,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minux,
    Plus,
    Semicolon,
    Slash,
    Star,

    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    Identifier,
    String,
    Number,

    And,
    Class,
    Else,
    False,
    Fun,
    For,
    If,
    Nil,
    Or,
    Print,
    Return,
    Super,
    This,
    True,
    Var,
    While,

    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    String(String),
    Number(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token<'a> {
    pub token_type: TokenKind,
    pub lexeme: &'a str,
    pub literal: Option<Literal>,
    pub line: usize,
}

// Scanner(String source)
// List<Token> scanTokens()
// void scanToken()
// void identifier()
// void number()
// void string()
// boolean match(char expected)
// char peek()
// char peekNext()
// boolean isAlpha(char c)
// boolean isAlphaNumeric(char c)
// boolean isDigit(char c)
// boolean isAtEnd()
// char advance()
// void addToken(TokenType type)
// void addToken(TokenType type, Object literal)
pub struct Scanner<'a> {
    source: &'a str,
    bytes: &'a [u8],
    tokens: Vec<Token<'a>>,
    start: usize,
    current: usize,
    line: usize,
}

impl<'a> Scanner<'a> {
    pub fn new(source: &'a str) -> Self {}
    pub fn scan_tokens(&mut self) -> Vec<Token<'a>> {} // or Result<Vec<Token<'a>>, ...>

    fn scan_token(&mut self) {}
    fn identifier(&mut self) {}
    fn number(&mut self) {}
    fn string(&mut self) {}

    fn match_char(&mut self, expected: u8) -> bool {}
    fn peek(&self) -> u8 {}
    fn peek_next(&self) -> u8 {}

    fn is_alpha(c: u8) -> bool {}
    fn is_alpha_numeric(c: u8) -> bool {}
    fn is_digit(c: u8) -> bool {}

    fn is_at_end(&self) -> bool {}
    fn advance(&mut self) -> u8 {}
    fn add_token(&mut self, token_type: TokenType) {}
}
