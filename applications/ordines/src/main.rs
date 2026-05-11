#![no_std]

extern crate alloc;
extern crate std;

extern crate env_logger;
extern crate log;
#[cfg(feature = "memory")]
extern crate prolog_allocator;
extern crate prolog_machine as engine;
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
extern crate signal_hook;
#[cfg(feature = "jemalloc")]
extern crate tikv_jemallocator as jemallocator;

// #[cfg(feature = "memory")]
// use std::alloc;
#[cfg(feature = "jemalloc")]
use jemallocator::Jemalloc;
#[cfg(feature = "memory")]
use prolog_allocator::Memory;
#[cfg(feature = "memory")]
#[global_allocator]
static ALLOCATOR: Memory<std::alloc::System> = Memory::new(std::alloc::System);
#[cfg(feature = "jemalloc")]
#[global_allocator]
static ALLOCATOR: Memory<Jemalloc> = Memory::new(Jemalloc);

use alloc::vec::Vec;

use engine::cgenerator as cg;
use engine::prolog;
use engine::{Machine, Stream};

fn main() {
    use std::env;

    env_logger::builder().format_timestamp(None).init();
    #[cfg(feature = "memory")]
    {
        let cap = match env::var("ORDINES_MEMORY") {
            Ok(value) => match value.parse::<usize>() {
                Ok(cap) => cap,
                Err(e) => {
                    log::warn!("Memory: {:?} {:?}", value, e);
                    (isize::MAX / 2) as _
                }
            },
            Err(_) => (isize::MAX / 2) as _,
        };
        ALLOCATOR.reserve(cap);
    }
    let mut env = engine::machine::Environment::new();
    env.arguments = env::args().collect();
    env.library = 'lib: {
        use alloc::borrow::ToOwned;
        use std::path::PathBuf;

        let Some(library) = env::var("HOME").ok() else { break 'lib None };
        let path: PathBuf = [&*library, ".ordines", "library"].iter().collect();
        Some(path.to_str().unwrap().to_owned())
    };
    // let source = Stream::options()
    //     .read(true)
    //     .ty(engine::stream::Type::Text)
    //     .open_with_bytes(include_str!("../source.pl"));
    let mut mchn = Machine::options()
        .stream_alias(Stream::stdin(), "user_input")
        .stream_alias(Stream::stdout(), "user_output")
        .stream_alias(Stream::stderr(), "user_error")
        // .stream_alias(source, "source")
        .environment(env)
        .sysfunc(true)
        .build();
    // #[cfg(feature = "memory")]
    // {
    //     let cap = match env::var("ORDINES_MEMORY") {
    //         Ok(value) => match value.parse::<usize>() {
    //             Ok(cap) => cap,
    //             Err(e) => {
    //                 log::warn!("Memory: {:?} {:?}", value, e);
    //                 (isize::MAX / 2) as _
    //             }
    //         },
    //         Err(_) => (isize::MAX / 2) as _,
    //     };
    //     ALLOCATOR.reserve(cap);
    //     mchn.oom = || ALLOCATOR.available() < 0;
    // }
    #[cfg(feature = "memory")]
    {
        mchn.oom = || ALLOCATOR.available() < 0;
    }
    #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
    {
        use std::sync::Arc;

        signal_hook::flag::register(
            signal_hook::consts::SIGTERM,
            Arc::clone(&mchn.interrupt),
        )
        .unwrap();
        signal_hook::flag::register(
            signal_hook::consts::SIGINT,
            Arc::clone(&mchn.interrupt),
        )
        .unwrap();
        signal_hook::flag::register_conditional_shutdown(
            signal_hook::consts::SIGPIPE,
            0x8d,
            Arc::new(std::sync::atomic::AtomicBool::from(true)),
        )
        .unwrap();
    }
    #[cfg(feature = "bootstrapped")]
    let mut stream = Stream::options()
        .read(true)
        .open_with_bytes(include_str!("../bootstrap.pl"));
    #[cfg(feature = "freestanding")]
    let mut stream = Stream::stdin();
    let mut clauses = Vec::new();
    'error: loop {
        let term = {
            use alloc::string::String;

            use engine::stream::EndOfStream;
            use prolog::Parser;
            use prolog::lexer;
            use prolog::lexer::Token;

            let mut eof = false;
            let mut string = String::new();
            let mut tokens = Vec::new();
            'outer: loop {
                'inner: {
                    if !eof {
                        match stream.next_char() {
                            Some(Ok(c)) => {
                                string.push(c);
                                if c == '\n' {
                                    break 'inner;
                                }
                            }
                            Some(Err(e)) => {
                                stream.update_end_of_stream();
                                log::error!("{:?}", e);
                                continue 'error;
                            }
                            None => {
                                eof = true;
                                break 'inner;
                            }
                        }
                        if !string.ends_with('.') {
                            continue 'outer;
                        }
                        match stream.peek_char() {
                            Some(Ok(c)) => {
                                if !(lexer::layout_char(c)
                                    || lexer::end_line_comment_char(c))
                                {
                                    continue 'outer;
                                }
                            }
                            Some(Err(e)) => {
                                stream.update_end_of_stream();
                                log::error!("{:?}", e);
                                continue 'error;
                            }
                            None => break 'inner,
                        }
                    }
                }
                // if string.is_empty() {
                //     stream.set_end_of_stream(EndOfStream::Past);
                //     mchn.fail = true;
                //     return None;
                // }
                let mut str = &*string;
                let (str, error) = loop {
                    str = match lexer::read_token(str) {
                        Ok((token @ Token::End, str)) => {
                            tokens.push(token);
                            break (str, None);
                        }
                        Ok((token, str)) => {
                            tokens.push(token);
                            str
                        }
                        Err(e) => break (str, Some(e)),
                    }
                };
                if let Some(e) = error {
                    match e {
                        lexer::Error::UnexpectedEof => {
                            if !eof {
                                string.drain(..string.len() - str.len());
                                continue;
                            }
                            stream.set_end_of_stream(EndOfStream::Past);
                            if tokens.is_empty() {
                                // mchn.fail = true;
                                break 'error;
                            }
                        }
                        lexer::Error::UnclosedSingleQuote
                        | lexer::Error::UnclosedDoubleQuote
                        | lexer::Error::UnclosedBackQuote
                        | lexer::Error::UnclosedComment => {
                            if !eof {
                                string.drain(..string.len() - str.len());
                                continue;
                            }
                            stream.set_end_of_stream(EndOfStream::Past);
                        }
                        _ => stream.update_end_of_stream(),
                    }
                    log::debug!("tokens: {:?} {:?} {:?}", tokens, str, e);
                    log::error!("{:?}", e);
                    break 'error;
                }
                let mut parser =
                    Parser::new(&mchn.ops, mchn.flags.double_quotes);
                let (result, tokens) = parser.read_term(tokens);
                stream.update_end_of_stream();
                match result {
                    Ok(term) => break term,
                    Err(e) => {
                        log::debug!("tokens: {:?}", tokens);
                        log::error!("{:?}", e);
                        break 'error;
                    }
                }
            }
        };
        log::trace!("term: {:?}", term);
        // Reset.
        {
            use engine::types::Mode;

            mchn.fail = false;
            mchn.mode = Mode::Write;
            mchn.clear_trail();
            mchn.clear_regs();
            mchn.clear_heap();
            mchn.clear_stack();

            mchn.clear_error();

            mchn.inferences.0 = 0;
        }
        let (predicates, query) = match term.indicator() {
            Some((name, 1)) if &**name == "?-" => {
                let query = match cg::Query::try_from(term) {
                    Ok(query) => query,
                    Err(_) => {
                        log::error!("Inadmissible query.");
                        continue;
                    }
                };
                if clauses.is_empty() {
                    (None, Some(query))
                } else {
                    let option = Some(clauses);
                    clauses = Vec::new();
                    (option, Some(query))
                }
            }
            Some(_) => {
                let clause = match cg::Clause::try_from(term) {
                    Ok(clause) => clause,
                    Err(_) => {
                        log::error!("Inadmissible clause.");
                        continue;
                    }
                };
                clauses.push(clause);
                (None, None)
            }
            None => {
                log::error!("Inadmissible clause.");
                continue;
            }
        };
        match predicates {
            Some(clauses) => {
                // let mut p = mchn.code.len();
                mchn.compile_predicates_from_clauses(clauses)
                    // .into_iter()
                    // .inspect(|(pi, code)| {
                    //     log::info!("{:?}", pi);
                    //     code.iter().for_each(|instr| {
                    //         log::info!("{} {:?}", p, instr);
                    //         p += 1
                    //     });
                    // })
                    // .for_each(|(pi, code)| {
                    //     // use engine::instructions::{Instr, Control};

                    //     let idx = mchn.code.len();
                    //     // if !code[1..].iter().any(|i| match i {
                    //     //     Instr::Cut(_) => true,
                    //     //     Instr::Control(
                    //     //         Control::Call(pi, _) | Control::Execute(pi),
                    //     //     ) => match (&**pi.name(), pi.arity()) {
                    //     //         (";", 2) | ("->", 2) => true,
                    //     //         _ => false,
                    //     //     },
                    //     //     _ => false,
                    //     // }) {
                    //     //     ca += 1
                    //     // }
                    //     mchn.code.extend(code);
                    //     if mchn.pi_pa
                    //         .insert(
                    //             pi.clone(),
                    //             engine::Pa::Compiled(idx, pi.arity()),
                    //         )
                    //         .is_some()
                    //     {
                    //         log::warn!("Overwriting predicate {:?}", pi)
                    //     }
                    // })
                    ;
            }
            None => (),
        }
        match query {
            // Some(query) => mchn.query(query),
            Some(query) => {
                let code = mchn.compile_query(query);
                unsafe { mchn.execute_query(&code) }
            }
            None => (),
        }
    }
}
