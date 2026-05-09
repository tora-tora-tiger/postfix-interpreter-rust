use std::collections::VecDeque;
use crate::N;

#[derive(Debug, PartialEq, Eq)]
pub enum Token {
    LeftParen,
    RightParen,
    Postfix,
    Number(N),
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Lt,
    Gt,
    Eq,
    Pop,
    Swap,
    Sel,
    Nget,
    Exec,
}

pub fn lex(input: &str) -> VecDeque<Token> {
    input
        .replace("(", " ( ")
        .replace(")", " ) ")
        .split_whitespace()
        .map(|s| match s {
            "(" => Token::LeftParen,
            ")" => Token::RightParen,
            "postfix" => Token::Postfix,
            "add" => Token::Add,
            "sub" => Token::Sub,
            "mul" => Token::Mul,
            "div" => Token::Div,
            "rem" => Token::Rem,
            "lt" => Token::Lt,
            "gt" => Token::Gt,
            "eq" => Token::Eq,
            "pop" => Token::Pop,
            "swap" => Token::Swap,
            "sel" => Token::Sel,
            "nget" => Token::Nget,
            "exec" => Token::Exec,
            _ if s.parse::<N>().is_ok() => {
                let num = s.parse::<N>().unwrap();
                Token::Number(num)
            }
            _ => panic!("Unknown token: {}", s),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_lex() {
        let input = "(postfix 1 2 add)";
        let expected = vec![
            Token::LeftParen,
            Token::Postfix,
            Token::Number(1),
            Token::Number(2),
            Token::Add,
            Token::RightParen,
        ];
        let tokens = lex(input);
        assert_eq!(tokens.into_iter().collect::<Vec<_>>(), expected);
    }

    #[test]
    #[should_panic(expected = "Unknown token: unknown")]
    fn test_lex_with_unknown_token() {
        let input = "(postfix 1 2 add unknown)";
        lex(input);
    }

}