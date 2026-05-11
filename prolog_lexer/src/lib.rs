#![allow(clippy::nonminimal_bool)]
#![no_std]

extern crate alloc;
extern crate prolog_term as term;

use alloc::string::String;
use core::error;
use core::fmt::{self, Debug, Display};

use term::{Atom, Flt, Int, Var};

#[derive(Debug)]
pub enum Error {
    UnexpectedEof,

    BackQuotedString,
    // ExpectedSingleQuote,
    // Float(f64),
    InvalidFloat,
    InvalidCharacterCode,
    UnclosedComment,
    UnclosedBackQuote,
    UnclosedDoubleQuote,
    UnclosedSingleQuote,
    UnexpectedChar(char),
    UnknownEscapeSequence,
}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnexpectedEof => f.debug_tuple("unexpected_eof").finish(),
            Error::BackQuotedString => {
                f.debug_tuple("back_quoted_string").finish()
            }
            // Error::ExpectedSingleQuote => {
            //     f.debug_tuple("expected_single_quote").finish()
            // }
            // Error::Float(_) => f.debug_tuple("float").finish(),
            Error::InvalidFloat => f.debug_tuple("invalid_float").finish(),
            Error::InvalidCharacterCode => {
                f.debug_tuple("invalid_character_code").finish()
            }
            Error::UnclosedComment => {
                f.debug_tuple("unclosed_comment").finish()
            }
            Error::UnclosedBackQuote => {
                f.debug_tuple("unclosed_back_quote").finish()
            }
            Error::UnclosedDoubleQuote => {
                f.debug_tuple("unclosed_double_quote").finish()
            }
            Error::UnclosedSingleQuote => {
                f.debug_tuple("unclosed_single_quote").finish()
            }
            Error::UnexpectedChar(_) => {
                f.debug_tuple("unexpected_char").finish()
            }
            Error::UnknownEscapeSequence => {
                f.debug_tuple("unknown_escape_sequence").finish()
            }
        }
    }
}

impl error::Error for Error {}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Token {
    Variable(Var),
    Float(Flt),
    Integer(Int),
    Atom(Atom),
    DoubleQuotedList(String),
    // BackQuotedString(String),
    Open,
    OpenCt,
    Close,
    OpenList,
    CloseList,
    OpenCurly,
    CloseCurly,
    HtSep,
    Comma,
    End,
}

pub fn read_token<'a>(s: &'a str) -> Result<(Token, &'a str), Error> {
    let (layout, mut s) = layout_text(s)?;
    let mut chars = s.chars();
    let mut d = chars.next();
    let Some(c) = d else { return Err(Error::UnexpectedEof) };
    d = chars.next();
    let tuple = match (c, d) {
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Other tokens.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        (c0, Some(c))
            if end_char(c0) && (layout_char(c) || end_line_comment_char(c)) =>
        {
            s = &s[c0.len_utf8()..];
            (Token::End, s)
        }
        (c0, None) if end_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::End, s)
        }
        (c0, _) if open_char(c0) => {
            s = &s[c0.len_utf8()..];
            if layout { (Token::Open, s) } else { (Token::OpenCt, s) }
        }
        (c0, _) if close_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::Close, s)
        }
        (c0, _) if open_list_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::OpenList, s)
        }
        (c0, _) if close_list_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::CloseList, s)
        }
        (c0, _) if open_curly_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::OpenCurly, s)
        }
        (c0, _) if close_curly_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::CloseCurly, s)
        }
        (c0, _) if head_tail_separator_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::HtSep, s)
        }
        (c0, _) if comma_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::Comma, s)
        }
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Variables.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        (c0, _) if capital_letter_char(c0) || variable_indicator_char(c0) => {
            variable_token(s)?
        }
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Names.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        (c0, _) if small_letter_char(c0) => letter_digit_token(s)?,
        (c0, _) if graphic_token_char(c0) => graphic_token(s)?,
        (c0, _) if single_quote_char(c0) => quoted_token(s)?,
        (c0, _) if semicolon_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::Atom(Atom::from(";")), s)
        }
        (c0, _) if cut_char(c0) => {
            s = &s[c0.len_utf8()..];
            (Token::Atom(Atom::from("!")), s)
        }
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Numbers.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        (c0, Some(c)) if c0 == '0' && single_quote_char(c) => {
            let s0 = &s[c0.len_utf8()..];
            let c;
            (c, s) = 'cc: {
                s = chars.as_str();
                let c = match chars.next() {
                    Some(c) => c,
                    None => break 'cc (0 as char, s0),
                };
                if let Some((c, s)) = non_quote_char(s)? {
                    // chars = s.chars();
                    break 'cc (c, s);
                }
                match c {
                    // c if let Some((d, s)) = non_quote_char(s)? => Ok(c),
                    c if single_quote_char(c) => {
                        // s = chars.as_str();
                        match chars.next() {
                            Some(c) if single_quote_char(c) => {
                                (c, chars.as_str())
                            }
                            _ => (0 as char, s0),
                        }
                    }
                    c if double_quote_char(c) => (c, chars.as_str()),
                    c if back_quote_char(c) => (c, chars.as_str()),
                    _ => (0 as char, s0),
                }
            };
            (Token::Integer(Int::from(c as u32)), s)
        }
        (c0, Some(c)) if binary_constant_indicator(c0, c) => {
            match integer_token(chars.as_str(), 2, binary_digit_char) {
                Ok((token, s)) => (token, s),
                Err(_) => {
                    s = &s[c0.len_utf8()..];
                    (Token::Integer(Int::from(0)), s)
                }
            }
        }
        (c0, Some(c)) if octal_constant_indicator(c0, c) => {
            match integer_token(chars.as_str(), 8, octal_digit_char) {
                Ok((token, s)) => (token, s),
                Err(_) => {
                    s = &s[c0.len_utf8()..];
                    (Token::Integer(Int::from(0)), s)
                }
            }
        }
        (c0, Some(c)) if hexadecimal_constant_indicator(c0, c) => {
            match integer_token(chars.as_str(), 16, hexadecimal_digit_char) {
                Ok((token, s)) => (token, s),
                Err(_) => {
                    s = &s[c0.len_utf8()..];
                    (Token::Integer(Int::from(0)), s)
                }
            }
        }
        (c0, _) if decimal_digit_char(c0) => number_token(s)?,
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Quoted characters.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        (c0, _) if double_quote_char(c0) => double_quoted_list_token(s)?,
        (c0, _) if back_quote_char(c0) => back_quoted_string(s)?,
        // Unexpected Character.
        (c0, _) => return Err(Error::UnexpectedChar(c0)),
    };
    Ok(tuple)
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Layout text.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fn layout_text<'a>(mut s: &'a str) -> Result<(bool, &'a str), Error> {
    let mut layout = false;
    let mut chars = s.chars();
    let mut d = chars.next();
    // let Some(mut c) = d else { return Err(Error::UnexpectedEof) };
    let Some(mut c) = d else { return Ok((layout, s)) };
    d = chars.next();
    loop {
        (c, d) = match (c, d) {
            (c0, Some(c)) if layout_char(c0) => {
                layout = true;
                s = &s[c0.len_utf8()..];
                (c, chars.next())
            }
            (c0, None) if layout_char(c0) => return Err(Error::UnexpectedEof),
            (c0, _) if end_line_comment_char(c0) => {
                layout = true;
                s = single_line_comment(&s[c0.len_utf8()..])?;
                chars = s.chars();
                d = chars.next();
                let Some(c) = d else { return Err(Error::UnexpectedEof) };
                (c, chars.next())
            }
            (c0, Some(c1)) if comment_open(c0, c1) => {
                layout = true;
                s = bracketed_comment(chars.as_str())?;
                chars = s.chars();
                d = chars.next();
                let Some(c) = d else { return Err(Error::UnexpectedEof) };
                (c, chars.next())
            }
            _ => break,
        }
    }
    Ok((layout, s))
}

fn single_line_comment<'a>(s: &'a str) -> Result<&'a str, Error> {
    let mut chars = s.chars();
    loop {
        match chars.next() {
            Some(c) => match c {
                c if new_line_char(c) => break,
                c if comment_text(c) => (),
                c => return Err(Error::UnexpectedChar(c)),
            },
            None => return Err(Error::UnexpectedEof),
        }
    }
    Ok(chars.as_str())
}

fn bracketed_comment<'a>(s: &'a str) -> Result<&'a str, Error> {
    let mut chars = s.chars();
    let mut d = chars.next();
    let Some(mut c) = d else { return Err(Error::UnclosedComment) };
    d = chars.next();
    loop {
        (c, d) = match (c, d) {
            (c0, Some(c)) if comment_close(c0, c) => break,
            (c0, Some(c)) if comment_text(c0) => (c, chars.next()),
            (_, None) => return Err(Error::UnclosedComment),
            (c, _) => return Err(Error::UnexpectedChar(c)),
        }
    }
    Ok(chars.as_str())
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Names.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fn letter_digit_token<'a>(mut s: &'a str) -> Result<(Token, &'a str), Error> {
    let mut chars = s.chars();
    let mut name = String::with_capacity(16);
    debug_assert!(small_letter_char(chars.clone().next().unwrap()));
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if alphanumeric_char(c) => name.push(c),
            _ => break,
        }
    }
    debug_assert!(!name.is_empty());
    Ok((Token::Atom(Atom::from(name)), s))
}

fn graphic_token<'a>(mut s: &'a str) -> Result<(Token, &'a str), Error> {
    let mut chars = s.chars();
    debug_assert!(graphic_token_char(chars.clone().next().unwrap()));
    let mut name = String::with_capacity(16);
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if graphic_token_char(c) => name.push(c),
            _ => break,
        }
    }
    debug_assert!(!name.is_empty());
    Ok((Token::Atom(Atom::from(name)), s))
}

fn quoted_token<'a>(mut s: &'a str) -> Result<(Token, &'a str), Error> {
    let mut chars = s.chars();
    let _test = single_quote_char(chars.next().unwrap());
    debug_assert!(_test);
    let mut name = String::with_capacity(16);
    loop {
        s = chars.as_str();
        let Some(c) = chars.next() else {
            return Err(Error::UnclosedSingleQuote);
        };
        if let Some((c, s)) = non_quote_char(s)? {
            name.push(c);
            chars = s.chars();
            continue;
        }
        match c {
            // c if let Some((c, s)) = non_quote_char(s)? => { name.push(c); chars = s.chars() }
            c if single_quote_char(c) => {
                s = chars.as_str();
                match chars.next() {
                    Some(c) if single_quote_char(c) => name.push(c),
                    _ => break,
                }
            }
            c if double_quote_char(c) => name.push(c),
            c if back_quote_char(c) => name.push(c),
            c if backslash_char(c) => match chars.next() {
                Some(c) if new_line_char(c) => (),
                Some(c) => return Err(Error::UnexpectedChar(c)),
                None => return Err(Error::UnclosedSingleQuote),
            },
            c => return Err(Error::UnexpectedChar(c)),
        }
    }
    Ok((Token::Atom(Atom::from(name)), s))
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Quoted characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fn double_quoted_list_token<'a>(
    mut s: &'a str,
) -> Result<(Token, &'a str), Error> {
    let mut chars = s.chars();
    let _test = double_quote_char(chars.next().unwrap());
    debug_assert!(_test);
    let mut list = String::new();
    loop {
        s = chars.as_str();
        let Some(c) = chars.next() else {
            return Err(Error::UnclosedDoubleQuote);
        };
        if let Some((c, s)) = non_quote_char(s)? {
            list.push(c);
            chars = s.chars();
            continue;
        }
        match c {
            // c if let Some(c) = self.non_quote_char(c)? => Ok(c),
            c if single_quote_char(c) => list.push(c),
            c if double_quote_char(c) => {
                s = chars.as_str();
                match chars.next() {
                    Some(c) if double_quote_char(c) => list.push(c),
                    _ => break,
                }
            }
            c if back_quote_char(c) => list.push(c),
            c if backslash_char(c) => match chars.next() {
                Some(c) if new_line_char(c) => (),
                Some(c) => return Err(Error::UnexpectedChar(c)),
                None => return Err(Error::UnclosedDoubleQuote),
            },
            c => return Err(Error::UnexpectedChar(c)),
        }
    }
    Ok((Token::DoubleQuotedList(list), s))
}

fn back_quoted_string<'a>(mut s: &'a str) -> Result<(Token, &'a str), Error> {
    let mut chars = s.chars();
    let _test = back_quote_char(chars.next().unwrap());
    debug_assert!(_test);
    let mut string = String::new();
    loop {
        s = chars.as_str();
        let Some(c) = chars.next() else {
            return Err(Error::UnclosedBackQuote);
        };
        if let Some((c, s)) = non_quote_char(s)? {
            string.push(c);
            chars = s.chars();
            continue;
        }
        match c {
            // c if let Some(c) = self.non_quote_char(c)? => Ok(c),
            c if single_quote_char(c) => string.push(c),
            c if double_quote_char(c) => string.push(c),
            c if back_quote_char(c) => {
                s = chars.as_str();
                match chars.next() {
                    Some(c) if back_quote_char(c) => string.push(c),
                    _ => break,
                }
            }
            c if backslash_char(c) => match chars.next() {
                Some(c) if new_line_char(c) => (),
                Some(c) => return Err(Error::UnexpectedChar(c)),
                None => return Err(Error::UnclosedBackQuote),
            },
            c => return Err(Error::UnexpectedChar(c)),
        }
    }
    _ = s;
    // Validated the string.
    Err(Error::BackQuotedString)
    // Ok(Token::BackQuotedString(s))
}

fn escape_char<'a, F>(
    s: &'a str,
    radix: u32,
    f: F,
) -> Result<(char, &'a str), Error>
where
    F: Fn(char) -> bool,
{
    let mut chars = s.chars();
    let mut buffer = String::with_capacity(16);
    // This loop could be finite.
    loop {
        match chars.next() {
            None => return Err(Error::UnexpectedEof),
            Some(c) if f(c) => buffer.push(c),
            Some(c) if backslash_char(c) => break,
            Some(_) => return Err(Error::InvalidCharacterCode),
        }
    }
    let Ok(n) = u32::from_str_radix(&buffer, radix) else {
        return Err(Error::InvalidCharacterCode);
    };
    match char::try_from(n) {
        // Ok(c) if _char(c) => Ok(c),
        Ok(c) => Ok((c, chars.as_str())),
        _ => Err(Error::InvalidCharacterCode),
    }
}

fn non_quote_char<'a>(
    mut s: &'a str,
) -> Result<Option<(char, &'a str)>, Error> {
    let mut chars = s.chars();
    match chars.next() {
        Some(c)
            if false
                || graphic_char(c)
                || alphanumeric_char(c)
                || solo_char(c)
                || space_char(c) =>
        {
            Ok(Some((c, chars.as_str())))
        }
        Some(c) if backslash_char(c) => {
            s = chars.as_str();
            match chars.next() {
                Some(c) if meta_char(c) => Ok(Some((c, chars.as_str()))),
                Some(c) if symbolic_control_char(c) => {
                    let c = match c {
                        'a' => '\x07',
                        'b' => '\x08',
                        'f' => '\x0c',
                        'r' => '\r',
                        't' => '\t',
                        'n' => '\n',
                        'v' => '\x0b',
                        _ => unreachable!(),
                    };
                    Ok(Some((c, chars.as_str())))
                }
                Some(c) if octal_digit_char(c) => {
                    Ok(Some(escape_char(s, 8, octal_digit_char)?))
                }
                Some(c) if symbolic_hexadecimal_char(c) => {
                    s = chars.as_str();
                    Ok(Some(escape_char(s, 16, hexadecimal_digit_char)?))
                }
                Some(c) if new_line_char(c) => Ok(None),
                _ => Err(Error::UnknownEscapeSequence),
            }
        }
        _ => Ok(None),
    }
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Variables.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fn variable_token<'a>(mut s: &'a str) -> Result<(Token, &'a str), Error> {
    let mut chars = s.chars();
    let mut name = String::with_capacity(16);
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if alphanumeric_char(c) => name.push(c),
            _ => break,
        }
    }
    Ok((Token::Variable(Var::from(name)), s))
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Number.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fn number_token<'a>(mut s: &'a str) -> Result<(Token, &'a str), Error> {
    let mut chars = s.chars();
    let mut num = String::with_capacity(16);
    debug_assert!(decimal_digit_char(chars.clone().next().unwrap()));
    fn decimal_digits<'a>(num: &mut String, mut s: &'a str) -> &'a str {
        let mut chars = s.chars();
        loop {
            s = chars.as_str();
            match chars.next() {
                Some(c) if decimal_digit_char(c) => num.push(c),
                Some(_) | None => break,
            }
        }
        s
    }
    let mut integer = true;
    'number: {
        let mut s0;
        s = decimal_digits(&mut num, s);
        s0 = s;
        chars = s.chars();
        match chars.next() {
            Some(c) if decimal_point_char(c) => num.push(c),
            Some(_) | None => break 'number,
        }
        s = decimal_digits(&mut num, chars.as_str());
        if !decimal_digit_char(num.chars().last().unwrap()) {
            num.pop();
            s = s0;
            break 'number;
        }
        s0 = s;
        chars = s.chars();
        integer = false;
        match chars.next() {
            Some(c) if exponent_char(c) => {
                num.push(c);
                s = chars.as_str();
                match chars.next() {
                    Some(c) if sign_char(c) => num.push(c),
                    Some(_) | None => chars = s.chars(),
                }
            }
            Some(_) | None => break 'number,
        }
        s = decimal_digits(&mut num, chars.as_str());
        if !decimal_digit_char(num.chars().last().unwrap()) {
            while !decimal_digit_char(num.chars().last().unwrap()) {
                num.pop();
            }
            s = s0;
        }
    }
    if integer {
        Ok((Token::Integer(num.parse().unwrap()), s))
    } else {
        match num.parse::<f64>() {
            Ok(f) => {
                let flt = Flt::try_from(f).unwrap();
                Ok((Token::Float(flt), s))
            }
            Err(_) => Err(Error::InvalidFloat),
        }
    }
}

fn integer_token<'a, F>(
    mut s: &'a str,
    radix: u32,
    digit_char: F,
) -> Result<(Token, &'a str), Error>
where
    F: Fn(char) -> bool,
{
    let mut chars = s.chars();
    let mut num = String::new();
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if digit_char(c) => num.push(c),
            _ => break,
        }
    }
    if !num.is_empty() {
        Ok((Token::Integer(Int::from_str_radix(&num, radix).unwrap()), s))
    } else {
        chars = s.chars();
        match chars.next() {
            Some(c) => Err(Error::UnexpectedChar(c)),
            None => Err(Error::UnexpectedEof),
        }
    }
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - **/

pub const fn prolog_char(c: char) -> bool {
    _char(c)
}

const fn comment_open(c0: char, c1: char) -> bool {
    comment_1_char(c0) && comment_2_char(c1)
}
const fn comment_close(c0: char, c1: char) -> bool {
    comment_2_char(c0) && comment_1_char(c1)
}
const fn comment_text(_: char) -> bool {
    // _char(c)
    true
}

pub const fn comment_1_char(c: char) -> bool {
    c == '/'
}
pub const fn comment_2_char(c: char) -> bool {
    c == '*'
}

pub const fn graphic_token_char(c: char) -> bool {
    graphic_char(c) || backslash_char(c)
}

pub const fn symbolic_control_char(c: char) -> bool {
    match c {
        'a' | 'b' | 'f' | 'r' | 't' | 'n' | 'v' => true,
        _ => false,
    }
}

pub const fn symbolic_hexadecimal_char(c: char) -> bool {
    c == 'x'
}

pub const fn variable_indicator_char(c: char) -> bool {
    underscore_char(c)
}

const fn binary_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'b'
}
const fn octal_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'o'
}
const fn hexadecimal_constant_indicator(c0: char, c1: char) -> bool {
    c0 == '0' && c1 == 'x'
}

pub const fn sign_char(c: char) -> bool {
    positive_sign_char(c) || negative_sign_char(c)
}
pub const fn positive_sign_char(c: char) -> bool {
    c == '+'
}
pub const fn negative_sign_char(c: char) -> bool {
    c == '-'
}
pub const fn decimal_point_char(c: char) -> bool {
    c == '.'
}
pub const fn exponent_char(c: char) -> bool {
    c == 'e' || c == 'E'
}

pub const fn end_char(c: char) -> bool {
    c == '.'
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Processor character set.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn _char(c: char) -> bool {
    false
        || graphic_char(c)
        || alphanumeric_char(c)
        || solo_char(c)
        || layout_char(c)
        || meta_char(c)
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Graphic characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn graphic_char(c: char) -> bool {
    // "#$&*+-./:<=>?@^~".contains(c)
    match c {
        '#' | '$' | '&' | '*' | '+' | '-' | '.' | '/' | ':' | '<' | '='
        | '>' | '?' | '@' | '^' | '~' => true,
        _ => false,
    }
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Alphanumeric characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn alphanumeric_char(c: char) -> bool {
    alpha_char(c) || decimal_digit_char(c)
}

pub const fn alpha_char(c: char) -> bool {
    letter_char(c) || underscore_char(c)
}

pub const fn letter_char(c: char) -> bool {
    capital_letter_char(c) || small_letter_char(c)
}

pub const fn small_letter_char(c: char) -> bool {
    c.is_ascii() && c.is_lowercase()
}
pub const fn capital_letter_char(c: char) -> bool {
    c.is_ascii() && c.is_uppercase()
}
pub const fn decimal_digit_char(c: char) -> bool {
    c.is_digit(10)
    // match c {
    //     '0'..='9' => true,
    //     _ => false,
    // }
}
pub const fn binary_digit_char(c: char) -> bool {
    c.is_digit(2)
    // match c {
    //     '0'..='1' => true,
    //     _ => false,
    // }
}
pub const fn octal_digit_char(c: char) -> bool {
    c.is_digit(8)
    // match c {
    //     '0'..='7' => true,
    //     _ => false,
    // }
}
pub const fn hexadecimal_digit_char(c: char) -> bool {
    c.is_digit(16)
    // match c {
    //     '0'..='9' => true,
    //     'a'..='f' => true,
    //     'A'..='F' => true,
    //     _ => false,
    // }
}
pub const fn underscore_char(c: char) -> bool {
    c == '_'
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Solo characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn solo_char(c: char) -> bool {
    false
        || cut_char(c)
        || open_char(c)
        || close_char(c)
        || comma_char(c)
        || semicolon_char(c)
        || open_list_char(c)
        || close_list_char(c)
        || open_curly_char(c)
        || close_curly_char(c)
        || head_tail_separator_char(c)
        || end_line_comment_char(c)
}

pub const fn cut_char(c: char) -> bool {
    c == '!'
}
pub const fn open_char(c: char) -> bool {
    c == '('
}
pub const fn close_char(c: char) -> bool {
    c == ')'
}
pub const fn comma_char(c: char) -> bool {
    c == ','
}
pub const fn semicolon_char(c: char) -> bool {
    c == ';'
}
pub const fn open_list_char(c: char) -> bool {
    c == '['
}
pub const fn close_list_char(c: char) -> bool {
    c == ']'
}
pub const fn open_curly_char(c: char) -> bool {
    c == '{'
}
pub const fn close_curly_char(c: char) -> bool {
    c == '}'
}
pub const fn head_tail_separator_char(c: char) -> bool {
    c == '|'
}
pub const fn end_line_comment_char(c: char) -> bool {
    c == '%'
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Layout characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn layout_char(c: char) -> bool {
    space_char(c) || horizontal_tab_char(c) || new_line_char(c)
}

pub const fn space_char(c: char) -> bool {
    c == ' '
}
pub const fn horizontal_tab_char(c: char) -> bool {
    c == '\t'
}
pub const fn new_line_char(c: char) -> bool {
    c == '\n'
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Meta characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

pub const fn meta_char(c: char) -> bool {
    false
        || backslash_char(c)
        || single_quote_char(c)
        || double_quote_char(c)
        || back_quote_char(c)
}

pub const fn backslash_char(c: char) -> bool {
    c == '\\'
}
pub const fn single_quote_char(c: char) -> bool {
    c == '\''
}
pub const fn double_quote_char(c: char) -> bool {
    c == '"'
}
pub const fn back_quote_char(c: char) -> bool {
    c == '`'
}
