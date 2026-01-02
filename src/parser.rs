use crate::{
    function::{Function, UserFunction},
    interpreter::{Expr, Literal, Stmt},
    lexer::{Token, TokenType},
};
use std::iter::Peekable;

pub struct Parser {}

impl Parser {
    pub fn parse(tokens: Vec<Token>) -> Result<Vec<Stmt>, String> {
        let mut stmt: Vec<Stmt> = Vec::new();
        let mut tokens = tokens.clone().into_iter().peekable();

        while let Some(_) = tokens.peek() {
            match Parser::parse_declaration(&mut tokens) {
                Ok(e) => stmt.push(e),
                Err(e) => return Err(e),
            }
        }

        Ok(stmt)
    }

    fn consume_token(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
        expected: TokenType,
    ) -> Result<Token, String> {
        match tokens.next() {
            Some(token) if token.kind == expected => Ok(token),
            Some(token) => Err(format!(
                "Expected {}, found {} ({})",
                expected, token.kind, token.lexeme
            )),
            None => Err("Unexpected end of input".to_string()),
        }
    }

    fn parse_declaration(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        match tokens.peek() {
            Some(token) => match token.kind {
                TokenType::Var => Parser::parse_var_declaration(tokens),
                TokenType::Fun => {
                    Parser::consume_token(tokens, TokenType::Fun)?;
                    Parser::parse_function_declaration(tokens)
                }
                TokenType::Class => Parser::parse_class_declaration(tokens),
                _ => Parser::parse_statement(tokens),
            },
            None => Err("Unexpected end of input".to_string()),
        }
    }

    fn parse_semicolumn(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Token, String> {
        Parser::consume_token(tokens, TokenType::Semicolon)
    }

    fn parse_class_declaration(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        Parser::consume_token(tokens, TokenType::Class)?;

        let identifier = Parser::consume_token(tokens, TokenType::Identifier)?;

        let mut superclass = None;
        if let Some(Token {
            kind: TokenType::Less,
            ..
        }) = tokens.peek()
        {
            Parser::consume_token(tokens, TokenType::Less)?;
            match Parser::parse_primary(tokens)? {
                v @ Expr::Var(_) => superclass = Some(Box::new(v)),
                _ => return Err("Superclass must be an identifier".to_string()),
            }
        }

        Parser::consume_token(tokens, TokenType::LeftBrace)?;
        let mut methods = Vec::new();
        while let Some(token) = tokens.peek() {
            if token.kind == TokenType::RightBrace {
                Parser::consume_token(tokens, TokenType::RightBrace)?;
                break;
            }
            let method = Parser::parse_function_declaration(tokens)?;
            methods.push(method);
        }

        Ok(Stmt::Class(identifier, superclass, methods))
    }

    fn parse_function_declaration(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        let identifier = Parser::consume_token(tokens, TokenType::Identifier)?;

        Parser::consume_token(tokens, TokenType::LeftParen)?;
        let mut parameters = Vec::new();
        while let Some(token) = tokens.peek() {
            if token.kind == TokenType::RightParen {
                Parser::consume_token(tokens, TokenType::RightParen)?;
                break;
            }
            let param = Parser::consume_token(tokens, TokenType::Identifier)?;
            parameters.push(param);
            if let Some(Token {
                kind: TokenType::Comma,
                ..
            }) = tokens.peek()
            {
                Parser::consume_token(tokens, TokenType::Comma)?;
            }
        }

        let body = Parser::parse_block_statement(tokens)?;
        let func = match identifier.lexeme.as_str() {
            "init" => UserFunction::new_init(identifier, parameters, body),
            _ => UserFunction::new(identifier, parameters, body),
        };
        Ok(Stmt::Function(Function::UserDefined(func)))
    }

    fn parse_var_declaration(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        // we discard the var token
        tokens.next().unwrap();

        match tokens.peek() {
            Some(Token {
                kind: TokenType::Identifier,
                ..
            }) => {
                let ident = tokens.next().unwrap();
                if let Some(Token {
                    kind: TokenType::Equal,
                    ..
                }) = tokens.peek()
                {
                    tokens.next().unwrap();
                    let expr = Parser::parse_expression(tokens)?;
                    Parser::parse_semicolumn(tokens)?;
                    Ok(Stmt::Var(ident, Some(Box::new(expr))))
                } else {
                    Parser::parse_semicolumn(tokens)?;
                    Ok(Stmt::Var(ident, None))
                }
            }
            Some(token) => Err(format!("Expected identifier, found {}", token.kind)),
            None => Err("Unexpected end of input".to_string()),
        }
    }

    fn parse_statement(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Stmt, String> {
        match tokens.peek() {
            Some(token) => match token.kind {
                TokenType::Print => Parser::parse_print_statement(tokens),
                TokenType::Return => Parser::parse_return_statement(tokens),
                TokenType::While => Parser::parse_while_statement(tokens),
                TokenType::For => Parser::parse_for_statement(tokens),
                TokenType::If => Parser::parse_if_statement(tokens),
                TokenType::LeftBrace => Parser::parse_block_statement(tokens),
                _ => Parser::parse_expression_statement(tokens),
            },
            None => Err("Unexpected end of input".to_string()),
        }
    }

    fn parse_while_statement(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        Parser::consume_token(tokens, TokenType::While)?;

        Parser::consume_token(tokens, TokenType::LeftParen)?;
        let condition = Parser::parse_expression(tokens)?;
        Parser::consume_token(tokens, TokenType::RightParen)?;

        let body = Parser::parse_statement(tokens)?;

        Ok(Stmt::While(Box::new(condition), Box::new(body)))
    }

    fn parse_for_statement(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        Parser::consume_token(tokens, TokenType::For)?;

        Parser::consume_token(tokens, TokenType::LeftParen)?;

        let initializer = match tokens.peek() {
            Some(Token {
                kind: TokenType::Semicolon,
                ..
            }) => {
                Parser::consume_token(tokens, TokenType::Semicolon)?;
                None
            }
            Some(Token {
                kind: TokenType::Var,
                ..
            }) => Some(Parser::parse_var_declaration(tokens)?),
            _ => Some(Parser::parse_expression_statement(tokens)?),
        };

        let condition = match tokens.peek() {
            Some(Token {
                kind: TokenType::Semicolon,
                ..
            }) => None,
            _ => Some(Parser::parse_expression(tokens)?),
        };
        Parser::consume_token(tokens, TokenType::Semicolon)?;

        let increment = match tokens.peek() {
            Some(Token {
                kind: TokenType::RightParen,
                ..
            }) => None,
            _ => Some(Parser::parse_expression(tokens)?),
        };

        Parser::consume_token(tokens, TokenType::RightParen)?;

        let body = Parser::parse_statement(tokens)?;

        let while_body = match increment {
            Some(expr) => Stmt::Block(vec![body, Stmt::Expression(Box::new(expr))]),
            None => Stmt::Block(vec![body]),
        };
        let while_stmt = Stmt::While(
            Box::new(condition.unwrap_or(Expr::Literal(Literal::Boolean(true)))),
            Box::new(while_body),
        );

        match initializer {
            None => Ok(while_stmt),
            Some(init) => Ok(Stmt::Block(vec![init, while_stmt])),
        }
    }

    fn parse_if_statement(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        Parser::consume_token(tokens, TokenType::If)?;

        Parser::consume_token(tokens, TokenType::LeftParen)?;
        let condition = Parser::parse_expression(tokens)?;
        Parser::consume_token(tokens, TokenType::RightParen)?;

        let then_branch = Parser::parse_statement(tokens)?;

        let else_branch = if tokens.peek().map(|t| t.kind) == Some(TokenType::Else) {
            Parser::consume_token(tokens, TokenType::Else)?;
            Some(Box::new(Parser::parse_statement(tokens)?))
        } else {
            None
        };
        Ok(Stmt::If(
            Box::new(condition),
            Box::new(then_branch),
            else_branch,
        ))
    }

    fn parse_block_statement(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        // we discard the left brace token
        tokens.next().unwrap();
        let mut statements = Vec::new();
        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::RightBrace => {
                    tokens.next().unwrap();
                    return Ok(Stmt::Block(statements));
                }
                _ => match Parser::parse_declaration(tokens) {
                    Ok(stmt) => statements.push(stmt),
                    Err(e) => return Err(e),
                },
            }
        }
        Err("Unexpected end of input".to_string())
    }

    fn parse_return_statement(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        Parser::consume_token(tokens, TokenType::Return)?;

        if let Some(Token {
            kind: TokenType::Semicolon,
            ..
        }) = tokens.peek()
        {
            Parser::consume_token(tokens, TokenType::Semicolon)?;
            return Ok(Stmt::Return(None));
        }

        match Parser::parse_expression(tokens) {
            Ok(expr) => {
                Parser::consume_token(tokens, TokenType::Semicolon)?;
                return Ok(Stmt::Return(Some(Box::new(expr))));
            }
            Err(e) => Err(e),
        }
    }

    fn parse_print_statement(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        // we discard the print token
        tokens.next().unwrap();
        match Parser::parse_expression(tokens) {
            Ok(expr) => {
                Parser::parse_semicolumn(tokens)?;
                return Ok(Stmt::Print(Box::new(expr)));
            }
            Err(e) => Err(e),
        }
    }

    fn parse_expression_statement(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Stmt, String> {
        match Parser::parse_expression(tokens) {
            Ok(expr) => {
                Parser::parse_semicolumn(tokens)?;
                return Ok(Stmt::Expression(Box::new(expr)));
            }
            Err(e) => Err(e),
        }
    }

    fn parse_expression(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Expr, String> {
        Parser::parse_assignment(tokens)
    }

    fn parse_assignment(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Expr, String> {
        let mut expr = Parser::parse_or(tokens)?;

        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::Equal => {
                    Parser::consume_token(tokens, TokenType::Equal)?;
                    let value = Parser::parse_assignment(tokens)?;
                    match expr {
                        Expr::Var(t) => {
                            expr = Expr::Assign(t, Box::new(value));
                        }
                        Expr::Get(object, name) => {
                            expr = Expr::Set(object, name, Box::new(value));
                        }

                        _ => return Err(format!("Invalid assignment target: {}", expr)),
                    }
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_or(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Expr, String> {
        let mut expr = Parser::parse_and(tokens)?;

        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::Or => {
                    let operator = Parser::consume_token(tokens, TokenType::Or)?;
                    let right = Parser::parse_and(tokens)?;
                    expr = Expr::Logical(Box::new(expr), operator, Box::new(right));
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_and(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Expr, String> {
        let mut expr = Parser::parse_equality(tokens)?;

        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::And => {
                    let operator = Parser::consume_token(tokens, TokenType::And)?;
                    let right = Parser::parse_equality(tokens)?;
                    expr = Expr::Logical(Box::new(expr), operator, Box::new(right));
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_equality(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Expr, String> {
        let mut expr = Parser::parse_comparison(tokens)?;

        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::BangEqual | TokenType::EqualEqual => {
                    let operator = tokens.next().unwrap();
                    let right = Parser::parse_comparison(tokens)?;
                    expr = Expr::Binary(Box::new(expr), operator, Box::new(right));
                }
                _ => break,
            }
        }
        Ok(expr)
    }
    fn parse_comparison(
        tokens: &mut Peekable<impl Iterator<Item = Token>>,
    ) -> Result<Expr, String> {
        let mut expr = Parser::parse_term(tokens)?;

        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::Greater
                | TokenType::GreaterEqual
                | TokenType::Less
                | TokenType::LessEqual => {
                    let operator = tokens.next().unwrap();
                    let right = Parser::parse_term(tokens)?;
                    expr = Expr::Binary(Box::new(expr), operator, Box::new(right));
                }
                _ => break,
            }
        }
        Ok(expr)
    }
    fn parse_term(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Expr, String> {
        let mut expr = Parser::parse_factor(tokens)?;

        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::Plus | TokenType::Minus => {
                    let operator = tokens.next().unwrap();
                    let right = Parser::parse_factor(tokens)?;
                    expr = Expr::Binary(Box::new(expr), operator, Box::new(right));
                }
                _ => break,
            }
        }
        Ok(expr)
    }
    fn parse_factor(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Expr, String> {
        let mut expr = Parser::parse_unary(tokens)?;

        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::Slash | TokenType::Star => {
                    let operator = tokens.next().unwrap();
                    let right = Parser::parse_unary(tokens)?;
                    expr = Expr::Binary(Box::new(expr), operator, Box::new(right));
                }
                _ => break,
            }
        }
        Ok(expr)
    }
    fn parse_unary(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Expr, String> {
        match tokens.peek() {
            Some(token) => match token.kind {
                TokenType::Bang | TokenType::Minus => {
                    let operator = tokens.next().unwrap();
                    let right = Parser::parse_unary(tokens)?;
                    Ok(Expr::Unary(operator, Box::new(right)))
                }
                _ => Parser::parse_call(tokens),
            },
            None => Err("Unexpected end of input".to_string()),
        }
    }

    fn parse_call(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Expr, String> {
        let mut expr = Parser::parse_primary(tokens)?;

        while let Some(token) = tokens.peek() {
            match token.kind {
                TokenType::LeftParen => {
                    Parser::consume_token(tokens, TokenType::LeftParen)?;

                    let mut args = Vec::new();
                    while let Some(token) = tokens.peek() {
                        match token.kind {
                            TokenType::RightParen => {
                                Parser::consume_token(tokens, TokenType::RightParen)?;
                                break;
                            }
                            _ => {
                                if args.len() >= 255 {
                                    return Err("Too many arguments".to_string());
                                }
                                args.push(Box::new(Parser::parse_expression(tokens)?));
                                if let Some(Token {
                                    kind: TokenType::Comma,
                                    ..
                                }) = tokens.peek()
                                {
                                    Parser::consume_token(tokens, TokenType::Comma)?;
                                }
                            }
                        }
                    }
                    expr = Expr::Call(Box::new(expr), args);
                }
                TokenType::Dot => {
                    Parser::consume_token(tokens, TokenType::Dot)?;
                    let name = Parser::consume_token(tokens, TokenType::Identifier)?;
                    expr = Expr::Get(Box::new(expr), name);
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn parse_primary(tokens: &mut Peekable<impl Iterator<Item = Token>>) -> Result<Expr, String> {
        match tokens.next() {
            Some(token) => match token.kind {
                TokenType::Number => Ok(Expr::Literal(Literal::Number(token.literal.unwrap()))),
                TokenType::String => Ok(Expr::Literal(Literal::String(token.lexeme))),
                TokenType::True => Ok(Expr::Literal(Literal::Boolean(true))),
                TokenType::False => Ok(Expr::Literal(Literal::Boolean(false))),
                TokenType::Nil => Ok(Expr::Literal(Literal::Nil)),
                TokenType::This => Ok(Expr::This(token)),
                TokenType::Identifier => Ok(Expr::Var(token)),
                TokenType::Super => {
                    Parser::consume_token(tokens, TokenType::Dot)?;
                    let method = Parser::consume_token(tokens, TokenType::Identifier)?;
                    Ok(Expr::Super(token, method))
                }
                TokenType::LeftParen => match Parser::parse_expression(tokens) {
                    Ok(expr) => match tokens.next() {
                        Some(Token {
                            kind: TokenType::RightParen,
                            ..
                        }) => Ok(Expr::Grouping(Box::new(expr))),
                        Some(token) => {
                            Err(format!("Unexpected token: {} {}", token.kind, token.lexeme))
                        }
                        None => Err("Unexpected end of input".to_string()),
                    },
                    Err(err) => Err(err),
                },
                _ => Err(format!("Unexpected token: {} {}", token.kind, token.lexeme)),
            },
            None => Err("Unexpected end of input".to_string()),
        }
    }
}

mod tests {
    use super::*;

    #[test]
    fn test_parser_simple() {
        let res = Parser::parse(vec![
            Token::new(TokenType::Number, "123".to_string(), 1).with_literal(123.0),
            Token::new(TokenType::Semicolon, ";".to_string(), 1),
        ]);
        assert_eq!(
            res.unwrap(),
            vec![Stmt::Expression(Box::new(Expr::Literal(Literal::Number(
                123.0
            ))))]
        );
    }
}
