use std::iter::Peekable;

use enum_display::EnumDisplay;
use miette::{Diagnostic, Error, SourceSpan};
use phf::phf_map;
use thiserror::Error;

#[derive(EnumDisplay, Debug, PartialEq, Eq, Clone, Copy)]
pub enum TokenType {
    // Single-character tokens.
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Comma,
    Dot,
    Minus,
    Plus,
    Semicolon,
    Slash,
    Star,

    // One or two character tokens.
    Bang,
    BangEqual,
    Equal,
    EqualEqual,
    Greater,
    GreaterEqual,
    Less,
    LessEqual,

    // Literals.
    Identifier,
    String,
    Number,

    // Keywords.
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
}
static KEYWORDS: phf::Map<&'static str, TokenType> = phf_map! {
     "and" => TokenType::And,
     "class" => TokenType::Class,
     "else" => TokenType::Else,
     "false" => TokenType::False,
     "for" => TokenType::For,
     "fun" => TokenType::Fun,
     "if" => TokenType::If,
     "nil" => TokenType::Nil,
     "or" => TokenType::Or,
     "print" => TokenType::Print,
     "return" => TokenType::Return,
     "super" => TokenType::Super,
     "this" => TokenType::This,
     "true" => TokenType::True,
     "var" => TokenType::Var,
     "while" => TokenType::While,
};

#[derive(Debug, PartialEq, Clone)]
pub struct Token {
    pub kind: TokenType,
    pub lexeme: String,
    pub literal: Option<f64>,
    pub line: usize,
    pub distance: Option<usize>,
}

impl Token {
    pub fn new(kind: TokenType, lexeme: String, line: usize) -> Self {
        Token {
            kind,
            lexeme,
            literal: None,
            line,
            distance: None,
        }
    }
    pub fn with_literal(mut self, literal: f64) -> Self {
        self.literal = Some(literal);
        self
    }
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} {} {:?}", self.kind, self.lexeme, self.literal)
    }
}

#[derive(Diagnostic, Error, Debug)]
#[error("Unexpected token '{token}'")]
struct UnexpectedCharacter {
    #[source_code]
    input: String,
    #[label("Unexpected character")]
    err_span: SourceSpan,

    pub token: char,
}
#[derive(Diagnostic, Error, Debug)]
#[error("Unterminated string")]
struct UnterminatedString {
    #[source_code]
    input: String,
    #[label("Unterminated string")]
    err_span: SourceSpan,
}

pub struct Lexer<'a> {
    input: &'a str,
    iter: Peekable<Box<dyn Iterator<Item = (usize, char)> + 'a>>,
    line: usize,
}
impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Lexer {
            input,
            iter: (Box::new(input.chars().enumerate())
                as Box<dyn Iterator<Item = (usize, char)> + 'a>)
                .peekable(),
            line: 1,
        }
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Result<Token, Error>;

    fn next(&mut self) -> Option<Self::Item> {
        while let Some((idx, c)) = self.iter.next() {
            match c {
                '(' => {
                    return Some(Ok(Token::new(
                        TokenType::LeftParen,
                        "(".to_string(),
                        self.line,
                    )));
                }
                ')' => {
                    return Some(Ok(Token::new(
                        TokenType::RightParen,
                        ")".to_string(),
                        self.line,
                    )));
                }
                '{' => {
                    return Some(Ok(Token::new(
                        TokenType::LeftBrace,
                        "{".to_string(),
                        self.line,
                    )));
                }
                '}' => {
                    return Some(Ok(Token::new(
                        TokenType::RightBrace,
                        "}".to_string(),
                        self.line,
                    )));
                }
                ',' => {
                    return Some(Ok(Token::new(TokenType::Comma, ",".to_string(), self.line)));
                }
                '.' => {
                    return Some(Ok(Token::new(TokenType::Dot, ".".to_string(), self.line)));
                }
                '-' => {
                    return Some(Ok(Token::new(TokenType::Minus, "-".to_string(), self.line)));
                }
                '+' => {
                    return Some(Ok(Token::new(TokenType::Plus, "+".to_string(), self.line)));
                }
                ';' => {
                    return Some(Ok(Token::new(
                        TokenType::Semicolon,
                        ";".to_string(),
                        self.line,
                    )));
                }
                '*' => {
                    return Some(Ok(Token::new(TokenType::Star, "*".to_string(), self.line)));
                }
                '!' => {
                    if let Some((_, '=')) = self.iter.peek() {
                        self.iter.next();
                        return Some(Ok(Token::new(
                            TokenType::BangEqual,
                            "!=".to_string(),
                            self.line,
                        )));
                    } else {
                        return Some(Ok(Token::new(TokenType::Bang, "!".to_string(), self.line)));
                    }
                }
                '=' => {
                    if let Some((_, '=')) = self.iter.peek() {
                        self.iter.next();
                        return Some(Ok(Token::new(
                            TokenType::EqualEqual,
                            "==".to_string(),
                            self.line,
                        )));
                    } else {
                        return Some(Ok(Token::new(TokenType::Equal, "=".to_string(), self.line)));
                    }
                }
                '<' => {
                    if let Some((_, '=')) = self.iter.peek() {
                        self.iter.next();
                        return Some(Ok(Token::new(
                            TokenType::LessEqual,
                            "<=".to_string(),
                            self.line,
                        )));
                    } else {
                        return Some(Ok(Token::new(TokenType::Less, "<".to_string(), self.line)));
                    }
                }
                '>' => {
                    if let Some((_, '=')) = self.iter.peek() {
                        self.iter.next();
                        return Some(Ok(Token::new(
                            TokenType::GreaterEqual,
                            ">=".to_string(),
                            self.line,
                        )));
                    } else {
                        return Some(Ok(Token::new(
                            TokenType::Greater,
                            ">".to_string(),
                            self.line,
                        )));
                    }
                }
                '/' => {
                    if let Some((_, '/')) = self.iter.peek() {
                        while let Some((_, c)) = self.iter.next() {
                            if c == '\n' {
                                self.line += 1;
                                break;
                            }
                        }
                        continue;
                    } else {
                        return Some(Ok(Token::new(TokenType::Slash, "/".to_string(), self.line)));
                    }
                }
                ' ' | '\t' | '\r' => {
                    continue;
                }
                '\n' => {
                    self.line += 1;
                    continue;
                }
                '"' => {
                    let mut s = String::new();
                    let line = self.line;
                    while let Some((_, c)) = self.iter.next() {
                        match c {
                            '"' => {
                                return Some(Ok(Token::new(TokenType::String, s, line)));
                            }
                            '\n' => {
                                self.line += 1;
                                s.push(c);
                            }
                            _ => {
                                s.push(c);
                            }
                        }
                    }
                    return Some(Err(UnterminatedString {
                        input: self.input.to_string(),
                        err_span: (idx, s.len() + 1).into(),
                    }
                    .into()));
                }
                '0'..='9' => {
                    let mut number = String::new();
                    number.push(c);
                    while let Some((_, c)) = self.iter.peek() {
                        match c {
                            '0'..='9' => {
                                let (_, c) = self.iter.next().unwrap();
                                number.push(c);
                            }
                            '.' if !number.contains('.') => {
                                let (_, c) = self.iter.next().unwrap();
                                number.push(c);
                            }
                            '.' => {
                                let (idx, c) = self.iter.next().unwrap();
                                while let Some((_, c)) = self.iter.peek() {
                                    if c.is_whitespace() {
                                        break;
                                    }
                                    self.iter.next().unwrap();
                                }
                                return Some(Err(UnexpectedCharacter {
                                    input: self.input.to_string(),
                                    token: c,
                                    err_span: (idx, 1).into(),
                                }
                                .into()));
                            }
                            _ => break,
                        }
                    }
                    return Some(Ok(Token::new(TokenType::Number, number.clone(), self.line)
                        .with_literal(number.parse().unwrap())));
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    let mut s = String::new();
                    s.push(c);
                    while let Some((_, c)) = self.iter.peek() {
                        if c.is_alphanumeric() || *c == '_' {
                            let (_, c) = self.iter.next().unwrap();
                            s.push(c);
                        } else {
                            break;
                        }
                    }
                    if KEYWORDS.contains_key(&s) {
                        return Some(Ok(Token::new(
                            KEYWORDS.get(&s).cloned().unwrap(),
                            s,
                            self.line,
                        )));
                    } else {
                        return Some(Ok(Token::new(TokenType::Identifier, s, self.line)));
                    }
                }
                _ => {
                    return Some(Err(UnexpectedCharacter {
                        input: self.input.to_string(),
                        token: c,
                        err_span: (idx, 1).into(),
                    }
                    .into()));
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scanner_single_char_token() {
        let input = "*";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Star);
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_one_or_two_char_token() {
        let input = "!";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Bang);
        assert!(scanner.next().is_none());

        let input = "!=";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::BangEqual);
        assert!(scanner.next().is_none());

        let input = "=";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Equal);
        assert!(scanner.next().is_none());

        let input = "==";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::EqualEqual);
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_div_or_comment_token() {
        let input = "/ ";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Slash);
        assert!(scanner.next().is_none());

        let input = "// comment \n";
        let mut scanner = Lexer::new(input);
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_operator_tokens() {
        let input = "(( )){}";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::LeftParen);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::LeftParen);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::RightParen);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::RightParen);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::LeftBrace);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::RightBrace);
        assert!(scanner.next().is_none());

        let input = "!*+-/=<> <= ==";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Bang);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Star);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Plus);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Minus);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Slash);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Equal);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Less);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Greater);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::LessEqual);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::EqualEqual);
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_simple_string() {
        let input = "\"hello\"";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().lexeme, "hello".to_string());
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_two_strings() {
        let input = "\"hello\" \"world\"";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().lexeme, "hello".to_string());
        assert_eq!(scanner.next().unwrap().unwrap().lexeme, "world".to_string());
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_two_strings_big_whitespace() {
        let input = "\"hello\"  \"world\"";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().lexeme, "hello".to_string());
        assert_eq!(scanner.next().unwrap().unwrap().lexeme, "world".to_string());
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_string_w_newline() {
        let input = "\"hello\nworld\"";
        let mut scanner = Lexer::new(input);
        assert_eq!(
            scanner.next().unwrap().unwrap().lexeme,
            "hello\nworld".to_string()
        );
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_malformed_string() {
        let input = "\"hello world";
        let mut scanner = Lexer::new(input);
        assert!(scanner.next().unwrap().is_err());
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_number() {
        let input = "1234";
        let mut scanner = Lexer::new(input);
        let token = scanner.next().unwrap().unwrap();
        assert_eq!(token.lexeme, "1234".to_string());
        assert_eq!(token.kind, TokenType::Number);
        assert_eq!(token.literal, Some(1234.0));
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_number_with_decimal() {
        let input = "1234.5678";
        let mut scanner = Lexer::new(input);
        assert_eq!(
            scanner.next().unwrap().unwrap().lexeme,
            "1234.5678".to_string()
        );
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_number_invalid_decimal() {
        let input = "1234.56.78";
        let mut scanner = Lexer::new(input);
        assert!(scanner.next().unwrap().is_err());
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_identifier() {
        let input = "my_var";
        let mut scanner = Lexer::new(input);
        assert_eq!(
            scanner.next().unwrap().unwrap().lexeme,
            "my_var".to_string()
        );
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_keyword() {
        let input = "fun";
        let mut scanner = Lexer::new(input);
        let token = scanner.next().unwrap().unwrap();
        assert_eq!(token.kind, TokenType::Fun);
        assert_eq!(token.lexeme, "fun".to_string());
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_bad_char() {
        let input = "@";
        let mut scanner = Lexer::new(input);
        assert!(scanner.next().unwrap().is_err());
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_bad_char_multiple() {
        let input = "@#%";
        let mut scanner = Lexer::new(input);
        assert!(scanner.next().unwrap().is_err());
        assert!(scanner.next().unwrap().is_err());
        assert!(scanner.next().unwrap().is_err());
        assert!(scanner.next().is_none());
    }
    #[test]
    fn test_scanner_number_grouped() {
        let input = "(-1234.56)";
        let mut scanner = Lexer::new(input);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::LeftParen);
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::Minus);
        assert_eq!(
            scanner.next().unwrap().unwrap().lexeme,
            "1234.56".to_string()
        );
        assert_eq!(scanner.next().unwrap().unwrap().kind, TokenType::RightParen);
        assert!(scanner.next().is_none());
    }
}
