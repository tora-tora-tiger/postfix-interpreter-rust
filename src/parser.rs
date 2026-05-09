use std::collections::VecDeque;
use crate::lexer::Token;
use crate::N;

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    N(N),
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
    ES(VecDeque<Command>),
    Exec,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Ast {
    pub argc: u32,
    pub commands: VecDeque<Command>,
}

fn parse_commands(tokens: &mut VecDeque<Token>) -> VecDeque<Command> {
    let mut commands = VecDeque::new();

    while let Some(token) = tokens.pop_front() {
        match token {
            Token::Number(n) => commands.push_back(Command::N(n)),
            Token::Add => commands.push_back(Command::Add),
            Token::Sub => commands.push_back(Command::Sub),
            Token::Mul => commands.push_back(Command::Mul),
            Token::Div => commands.push_back(Command::Div),
            Token::Rem => commands.push_back(Command::Rem),
            Token::Lt => commands.push_back(Command::Lt),
            Token::Gt => commands.push_back(Command::Gt),
            Token::Eq => commands.push_back(Command::Eq),
            Token::Pop => commands.push_back(Command::Pop),
            Token::Swap => commands.push_back(Command::Swap),
            Token::Sel => commands.push_back(Command::Sel),
            Token::Nget => commands.push_back(Command::Nget),
            Token::Exec => commands.push_back(Command::Exec),
            Token::LeftParen => {
                commands.push_back(Command::ES(parse_commands(tokens)));
            }
            Token::RightParen => {
                return commands;
            }
            Token::Postfix => {
                panic!("Syntax error: unexpected 'postfix', should only appear at the beginning");
            }
        }
    }

    panic!("Syntax error: expected ')' to close the command sequence");
}

pub fn parse(tokens: &mut VecDeque<Token>) -> Ast {
    if tokens.len() < 3 {
        panic!("Syntax error: not enough tokens");
    }

    let first = tokens.pop_front().unwrap();
    let second = tokens.pop_front().unwrap();
    let third = tokens.pop_front().unwrap();

    if first != Token::LeftParen {
        panic!("Syntax error: expected '(' at the beginning");
    }
    if second != Token::Postfix {
        panic!("Syntax error: expected 'postfix' after first '('");
    }
    let n = match third {
        Token::Number(n) => n,
        _ => panic!("Syntax error: expected number after 'postfix'"),
    };

    Ast {
        argc: n as u32,
        commands: parse_commands(tokens),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Token; 

    #[test]
    fn test_parse() {
        let mut tokens = VecDeque::from(vec![
            Token::LeftParen,
            Token::Postfix,
            Token::Number(1),
            Token::Number(2),
            Token::Add,
            Token::RightParen,
        ]);
        let ast = parse(&mut tokens);
        let expected_ast = Ast {
            argc: 1,
            commands: VecDeque::from(vec![
                Command::N(2),
                Command::Add,
            ]),
        };
        assert_eq!(ast, expected_ast);
    }

    #[test]
    fn test_parse_nested() {
        let mut tokens = VecDeque::from(vec![
            Token::LeftParen,
            Token::Postfix,
            Token::Number(2),
            Token::Number(3),
            Token::Mul,
            Token::LeftParen,
            Token::Add,
            Token::Exec,
            Token::RightParen,
            Token::RightParen,
        ]);
        let ast = parse(&mut tokens);
        let expected_ast = Ast {
            argc: 2,
            commands: VecDeque::from(vec![
                Command::N(3),
                Command::Mul,
                Command::ES(VecDeque::from(vec![
                    Command::Add,
                    Command::Exec,
                ])),
            ]),
        };
        assert_eq!(ast, expected_ast);
    }

    #[test]
    #[should_panic(expected = "Syntax error: not enough tokens")]
    fn test_parse_not_enough_tokens() {
        let mut tokens = VecDeque::from(vec![
            Token::Postfix,
        ]);
        parse(&mut tokens);
    }

    #[test]
    #[should_panic(expected = "Syntax error: expected '(' at the beginning")]
    fn test_parse_missing_left_paren() {
        let mut tokens = VecDeque::from(vec![
            Token::Postfix,
            Token::Number(1),
            Token::Add,
        ]);
        parse(&mut tokens);
    }

    #[test]
    #[should_panic(expected = "Syntax error: expected 'postfix' after first '('")]
    fn test_parse_missing_postfix() {
        let mut tokens = VecDeque::from(vec![
            Token::LeftParen,
            Token::Number(1),
            Token::Add,
        ]);
        parse(&mut tokens);
    }

    #[test]
    #[should_panic(expected = "Syntax error: expected number after 'postfix'")]
    fn test_parse_missing_number() {
        let mut tokens = VecDeque::from(vec![
            Token::LeftParen,
            Token::Postfix,
            Token::RightParen,
        ]);
        parse(&mut tokens);
    }

    #[test]
    #[should_panic(expected = "Syntax error: expected ')' to close the command sequence")]
    fn test_parse_missing_right_paren() {
        let mut tokens = VecDeque::from(vec![
            Token::LeftParen,
            Token::Postfix,
            Token::Number(1),
            Token::Add,
        ]);
        parse(&mut tokens);
    }
}