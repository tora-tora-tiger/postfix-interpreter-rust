mod lexer;
mod parser;
mod evaluate;

type N = i32;

fn main() {
    let stdin = std::io::read_to_string(std::io::stdin()).unwrap();

    let mut tokens = lexer::lex(&stdin);

    println!("Tokens:");
    println!("{:?}", &tokens);

    let ast = parser::parse(&mut tokens);

    println!("AST:");
    println!("{:#?}", ast);

    let result = evaluate::evaluate(ast, std::iter::empty());
    println!("Result:");
    println!("{:?}", result.unwrap());
}
