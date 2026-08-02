use logos::Logos;

#[derive(Logos, Debug, PartialEq)]
#[logos(skip r"[ \t\n\f]+")]
enum Tokenizer {
    #[token("int")]
    IntType,
    #[token("str")]
    StrType,
    #[token("bool")]
    BooleanType,

    #[token(";")]
    Semicolon,
    #[token("=")]
    Equals,

    #[regex("[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),
    #[regex("[0-9]+", |lex| lex.slice().parse::<u64>().unwrap())]
    Integer(u64),
    #[token("true")]
    True,
    #[token("false")]
    False,
}

fn main() {
    let source_code = r#"
    int intname = 10;
    str strname = "kol";
    bool boolname = true;
        "#;

    let lexer = Tokenizer::lexer(source_code);
    for token_res in lexer {
        match token_res {
            Ok(token) => println!("{:?}", token),
            Err(_err) => println!("err"),
        }
    }
}
