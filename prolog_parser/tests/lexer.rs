extern crate prolog_parser as prolog;

use std::iter;

use prolog::{Atom, Int, Lexer, Stream, Token, Var};

#[test]
fn lexer() {
    let input = [
        // "a",
        // "A",
        // "_",
        // "2",
        // "0.1",
        // "\"hello\"",
        // "\"\"",
        " (", "(", ")", "[", "]", "{", "}", "|",
    ];
    for s0 in input.iter() {
        let s: String = s0.chars().chain(iter::once('.')).collect();
        let mut stream0 = Stream::options().read(true).open_with_bytes(s);
        let token0 = Lexer::new(&mut stream0).token().unwrap();
        for s1 in input.iter() {
            if s1 == s0 {
                continue;
            }
            let s: String = s1.chars().chain(iter::once('.')).collect();
            let mut stream1 = Stream::options().read(true).open_with_bytes(s);
            let token1 = Lexer::new(&mut stream1).token().unwrap();
            let s: String =
                s0.chars().chain(s1.chars().chain(iter::once('.'))).collect();
            let mut stream = Stream::options().read(true).open_with_bytes(s);
            let tokens: Vec<_> = iter::repeat(())
                .scan(Lexer::new(&mut stream), |lexer, _| lexer.token().ok())
                .collect();
            // eprintln!("{:?} {:?} {:?}", tokens, token0, token1);
            assert_eq!(tokens, [token0.clone(), token1, Token::End]);
        }
    }
}

#[test]
fn atom() {
    let input = ["a", "'A'", "'_A'", "== ", "'a\\\nb'"];
    let output = ["a", "A", "_A", "==", "ab"];
    assert!(input.len() == output.len());
    for (s, out) in input.iter().zip(output.iter()) {
        let s: String = s.chars().chain(iter::once('.')).collect();
        let mut stream = Stream::options().read(true).open_with_bytes(s);
        let token = Lexer::new(&mut stream).token().unwrap();
        assert_eq!(token, Token::Atom(Atom::from(*out)));
    }
}

#[test]
fn integer() {
    let input =
        ["0", "0'a", "0'''", "0'\\\\", "0'\\n", "0x16", "0b0101", "0o777"];
    let output = [
        Int::from(0),
        Int::from(b'a'),
        Int::from(b'\''),
        Int::from(b'\\'),
        Int::from(b'\n'),
        Int::from(0x16),
        Int::from(0b0101),
        Int::from(0o777),
    ];
    assert!(input.len() == output.len());
    for (s, out) in input.iter().zip(output.iter()) {
        let s: String = s.chars().chain(iter::once('.')).collect();
        let mut stream = Stream::options().read(true).open_with_bytes(s);
        let token = Lexer::new(&mut stream).token().unwrap();
        assert_eq!(token, Token::Integer(Int::from(out.clone())));
    }
}

#[test]
fn double_quoted_list() {
    let input = ["\"hello\"", "\"a\\\nb\""];
    let output = ["hello", "ab"];
    assert!(input.len() == output.len());
    for (s, &out) in input.iter().zip(output.iter()) {
        let s: String = s.chars().chain(iter::once('.')).collect();
        let mut stream = Stream::options().read(true).open_with_bytes(s);
        let token = Lexer::new(&mut stream).token().unwrap();
        assert_eq!(token, Token::DoubleQuotedList(out.to_owned()));
    }
}
