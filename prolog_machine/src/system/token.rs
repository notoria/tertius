use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use core::error;
use core::fmt::{self, Debug, Display};

use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity};
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

#[derive(Debug, Clone, Copy)]
enum Type {
    Text,
    Term,
}

pub(super) fn from_chars(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$token_from_chars", 5);
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let syntax_err = |mchn: &mut Machine, reason: &str| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let reason = mchn.mk_atom(reason).unwrap();
        let cell = mchn.syntax_error(reason, pi);
        Some(mchn.throw(cell))
    };
    let addrs_from = |a0: Addr| -> (Vec<Addr>, Addr) {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    mchn.deref(addr::heap(i + 1))
                }
                _ => break,
            }
        }
        (addrs, a)
    };
    let skip = |mchn: &Machine, n: usize, a: Addr| -> Addr {
        let mut a = mchn.deref(a);
        for _ in 0..n {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Ref => break,
                cell::Con => {
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        a
    };
    // type
    // token
    // variable
    // Cs0
    // Cs
    let a0 = mchn.deref(addr::reg(0));
    let cell0 = *mchn.store(a0);
    let ty = match cell0.tag() {
        cell::Ref => None,
        cell::Con => {
            use crate::debug::P;

            let c0 = unsafe { cell::con::from_raw(cell0.value()) };
            let cell::con::Atom = c0.tag() else { return fail(mchn) };
            let atom = unsafe { cell::con::atom::from_raw(c0.value()) };
            match &*P(&*mchn, &atom) {
                "text" => Some(Type::Text),
                "term" => Some(Type::Term),
                _ => return fail(mchn),
            }
        }
        cell::Lis | cell::Str => return fail(mchn),
    };
    let a3 = mchn.deref(addr::reg(3));
    let (addrs, tail) = addrs_from(a3);
    'tail: {
        let cell = *mchn.store(tail);
        if let cell::Ref = cell.tag() {
            break 'tail;
        }
        let cell::Con = cell.tag() else { return fail(mchn) };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Atom = c.tag() else { return fail(mchn) };
        let atom = unsafe { con::atom::from_raw(c.value()) };
        if atom.get_tiny() != Some("[]") {
            return fail(mchn);
        }
    }
    if addrs.iter().copied().any(|a| {
        let cell = *mchn.store(a);
        if let cell::Ref = cell.tag() {
            return false;
        }
        let cell::Con = cell.tag() else { return true };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Atom = c.tag() else { return true };
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let atom = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        atom.chars().count() != 1
    }) {
        return fail(mchn);
    }
    '_tail: {
        let cell = *mchn.store(tail);
        if let cell::Ref = cell.tag() {
            return instantiation_err(mchn);
        }
    }
    if addrs.iter().copied().any(|a| {
        let cell = *mchn.store(a);
        cell.tag() == cell::Ref
    }) {
        return instantiation_err(mchn);
    }
    let string: String = addrs
        .into_iter()
        .map(|a| {
            let cell = *mchn.store(a);
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let atom = unsafe { con::atom::from_raw(c.value()) };
            let atom = match atom.get_tiny() {
                Some(atom) => atom,
                None => &**mchn.get_atom(&atom).unwrap(),
            };
            let mut iter = atom.chars();
            let c = iter.next().unwrap();
            assert_eq!(iter.next(), None);
            c
        })
        .collect();
    let Some(ty) = ty else { return instantiation_err(mchn) };
    let nil = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        cell::from_con(cell::con::from_atom(name))
    };
    let mut list = nil;
    let (cell, len) = if let Type::Term = ty {
        use prolog::lexer;
        use prolog::lexer::Token;

        let (token, len) = match lexer::read_token(&*string) {
            Ok((token, str)) => (token, string.len() - str.len()),
            Err(e) => {
                log::debug!("from_chars: {:?}", e);
                return syntax_err(mchn, &*e.to_string());
            }
        };
        let (name, cell) = match token {
            Token::Variable(name) => {
                let name = {
                    let name = mchn.mk_atom(name).unwrap();
                    let c = cell::con::from_atom(name);
                    cell::from_con(c)
                };
                let var = {
                    let h = mchn.h;
                    let a = addr::heap(h);
                    let cell = cell::from_ref(a);
                    mchn.heap.push(cell);
                    mchn.h += 1;
                    cell
                };
                let cell = {
                    let equal = {
                        let name = cell::con::Atom::try_from("=").unwrap();
                        let arity = Arity::try_from(2).unwrap();
                        cell::from_pi(Pi::from((name, arity)))
                    };
                    let h = mchn.h;
                    let cell = cell::from_str(h + 1);
                    mchn.heap.extend_from_slice(&[cell, equal]);
                    mchn.h += 2;
                    mchn.heap.extend_from_slice(&[name, var]);
                    mchn.h += 2; // Arity.
                    cell
                };
                list = {
                    let h = mchn.h;
                    mchn.heap.extend_from_slice(&[cell, nil]);
                    mchn.h += 2;
                    cell::from_lis(h)
                };
                ("variable", Some(var))
            }
            Token::Float(flt) => {
                let flt = mchn.mk_flt(flt).unwrap();
                let c = cell::con::from_flt(flt);
                let cell = cell::from_con(c);
                ("float", Some(cell))
            }
            Token::Integer(int) => {
                let int = mchn.mk_int(int).unwrap();
                let c = cell::con::from_int(int);
                let cell = cell::from_con(c);
                ("integer", Some(cell))
            }
            Token::Atom(name) => {
                let name = mchn.mk_atom(name).unwrap();
                let c = cell::con::from_atom(name);
                let cell = cell::from_con(c);
                ("atom", Some(cell))
            }
            Token::DoubleQuotedList(dql) => {
                // let cell = match mchn.flags.double_quotes {
                //     DoubleQuotes::Atom => {
                //     }
                //     DoubleQuotes::Chars => {
                //     }
                //     DoubleQuotes::Codes => {
                //     }
                // };
                let nil = {
                    let name = cell::con::Atom::try_from("[]").unwrap();
                    cell::from_con(cell::con::from_atom(name))
                };
                let mut list = nil;
                let mut buffer = [0; 4];
                for c in dql.chars().rev() {
                    let h = mchn.h;
                    let name =
                        mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
                    let c = cell::con::from_atom(name);
                    let cell = cell::from_con(c);
                    mchn.heap.extend_from_slice(&[cell, list]);
                    mchn.h += 2;
                    list = cell::from_lis(h);
                }
                ("double_quoted_list", Some(list))
            }
            // Token::BackQuotedString(string),
            Token::Open => ("open", None),
            Token::OpenCt => ("open_ct", None),
            Token::Close => ("close", None),
            Token::OpenList => ("open_list", None),
            Token::CloseList => ("close_list", None),
            Token::OpenCurly => ("open_curly", None),
            Token::CloseCurly => ("close_curly", None),
            Token::HtSep => ("ht_sep", None),
            Token::Comma => ("comma", None),
            Token::End => ("end", None),
        };
        let cell = if let Some(cell0) = cell {
            let h = mchn.h;
            let name = mchn.mk_atom(name).unwrap();
            let pi = {
                let arity = Arity::try_from(1).unwrap();
                let pi = Pi::from((name, arity));
                cell::from_pi(pi)
            };
            let cell = cell::from_str(h + 1);
            mchn.heap.extend_from_slice(&[cell, pi, cell0]);
            mchn.h += 3;
            cell
        } else {
            let name = mchn.mk_atom(name).unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        (cell, len)
    } else {
        let (token, len) = match self::read_token(&*string) {
            Ok((token, str)) => (token, string.len() - str.len()),
            Err(e) => {
                log::debug!("from_chars: {:?}", e);
                return syntax_err(mchn, &*e.to_string());
            }
        };
        let (name, s) = match token {
            Token::Layout(s) => ("layout", Some(s)),
            Token::Comment(s) => ("comment", Some(s)),
            Token::Variable(s) => ("variable", Some(s)),
            Token::Float(s) => ("float", Some(s)),
            Token::Integer(s) => ("integer", Some(s)),
            Token::Atom(s) => ("atom", Some(s)),
            Token::DoubleQuotedList(s) => ("double_quoted_list", Some(s)),
            Token::BackQuotedString(s) => ("back_quoted_string", Some(s)),
            Token::Open => ("open", None),
            Token::Close => ("close", None),
            Token::OpenList => ("open_list", None),
            Token::CloseList => ("close_list", None),
            Token::OpenCurly => ("open_curly", None),
            Token::CloseCurly => ("close_curly", None),
            Token::HtSep => ("ht_sep", None),
            Token::Comma => ("comma", None),
            Token::End => ("end", None),
        };
        let cell = if let Some(s) = s {
            let nil = {
                let name = cell::con::Atom::try_from("[]").unwrap();
                cell::from_con(cell::con::from_atom(name))
            };
            let mut list = nil;
            let mut buffer = [0; 4];
            for c in s.chars().rev() {
                let h = mchn.h;
                let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
                let c = cell::con::from_atom(name);
                let cell = cell::from_con(c);
                mchn.heap.extend_from_slice(&[cell, list]);
                mchn.h += 2;
                list = cell::from_lis(h);
            }
            let h = mchn.h;
            let name = mchn.mk_atom(name).unwrap();
            let pi = {
                let arity = Arity::try_from(1).unwrap();
                let pi = Pi::from((name, arity));
                cell::from_pi(pi)
            };
            let cell = cell::from_str(h + 1);
            mchn.heap.extend_from_slice(&[cell, pi, list]);
            mchn.h += 3;
            cell
        } else {
            let name = mchn.mk_atom(name).unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        (cell, len)
    };
    mchn.regs[5] = list;
    mchn.unify(addr::reg(2), addr::reg(5));
    if mchn.fail {
        return None;
    }
    mchn.regs[5] = cell;
    mchn.unify(addr::reg(1), addr::reg(5));
    if mchn.fail {
        return None;
    }
    let n = string[..len].chars().count();
    let a = skip(mchn, n, a3);
    mchn.unify(a, addr::reg(4));
    None
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum Error {
    UnexpectedEof,

    BackQuotedString,
    // ExpectedSingleQuote,
    // Float(f64),
    FloatOverflow,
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
            Error::FloatOverflow => f.debug_tuple("float_overflow").finish(),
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
pub enum Token<'a> {
    Layout(&'a str),
    Comment(&'a str),
    Variable(&'a str),
    Float(&'a str),
    Integer(&'a str),
    Atom(&'a str),
    DoubleQuotedList(&'a str),
    BackQuotedString(&'a str),
    Open,
    Close,
    OpenList,
    CloseList,
    OpenCurly,
    CloseCurly,
    HtSep,
    Comma,
    End,
}

fn read_token<'a>(s: &'a str) -> Result<(Token<'a>, &'a str), Error> {
    let mut chars = s.chars();
    let mut d = chars.next();
    let Some(c) = d else { return Err(Error::UnexpectedEof) };
    d = chars.next();
    let tuple = match (c, d) {
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Layout text.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        (c0, _) if layout_char(c0) => layout(s)?,
        (c0, _) if end_line_comment_char(c0) => comment(s)?,
        (c0, Some(c)) if comment_open(c0, c) => comment(s)?,
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Other tokens.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        (c0, Some(c))
            if end_char(c0) && (layout_char(c) || end_line_comment_char(c)) =>
        {
            (Token::End, &s[c0.len_utf8()..])
        }
        (c0, None) if end_char(c0) => (Token::End, &s[c0.len_utf8()..]),
        (c0, _) if open_char(c0) => (Token::Open, &s[c0.len_utf8()..]),
        (c0, _) if close_char(c0) => (Token::Close, &s[c0.len_utf8()..]),
        (c0, _) if open_list_char(c0) => (Token::OpenList, &s[c0.len_utf8()..]),
        (c0, _) if close_list_char(c0) => {
            (Token::CloseList, &s[c0.len_utf8()..])
        }
        (c0, _) if open_curly_char(c0) => {
            (Token::OpenCurly, &s[c0.len_utf8()..])
        }
        (c0, _) if close_curly_char(c0) => {
            (Token::CloseCurly, &s[c0.len_utf8()..])
        }
        (c0, _) if head_tail_separator_char(c0) => {
            (Token::HtSep, &s[c0.len_utf8()..])
        }
        (c0, _) if comma_char(c0) => (Token::Comma, &s[c0.len_utf8()..]),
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
            (Token::Atom(&s[..c0.len_utf8()]), &s[c0.len_utf8()..])
        }
        (c0, _) if cut_char(c0) => {
            (Token::Atom(&s[..c0.len_utf8()]), &s[c0.len_utf8()..])
        }
        /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
            Numbers.
        - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
        (c0, Some(c)) if c0 == '0' && single_quote_char(c) => {
            // let s0 = &s[c0.len_utf8()..];
            let pos = 'cc: {
                let s0 = chars.as_str();
                let c = match chars.next() {
                    Some(c) => c,
                    None => break 'cc c0.len_utf8(),
                };
                if let Some((_, s0)) = non_quote_char(s0)? {
                    break 'cc s.len() - s0.len();
                }
                match c {
                    // _ if let Some((_, s)) = non_quote_char(s)? => Ok(c),
                    c if single_quote_char(c) => {
                        // s = chars.as_str();
                        match chars.next() {
                            Some(c) if single_quote_char(c) => {
                                s.len() - chars.as_str().len()
                            }
                            _ => c0.len_utf8(),
                        }
                    }
                    c if double_quote_char(c) => s.len() - chars.as_str().len(),
                    c if back_quote_char(c) => s.len() - chars.as_str().len(),
                    _ => c0.len_utf8(),
                }
            };
            (Token::Integer(&s[..pos]), &s[pos..])
        }
        (c0, Some(c)) if binary_constant_indicator(c0, c) => {
            match integer_token(chars.as_str(), 2, binary_digit_char) {
                Ok((token, s)) => (token, s),
                Err(_) => {
                    (Token::Integer(&s[..c0.len_utf8()]), &s[c0.len_utf8()..])
                }
            }
        }
        (c0, Some(c)) if octal_constant_indicator(c0, c) => {
            match integer_token(chars.as_str(), 8, octal_digit_char) {
                Ok((token, s)) => (token, s),
                Err(_) => {
                    (Token::Integer(&s[..c0.len_utf8()]), &s[c0.len_utf8()..])
                }
            }
        }
        (c0, Some(c)) if hexadecimal_constant_indicator(c0, c) => {
            match integer_token(chars.as_str(), 16, hexadecimal_digit_char) {
                Ok((token, s)) => (token, s),
                Err(_) => {
                    (Token::Integer(&s[..c0.len_utf8()]), &s[c0.len_utf8()..])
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

fn layout<'a>(mut s: &'a str) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
    let mut chars = s.chars();
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if layout_char(c) => (),
            _ => break,
        }
    }
    let len = s0.len() - s.len();
    Ok((Token::Layout(&s0[..len]), s))
}

fn comment<'a>(mut s: &'a str) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
    let mut chars = s0.chars();
    match chars.next().unwrap() {
        c if end_line_comment_char(c) => loop {
            s = chars.as_str();
            match chars.next() {
                Some(c) => match c {
                    c if new_line_char(c) => break,
                    c if comment_text(c) => (),
                    c => return Err(Error::UnexpectedChar(c)),
                },
                None => return Err(Error::UnexpectedEof),
            }
        },
        c if comment_1_char(c) => {
            assert!(comment_2_char(chars.next().unwrap()));
            let mut d = chars.next();
            let Some(mut c) = d else { return Err(Error::UnclosedComment) };
            d = chars.next();
            loop {
                s = chars.as_str();
                (c, d) = match (c, d) {
                    (c0, Some(c)) if comment_close(c0, c) => break,
                    (c0, Some(c)) if comment_text(c0) => (c, chars.next()),
                    (_, None) => return Err(Error::UnclosedComment),
                    (c, _) => return Err(Error::UnexpectedChar(c)),
                }
            }
        }
        _ => unreachable!(),
    }
    let len = s0.len() - s.len();
    Ok((Token::Comment(&s0[..len]), s))
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Names.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fn letter_digit_token<'a>(
    mut s: &'a str,
) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
    let mut chars = s.chars();
    debug_assert!(small_letter_char(chars.clone().next().unwrap()));
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if alphanumeric_char(c) => (),
            _ => break,
        }
    }
    let len = s0.len() - s.len();
    debug_assert!(len > 0);
    Ok((Token::Atom(&s0[..len]), s))
}

fn graphic_token<'a>(mut s: &'a str) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
    let mut chars = s.chars();
    debug_assert!(graphic_token_char(chars.clone().next().unwrap()));
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if graphic_token_char(c) => (),
            _ => break,
        }
    }
    let len = s0.len() - s.len();
    debug_assert!(len > 0);
    Ok((Token::Atom(&s0[..len]), s))
}

fn quoted_token<'a>(mut s: &'a str) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
    let mut chars = s.chars();
    let _test = single_quote_char(chars.next().unwrap());
    debug_assert!(_test);
    loop {
        s = chars.as_str();
        let Some(c) = chars.next() else {
            return Err(Error::UnclosedSingleQuote);
        };
        if let Some((_, s)) = non_quote_char(s)? {
            chars = s.chars();
            continue;
        }
        match c {
            // _ if let Some((c, s)) = non_quote_char(s)? => { chars = s.chars() }
            c if single_quote_char(c) => {
                s = chars.as_str();
                match chars.next() {
                    Some(c) if single_quote_char(c) => (),
                    _ => break,
                }
            }
            c if double_quote_char(c) => (),
            c if back_quote_char(c) => (),
            c if backslash_char(c) => match chars.next() {
                Some(c) if new_line_char(c) => (),
                Some(c) => return Err(Error::UnexpectedChar(c)),
                None => return Err(Error::UnclosedSingleQuote),
            },
            c => return Err(Error::UnexpectedChar(c)),
        }
    }
    let len = s0.len() - s.len();
    Ok((Token::Atom(&s0[..len]), s))
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Quoted characters.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fn double_quoted_list_token<'a>(
    mut s: &'a str,
) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
    let mut chars = s.chars();
    let _test = double_quote_char(chars.next().unwrap());
    debug_assert!(_test);
    loop {
        s = chars.as_str();
        let Some(c) = chars.next() else {
            return Err(Error::UnclosedDoubleQuote);
        };
        if let Some((_, s)) = non_quote_char(s)? {
            chars = s.chars();
            continue;
        }
        match c {
            // c if let Some(c) = self.non_quote_char(c)? => Ok(c),
            c if single_quote_char(c) => (),
            c if double_quote_char(c) => {
                s = chars.as_str();
                match chars.next() {
                    Some(d) if double_quote_char(d) => (),
                    _ => break,
                }
            }
            c if back_quote_char(c) => (),
            c if backslash_char(c) => match chars.next() {
                Some(c) if new_line_char(c) => (),
                Some(c) => return Err(Error::UnexpectedChar(c)),
                None => return Err(Error::UnclosedDoubleQuote),
            },
            c => return Err(Error::UnexpectedChar(c)),
        }
    }
    let len = s0.len() - s.len();
    Ok((Token::DoubleQuotedList(&s0[..len]), s))
}

fn back_quoted_string<'a>(
    mut s: &'a str,
) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
    let mut chars = s.chars();
    let _test = back_quote_char(chars.next().unwrap());
    debug_assert!(_test);
    loop {
        s = chars.as_str();
        let Some(c) = chars.next() else {
            return Err(Error::UnclosedBackQuote);
        };
        if let Some((_, s)) = non_quote_char(s)? {
            chars = s.chars();
            continue;
        }
        match c {
            // c if let Some(c) = self.non_quote_char(c)? => Ok(c),
            c if single_quote_char(c) => (),
            c if double_quote_char(c) => (),
            c if back_quote_char(c) => {
                s = chars.as_str();
                match chars.next() {
                    Some(d) if back_quote_char(d) => (),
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
    let len = s0.len() - s.len();
    Ok((Token::BackQuotedString(&s0[..len]), s))
}

fn escape_char<'a, F>(
    mut s: &'a str,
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
        s = chars.as_str();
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
        Ok(c) => Ok((c, s)),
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

fn variable_token<'a>(mut s: &'a str) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
    let mut chars = s.chars();
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if alphanumeric_char(c) => (),
            _ => break,
        }
    }
    let len = s0.len() - s.len();
    Ok((Token::Variable(&s0[..len]), s))
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Number.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

fn number_token<'a>(mut s: &'a str) -> Result<(Token<'a>, &'a str), Error> {
    let s0 = s;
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
                match chars.next() {
                    Some(c) if sign_char(c) => num.push(c),
                    Some(_) | None => (),
                }
            }
            Some(_) | None => break 'number,
        }
        s = decimal_digits(&mut num, s);
        if !decimal_digit_char(num.chars().last().unwrap()) {
            while !decimal_digit_char(num.chars().last().unwrap()) {
                num.pop();
            }
            s = s0;
        }
    }
    let len = s0.len() - s.len();
    if integer {
        Ok((Token::Integer(&s0[..len]), s))
    } else {
        match num.parse::<f64>() {
            // Ok(f) if f.is_finite() => {
            //     let flt = Flt::try_from(f).unwrap();
            //     Ok((Token::Float(&s0[..len]), s))
            // }
            Ok(_) => Ok((Token::Float(&s0[..len]), s)),
            Err(_) => Err(Error::InvalidFloat),
        }
    }
}

fn integer_token<'a, F>(
    mut s: &'a str,
    radix: u32,
    digit_char: F,
) -> Result<(Token<'a>, &'a str), Error>
where
    F: Fn(char) -> bool,
{
    let _ = radix;
    let s0 = s;
    let mut chars = s.chars();
    loop {
        s = chars.as_str();
        match chars.next() {
            Some(c) if digit_char(c) => (),
            _ => break,
        }
    }
    let len = s0.len() - s.len();
    if len > 0 {
        Ok((Token::Integer(&s0[..len]), s))
    } else {
        chars = s.chars();
        match chars.next() {
            Some(c) => Err(Error::UnexpectedChar(c)),
            None => Err(Error::UnexpectedEof),
        }
    }
}

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - **/

#[allow(dead_code)]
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
}
pub const fn binary_digit_char(c: char) -> bool {
    c.is_digit(2)
}
pub const fn octal_digit_char(c: char) -> bool {
    c.is_digit(8)
}
pub const fn hexadecimal_digit_char(c: char) -> bool {
    c.is_digit(16)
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
