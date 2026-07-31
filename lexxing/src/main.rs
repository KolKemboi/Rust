use logos::Logos;
use std::env;
use std::fs;

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r"[ \t\n\f]+")] //skip whitspaces
enum Token {
    #[token("let")]
    Let,

    #[token("=")]
    Equals,

    #[token(";")]
    Semicolon,

    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    #[regex("[0-9]+", |lex| lex.slice().parse::<u64>().unwrap())]
    Integer(u64),
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("err");
        std::process::exit(1);
    }

    let source_code = fs::read_to_string(&args[1])?;
    let lexer = Token::lexer(&source_code);

    for token_result in lexer {
        match token_result {
            Ok(token) => println!("{:?}", token),
            Err(_err) => eprintln!("Error"),
        }
    }

    Ok(())
}
