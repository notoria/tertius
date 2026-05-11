#![allow(clippy::all)]
use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::cmp::Ordering;
use core::str::FromStr;

#[cfg(all(
    feature = "terminal",
    not(any(target_arch = "wasm32", target_os = "android"))
))]
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
#[cfg(all(
    feature = "terminal",
    not(any(target_arch = "wasm32", target_os = "android"))
))]
use crossterm::terminal;
use hashbrown::{HashMap, HashSet};
use stream::{self, EndOfStream, EofAction, Stream};

use self::cell::con;
use crate::constants::*;
use crate::{Addr, Arity, Cell};
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Mode {
    Read,
    Write,
}

pub(super) fn stream_get(
    mchn: &mut Machine,
    a: Addr,
    mode: Option<Mode>,
    ty: Option<stream::Type>,
    alias: bool,
    pi: (&str, usize),
) -> Result<(usize, Stream), Cell> {
    use crate::debug::P;

    // Order of check:
    // Instantiation error.
    // Domain error.
    // Existence error.
    // Permission error.
    let instantiation_err = |mchn: &mut Machine| -> Cell {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        mchn.instantiation_error(pi)
    };
    let domain_err = |mchn: &mut Machine, culprit| -> Cell {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let domain = if alias { "stream_or_alias" } else { "stream" };
        let domain = mchn.mk_atom(domain).unwrap();
        mchn.domain_error(domain, culprit, pi)
    };
    let cell = *mchn.store(a);
    let (id, term) = match cell.tag() {
        cell::Ref => return Err(instantiation_err(mchn)),
        cell::Con => {
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Atom if alias => {
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    let key = match atom.get_tiny() {
                        Some(atom) => atom,
                        None => &**mchn.get_atom(&atom).unwrap(),
                    };
                    let id = mchn.alias_stream.get(key).copied();
                    (id, cell)
                }
                _ => return Err(domain_err(mchn, cell)),
            }
        }
        cell::Lis => return Err(domain_err(mchn, cell)),
        cell::Str => {
            let i = cell.value() as usize;
            let _cell = mchn.heap[i];
            debug_assert_eq!(_cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(_cell.value()) };
            debug_assert_eq!(c.tag(), con::Atom);
            let pi = unsafe { con::pi::from_raw(c.value()) };
            if (&*P(&*mchn, &pi.name()), *pi.arity()) != ("stream", 1) {
                return Err(domain_err(mchn, cell));
            }
            let a = mchn.deref(addr::heap(i + 1));
            let _cell = *mchn.store(a);
            match _cell.tag() {
                cell::Ref => return Err(instantiation_err(mchn)),
                cell::Con => {
                    let c = unsafe { con::from_raw(_cell.value()) };
                    match c.tag() {
                        con::Int => {
                            let int = unsafe { con::int::from_raw(c.value()) };
                            let id = int.get_tiny().unwrap();
                            assert!(id >= 0);
                            (Some(id as usize), cell)
                        }
                        _ => return Err(domain_err(mchn, cell)),
                    }
                }
                cell::Lis | cell::Str => return Err(domain_err(mchn, cell)),
            }
        }
    };
    let existence_err = |mchn: &mut Machine, culprit| -> Cell {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let category = mchn.mk_atom("stream").unwrap();
        mchn.existence_error(category, culprit, pi)
    };
    let (id, stream) = match id {
        Some(id) => match mchn.streams.get_mut(&id) {
            Some(stream) => (id, stream.clone()),
            None => return Err(existence_err(mchn, term)),
        },
        None => return Err(existence_err(mchn, term)),
    };
    if let Some(mode) = mode {
        let permission_err = |mchn: &mut Machine, operation, culprit| -> Cell {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom(pi.0).unwrap();
                    let arity = Arity::try_from(pi.1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let ty = mchn.mk_atom("stream").unwrap();
            mchn.permission_error(operation, ty, culprit, pi)
        };
        match mode {
            Mode::Read if !stream.is_read() => {
                let operation = mchn.mk_atom("input").unwrap();
                return Err(permission_err(mchn, operation, term));
            }
            Mode::Write if !stream.is_write() => {
                let operation = mchn.mk_atom("output").unwrap();
                return Err(permission_err(mchn, operation, term));
            }
            _ => (),
        }
    }
    // This shouldn't loop.
    while let Some(ty) = ty {
        let operation = match mode {
            Some(Mode::Read) => mchn.mk_atom("input").unwrap(),
            Some(Mode::Write) => mchn.mk_atom("output").unwrap(),
            None => break,
        };
        let permission_err = |mchn: &mut Machine, ty, culprit| -> Cell {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom(pi.0).unwrap();
                    let arity = Arity::try_from(pi.1).unwrap();
                    Pi::from((name, arity))
                }
            };
            mchn.permission_error(operation, ty, culprit, pi)
        };
        match ty {
            stream::Type::Binary if stream.ty() != ty => {
                let ty = mchn.mk_atom("text_stream").unwrap();
                return Err(permission_err(mchn, ty, term));
            }
            stream::Type::Text if stream.ty() != ty => {
                let ty = mchn.mk_atom("binary_stream").unwrap();
                return Err(permission_err(mchn, ty, term));
            }
            _ => (),
        }
        break;
    }
    Ok((id, stream))
}

pub(super) fn put(mchn: &mut Machine) -> Option<Pa> {
    use std::io::Write;

    use crate::debug::P;

    enum Type {
        Byte,
        Char,
    }
    let pi = ("$stream_put", 3);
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
    let domain_err =
        |mchn: &mut Machine, domain: &str, culprit| -> Option<Pa> {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom(pi.0).unwrap();
                    let arity = Arity::try_from(pi.1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let domain = mchn.mk_atom(domain).unwrap();
            let cell = mchn.domain_error(domain, culprit, pi);
            Some(mchn.throw(cell))
        };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2));
    let (id, term) = {
        let cell1 = *mchn.store(a1);
        match cell1.tag() {
            cell::Ref => return instantiation_err(mchn),
            cell::Con | cell::Lis => return domain_err(mchn, "stream", cell1),
            cell::Str => {
                let i = cell1.value() as usize;
                let _cell = mchn.heap[i];
                debug_assert_eq!(_cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(_cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let pi = unsafe { con::pi::from_raw(c.value()) };
                if (&*P(&*mchn, &pi.name()), *pi.arity()) != ("stream", 1) {
                    return domain_err(mchn, "stream", cell1);
                }
                let a = mchn.deref(addr::heap(i + 1));
                let _cell = *mchn.store(a);
                match _cell.tag() {
                    cell::Ref => return instantiation_err(mchn),
                    cell::Con => {
                        let c = unsafe { con::from_raw(_cell.value()) };
                        match c.tag() {
                            con::Int => {
                                let int =
                                    unsafe { con::int::from_raw(c.value()) };
                                let id = match int.get_tiny() {
                                    Some(id) if id >= 0 => id as usize,
                                    _ => {
                                        return domain_err(
                                            mchn, "stream", cell1,
                                        );
                                    }
                                };
                                (Some(id), cell1)
                            }
                            _ => return domain_err(mchn, "stream", cell1),
                        }
                    }
                    cell::Lis | cell::Str => {
                        return domain_err(mchn, "stream", cell1);
                    }
                }
            }
        }
    };
    let existence_err = |mchn: &mut Machine, culprit| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let category = mchn.mk_atom("stream").unwrap();
        let cell = mchn.existence_error(category, culprit, pi);
        Some(mchn.throw(cell))
    };
    let (_, mut stream) = match id {
        Some(id) => match mchn.streams.get_mut(&id) {
            Some(stream) => (id, stream.clone()),
            None => return existence_err(mchn, term),
        },
        None => return existence_err(mchn, term),
    };
    let cell0 = *mchn.store(a0);
    let ty = match cell0.tag() {
        cell::Ref => return instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            match c0.tag() {
                con::Atom => {
                    let atom = unsafe { con::atom::from_raw(c0.value()) };
                    match &*P(&*mchn, &atom) {
                        "byte" => Type::Byte,
                        "char" => Type::Char,
                        ty => {
                            log::debug!("put: {:?}", ty);
                            return fail(mchn);
                        }
                    }
                }
                _ => return fail(mchn),
            }
        }
        cell::Lis | cell::Str => return fail(mchn),
    };
    match ty {
        Type::Byte => {
            let cell2 = *mchn.store(a2);
            assert_eq!(cell2.tag(), cell::Con);
            let c2 = unsafe { con::from_raw(cell2.value()) };
            assert_eq!(c2.tag(), con::Int);
            let int = unsafe { con::int::from_raw(c2.value()) };
            let b = u8::try_from(int.get_tiny().unwrap()).unwrap();
            // TODO: Handle error.
            let _ = stream.write_all(&[b]);
            if stream.end_of_stream() != EndOfStream::At {
                stream.update_end_of_stream();
            }
        }
        Type::Char => {
            let cell2 = *mchn.store(a2);
            assert_eq!(cell2.tag(), cell::Con);
            let c2 = unsafe { con::from_raw(cell2.value()) };
            assert_eq!(c2.tag(), con::Atom);
            let atom = unsafe { con::atom::from_raw(c2.value()) };
            let atom = P(&*mchn, &atom);
            let mut iter = atom.chars();
            let c = iter.next().unwrap();
            assert_eq!(iter.next(), None);
            let mut buffer = [0; 4];
            let buffer = c.encode_utf8(&mut buffer);
            // TODO: Handle error.
            let _ = stream.write_all(buffer.as_bytes());
            if stream.end_of_stream() != EndOfStream::At {
                stream.update_end_of_stream();
            }
        }
    }
    None
}

pub(super) fn peek(mchn: &mut Machine) -> Option<Pa> {
    use std::io;

    use crate::debug::P;

    enum Type {
        Byte,
        Char,
    }
    let pi = ("$stream_peek", 3);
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
    let domain_err =
        |mchn: &mut Machine, domain: &str, culprit| -> Option<Pa> {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom(pi.0).unwrap();
                    let arity = Arity::try_from(pi.1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let domain = mchn.mk_atom(domain).unwrap();
            let cell = mchn.domain_error(domain, culprit, pi);
            Some(mchn.throw(cell))
        };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    // let a2 = mchn.deref(addr::reg(2));
    let (id, term) = {
        let cell1 = *mchn.store(a1);
        match cell1.tag() {
            cell::Ref => return instantiation_err(mchn),
            cell::Con | cell::Lis => return domain_err(mchn, "stream", cell1),
            cell::Str => {
                let i = cell1.value() as usize;
                let _cell = mchn.heap[i];
                debug_assert_eq!(_cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(_cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let pi = unsafe { con::pi::from_raw(c.value()) };
                if (&*P(&*mchn, &pi.name()), *pi.arity()) != ("stream", 1) {
                    return domain_err(mchn, "stream", cell1);
                }
                let a = mchn.deref(addr::heap(i + 1));
                let _cell = *mchn.store(a);
                match _cell.tag() {
                    cell::Ref => return instantiation_err(mchn),
                    cell::Con => {
                        let c = unsafe { con::from_raw(_cell.value()) };
                        match c.tag() {
                            con::Int => {
                                let int =
                                    unsafe { con::int::from_raw(c.value()) };
                                let id = match int.get_tiny() {
                                    Some(id) if id >= 0 => id as usize,
                                    _ => {
                                        return domain_err(
                                            mchn, "stream", cell1,
                                        );
                                    }
                                };
                                (Some(id), cell1)
                            }
                            _ => return domain_err(mchn, "stream", cell1),
                        }
                    }
                    cell::Lis | cell::Str => {
                        return domain_err(mchn, "stream", cell1);
                    }
                }
            }
        }
    };
    let existence_err = |mchn: &mut Machine, culprit| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let category = mchn.mk_atom("stream").unwrap();
        let cell = mchn.existence_error(category, culprit, pi);
        Some(mchn.throw(cell))
    };
    let (_, mut stream) = match id {
        Some(id) => match mchn.streams.get_mut(&id) {
            Some(stream) => (id, stream.clone()),
            None => return existence_err(mchn, term),
        },
        None => return existence_err(mchn, term),
    };
    let eos = stream.end_of_stream();
    let pos = stream.position();
    match stream.end_of_stream() {
        EndOfStream::Not => (),
        EndOfStream::At => {
            let _ = stream.next_byte();
            stream.set_end_of_stream(EndOfStream::Past);
            mchn.fail = true;
            return None;
        }
        EndOfStream::Past => match stream.eof_action() {
            EofAction::Error => {
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let op = mchn.mk_atom("input").unwrap();
                let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                let cell = mchn.permission_error(op, ty, term, pi);
                return Some(mchn.throw(cell));
            }
            EofAction::EofCode => {
                mchn.fail = true;
                return None;
            }
            EofAction::Reset => {
                // FIXME: Handle the `Err`or.
                let _ = stream.reset();
            }
        },
    }
    let cell0 = *mchn.store(a0);
    let ty = match cell0.tag() {
        cell::Ref => return instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            match c0.tag() {
                con::Atom => {
                    let atom = unsafe { con::atom::from_raw(c0.value()) };
                    match &*P(&*mchn, &atom) {
                        "byte" => Type::Byte,
                        "char" => Type::Char,
                        ty => {
                            log::debug!("peek: {:?}", ty);
                            return fail(mchn);
                        }
                    }
                }
                _ => return fail(mchn),
            }
        }
        cell::Lis | cell::Str => return fail(mchn),
    };
    match ty {
        Type::Byte => {
            match stream.peek_byte() {
                Some(Ok(b)) => {
                    let int = mchn.mk_int(b as isize).unwrap();
                    let c = cell::con::from_int(int);
                    let cell = cell::from_con(c);
                    mchn.regs[3] = cell;
                    mchn.unify(addr::reg(2), addr::reg(3));
                }
                Some(Err(e)) => panic!("peek: {:?}", e),
                None => {
                    // Not clear.
                    match (eos, stream.kind()) {
                        (EndOfStream::Not, stream::Kind::Stdin) => {
                            stream.set_end_of_stream(EndOfStream::At);
                        }
                        _ => (),
                    }
                    mchn.fail = true;
                }
            }
            match (eos, pos) {
                (EndOfStream::Past, Some(pos)) => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.set_position(pos);
                }
                _ => (),
            }
        }
        Type::Char => {
            match stream.peek_char() {
                Some(Ok(c)) => {
                    let mut buffer = [0; 4];
                    let name =
                        mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
                    let c = cell::con::from_atom(name);
                    let cell = cell::from_con(c);
                    mchn.regs[3] = cell;
                    mchn.unify(addr::reg(2), addr::reg(3));
                }
                Some(Err(e)) if e.kind() == io::ErrorKind::InvalidData => {
                    let pi = match mchn.code_pi(mchn.p) {
                        Some(pi) => pi,
                        None => {
                            let name = mchn.mk_atom(pi.0).unwrap();
                            let arity = Arity::try_from(pi.1).unwrap();
                            Pi::from((name, arity))
                        }
                    };
                    let flag = mchn.mk_atom("character").unwrap();
                    let cell = mchn.representation_error(flag, pi);
                    return Some(mchn.throw(cell));
                }
                Some(Err(e)) => panic!("peek: {:?}", e),
                None => {
                    // Not clear.
                    match (eos, stream.kind()) {
                        (EndOfStream::Not, stream::Kind::Stdin) => {
                            stream.set_end_of_stream(EndOfStream::At);
                        }
                        _ => (),
                    }
                    mchn.fail = true;
                }
            }
            match (eos, pos) {
                (EndOfStream::Past, Some(pos)) => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.set_position(pos);
                }
                _ => (),
            }
        }
    }
    None
}

// mod get {
//     use super::{EndOfStream, Stream};
//     use crate::constants::{MakeAtom, MakeInt};
//     use crate::{Addr, Arity};
//     use crate::{Machine, Pa, Pi};
//     use crate::{addr, cell};
//
//     pub(super) fn byte(
//         mchn: &mut Machine,
//         mut stream: Stream,
//         a: Addr,
//         i: usize,
//     ) -> Option<Pa> {
//         let b = stream.next_byte();
//         match b {
//             Some(Ok(b)) => {
//                 stream.update_end_of_stream();
//                 let int = mchn.mk_int(b as isize).unwrap();
//                 let c = cell::con::from_int(int);
//                 let cell = cell::from_con(c);
//                 mchn.regs[i] = cell;
//                 mchn.unify(a, addr::reg(i))
//             }
//             // TODO: Handle the error.
//             Some(Err(e)) => panic!("{:?}", e),
//             None => {
//                 stream.set_end_of_stream(EndOfStream::Past);
//                 mchn.fail = true;
//             }
//         }
//         None
//     }
//
//     #[cfg(all(
//         feature = "terminal",
//         not(any(target_arch = "wasm32", target_os = "android"))
//     ))]
//     use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
//     #[cfg(all(
//         feature = "terminal",
//         not(any(target_arch = "wasm32", target_os = "android"))
//     ))]
//     use crossterm::{event, terminal};
//
//     pub(super) fn char(
//         mchn: &mut Machine,
//         mut stream: Stream,
//         a: Addr,
//         i: usize,
//     ) -> Option<Pa> {
//         let c = match stream.kind() {
//             #[cfg(all(
//                 feature = "terminal",
//                 not(any(target_arch = "wasm32", target_os = "android"))
//             ))]
//             stream::Kind::Stdin => {
//                 let raw = &mut *stream.borrow_raw_mut();
//                 let inner = match raw {
//                     stream::raw::Stream::Stdin { inner, .. } => inner,
//                     _ => unreachable!(),
//                 };
//                 if inner.buffer().is_empty() && inner.get_ref().is_terminal() {
//                     if terminal::enable_raw_mode().is_ok() {
//                         let key = loop {
//                             let key = event::read();
//                             if let Ok(Event::Key(key)) = key {
//                                 match key.code {
//                                     KeyCode::Char(_)
//                                     | KeyCode::Enter
//                                     | KeyCode::Tab => break key,
//                                     _ => (),
//                                 }
//                             }
//                         };
//                         if let Err(e) = terminal::disable_raw_mode() {
//                             panic!("failed to disable raw mode: {:?}", e);
//                         }
//                         match key {
//                             KeyEvent {
//                                 code: KeyCode::Char('c'),
//                                 modifiers: KeyModifiers::CONTROL,
//                                 ..
//                             } => {
//                                 #[cfg(all(
//                                     feature = "interrupt",
//                                     not(target_arch = "wasm32")
//                                 ))]
//                                 {
//                                     let pi = ("$stream_get", 3);
//                                     let pi = match mchn.code_pi(mchn.p) {
//                                         Some(pi) => pi,
//                                         None => {
//                                             let name =
//                                                 mchn.mk_atom(pi.0).unwrap();
//                                             let arity =
//                                                 Arity::try_from(pi.1).unwrap();
//                                             Pi::from((name, arity))
//                                         }
//                                     };
//                                     let cell = mchn.interruption_error(pi);
//                                     return Some(mchn.throw(cell));
//                                 }
//                                 #[cfg(any(
//                                     not(feature = "interrupt"),
//                                     target_arch = "wasm32"
//                                 ))]
//                                 Some(Ok('c')) // Ignore.
//                             }
//                             KeyEvent {
//                                 code: KeyCode::Char('d'),
//                                 modifiers: KeyModifiers::CONTROL,
//                                 ..
//                             } => None,
//                             KeyEvent { code, .. } => match code {
//                                 KeyCode::Enter => Some(Ok('\n')),
//                                 KeyCode::Tab => Some(Ok('\t')),
//                                 KeyCode::Char(c) => Some(Ok(c)),
//                                 _ => unreachable!(),
//                             },
//                         }
//                     } else {
//                         log::warn!("failed to enable raw mode");
//                         inner.next_char()
//                     }
//                 } else {
//                     inner.next_char()
//                 }
//             }
//             _ => stream.next_char(),
//         };
//         match c {
//             Some(Ok(c)) => {
//                 stream.update_end_of_stream();
//                 let mut buffer = [0; 4];
//                 let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
//                 let c = cell::con::from_atom(name);
//                 let cell = cell::from_con(c);
//                 mchn.regs[i] = cell;
//                 mchn.unify(a, addr::reg(i));
//             }
//             // TODO: Handle the error.
//             Some(Err(e)) => panic!("{:?}", e),
//             None => {
//                 stream.set_end_of_stream(EndOfStream::Past);
//                 mchn.fail = true;
//             }
//         }
//         None
//     }
// }

pub(super) fn get(mchn: &mut Machine) -> Option<Pa> {
    use std::io;

    use crate::debug::P;

    enum Type {
        Byte,
        Char,
    }
    let pi = ("$stream_get", 3);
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
    let domain_err =
        |mchn: &mut Machine, domain: &str, culprit| -> Option<Pa> {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom(pi.0).unwrap();
                    let arity = Arity::try_from(pi.1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let domain = mchn.mk_atom(domain).unwrap();
            let cell = mchn.domain_error(domain, culprit, pi);
            Some(mchn.throw(cell))
        };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    // let a2 = mchn.deref(addr::reg(2));
    let (id, term) = {
        let cell1 = *mchn.store(a1);
        match cell1.tag() {
            cell::Ref => return instantiation_err(mchn),
            cell::Con | cell::Lis => return domain_err(mchn, "stream", cell1),
            cell::Str => {
                let i = cell1.value() as usize;
                let _cell = mchn.heap[i];
                debug_assert_eq!(_cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(_cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let pi = unsafe { con::pi::from_raw(c.value()) };
                if (&*P(&*mchn, &pi.name()), *pi.arity()) != ("stream", 1) {
                    return domain_err(mchn, "stream", cell1);
                }
                let a = mchn.deref(addr::heap(i + 1));
                let _cell = *mchn.store(a);
                match _cell.tag() {
                    cell::Ref => return instantiation_err(mchn),
                    cell::Con => {
                        let c = unsafe { con::from_raw(_cell.value()) };
                        match c.tag() {
                            con::Int => {
                                let int =
                                    unsafe { con::int::from_raw(c.value()) };
                                let id = match int.get_tiny() {
                                    Some(id) if id >= 0 => id as usize,
                                    _ => {
                                        return domain_err(
                                            mchn, "stream", cell1,
                                        );
                                    }
                                };
                                (Some(id), cell1)
                            }
                            _ => return domain_err(mchn, "stream", cell1),
                        }
                    }
                    cell::Lis | cell::Str => {
                        return domain_err(mchn, "stream", cell1);
                    }
                }
            }
        }
    };
    let existence_err = |mchn: &mut Machine, culprit| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let category = mchn.mk_atom("stream").unwrap();
        let cell = mchn.existence_error(category, culprit, pi);
        Some(mchn.throw(cell))
    };
    let (_, mut stream) = match id {
        Some(id) => match mchn.streams.get_mut(&id) {
            Some(stream) => (id, stream.clone()),
            None => return existence_err(mchn, term),
        },
        None => return existence_err(mchn, term),
    };
    match stream.end_of_stream() {
        EndOfStream::Not => (),
        EndOfStream::At => {
            let _ = stream.next_byte();
            stream.set_end_of_stream(EndOfStream::Past);
            mchn.fail = true;
            return None;
        }
        EndOfStream::Past => match stream.eof_action() {
            EofAction::Error => {
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let op = mchn.mk_atom("input").unwrap();
                let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                let cell = mchn.permission_error(op, ty, term, pi);
                return Some(mchn.throw(cell));
            }
            EofAction::EofCode => {
                mchn.fail = true;
                return None;
            }
            EofAction::Reset => {
                // FIXME: Handle the `Err`or.
                let _ = stream.reset();
            }
        },
    }
    let cell0 = *mchn.store(a0);
    let ty = match cell0.tag() {
        cell::Ref => return instantiation_err(mchn),
        cell::Con => {
            let c0 = unsafe { con::from_raw(cell0.value()) };
            match c0.tag() {
                con::Atom => {
                    let atom = unsafe { con::atom::from_raw(c0.value()) };
                    match &*P(&*mchn, &atom) {
                        "byte" => Type::Byte,
                        "char" => Type::Char,
                        ty => {
                            log::debug!("get: {:?}", ty);
                            return fail(mchn);
                        }
                    }
                }
                _ => return fail(mchn),
            }
        }
        cell::Lis | cell::Str => return fail(mchn),
    };
    match ty {
        Type::Byte => {
            let b = stream.next_byte();
            match b {
                Some(Ok(b)) => {
                    stream.update_end_of_stream();
                    let int = mchn.mk_int(b as isize).unwrap();
                    let c = cell::con::from_int(int);
                    let cell = cell::from_con(c);
                    mchn.regs[3] = cell;
                    mchn.unify(addr::reg(2), addr::reg(3));
                }
                // TODO: Handle the error.
                Some(Err(e)) => panic!("get {:?}", e),
                None => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    mchn.fail = true;
                }
            }
        }
        Type::Char => {
            let c = match stream.kind() {
                #[cfg(all(
                    feature = "terminal",
                    not(any(target_arch = "wasm32", target_os = "android"))
                ))]
                stream::Kind::Stdin => {
                    let raw = &mut *stream.borrow_raw_mut();
                    let inner = match raw {
                        stream::raw::Stream::Stdin { inner, .. } => inner,
                        _ => unreachable!(),
                    };
                    if inner.buffer().is_empty()
                        && inner.get_ref().is_terminal()
                    {
                        if let Err(e) = terminal::enable_raw_mode() {
                            log::warn!("failed to enable raw mode: {:?}", e);
                            inner.next_char()
                        } else {
                            #[cfg(all(
                                feature = "interrupt",
                                not(target_arch = "wasm32")
                            ))]
                            let interruption_err =
                                |mchn: &mut Machine| -> Option<Pa> {
                                    let pi = match mchn.code_pi(mchn.p) {
                                        Some(pi) => pi,
                                        None => {
                                            let name =
                                                mchn.mk_atom(pi.0).unwrap();
                                            let arity =
                                                Arity::try_from(pi.1).unwrap();
                                            Pi::from((name, arity))
                                        }
                                    };
                                    let cell = mchn.interruption_error(pi);
                                    Some(mchn.throw(cell))
                                };
                            let c = loop {
                                let event = match event::read() {
                                    Ok(event) => event,
                                    Err(e) => {
                                        log::warn!("I/O error: {:?}", e);
                                        continue;
                                    }
                                };
                                let Event::Key(key) = event else { continue };
                                // let Ok(Event::Key(key)) = event::read() else {
                                //     continue;
                                // };
                                match key.code {
                                    KeyCode::Char(_)
                                    | KeyCode::Enter
                                    | KeyCode::Tab => (),
                                    _ => continue,
                                }
                                break match key {
                                    #[cfg(all(
                                        feature = "interrupt",
                                        not(target_arch = "wasm32")
                                    ))]
                                    KeyEvent {
                                        code: KeyCode::Char('c'),
                                        modifiers: KeyModifiers::CONTROL,
                                        ..
                                    } => return interruption_err(mchn),
                                    // {
                                    //     let pi = match mchn.code_pi(mchn.p) {
                                    //         Some(pi) => pi,
                                    //         None => {
                                    //             let name =
                                    //                 mchn.mk_atom(pi.0).unwrap();
                                    //             let arity =
                                    //                 Arity::try_from(pi.1)
                                    //                     .unwrap();
                                    //             Pi::from((name, arity))
                                    //         }
                                    //     };
                                    //     let cell = mchn.interruption_error(pi);
                                    //     return Some(mchn.throw(cell));
                                    // }
                                    KeyEvent {
                                        code: KeyCode::Char('d'),
                                        modifiers: KeyModifiers::CONTROL,
                                        ..
                                    } => None,
                                    KeyEvent {
                                        code,
                                        modifiers: KeyModifiers::NONE,
                                        ..
                                    } => match code {
                                        KeyCode::Enter => Some(Ok('\n')),
                                        KeyCode::Tab => Some(Ok('\t')),
                                        KeyCode::Char(c) => Some(Ok(c)),
                                        _ => continue,
                                    },
                                    KeyEvent {
                                        code,
                                        modifiers: KeyModifiers::SHIFT,
                                        ..
                                    } => match code {
                                        // KeyCode::Enter => Some(Ok('\n')),
                                        // KeyCode::Tab => Some(Ok('\t')),
                                        KeyCode::Char(c0) => {
                                            if c0.to_uppercase().count() == 1 {
                                                let c = c0
                                                    .to_uppercase()
                                                    .next()
                                                    .unwrap();
                                                Some(Ok(c))
                                            } else {
                                                continue;
                                            }
                                        }
                                        _ => continue,
                                    },
                                    _ => continue,
                                };
                            };
                            if let Err(e) = terminal::disable_raw_mode() {
                                log::error!(
                                    "failed to disable raw mode: {:?}",
                                    e
                                );
                            }
                            c
                        }
                    } else {
                        inner.next_char()
                    }
                }
                _ => stream.next_char(),
            };
            match c {
                Some(Ok(c)) => {
                    stream.update_end_of_stream();
                    let mut buffer = [0; 4];
                    let name =
                        mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
                    let c = cell::con::from_atom(name);
                    let cell = cell::from_con(c);
                    mchn.regs[3] = cell;
                    mchn.unify(addr::reg(2), addr::reg(3));
                }
                // TODO: Handle the error.
                Some(Err(e)) if e.kind() == io::ErrorKind::InvalidData => {
                    let pi = match mchn.code_pi(mchn.p) {
                        Some(pi) => pi,
                        None => {
                            let name = mchn.mk_atom(pi.0).unwrap();
                            let arity = Arity::try_from(pi.1).unwrap();
                            Pi::from((name, arity))
                        }
                    };
                    let flag = mchn.mk_atom("character").unwrap();
                    let cell = mchn.representation_error(flag, pi);
                    return Some(mchn.throw(cell));
                }
                Some(Err(e)) => panic!("{:?}", e),
                None => {
                    stream.set_end_of_stream(EndOfStream::Past);
                    mchn.fail = true;
                }
            }
        }
    }
    None
}

// pub(super) fn stream_file_name(mchn: &mut Machine) -> Result<(), Cell> {}
// pub(super) fn stream_modes(mchn: &mut Machine) -> Result<(), Cell> {}

pub(super) fn alias(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$stream_alias", 2);
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let cell = *mchn.store(a1);
    match cell.tag() {
        cell::Ref => {
            let (id, _) = {
                let mode = None;
                let ty = None;
                let alias = false;
                match stream_get(mchn, a0, mode, ty, alias, pi) {
                    Ok((id, stream)) => (id, stream),
                    Err(cell) => return Some(mchn.throw(cell)),
                }
            };
            match mchn.alias_stream.iter().find(|(_, _id)| **_id == id) {
                Some((alias, _)) => {
                    let alias = alias.clone();
                    let name = mchn.mk_atom(&*alias).unwrap();
                    let c = con::from_atom(name);
                    let cell = cell::from_con(c);
                    mchn.regs[2] = cell;
                    mchn.unify(addr::reg(1), addr::reg(2));
                }
                None => mchn.fail = true,
            }
        }
        cell::Con => {
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let atom = unsafe { con::atom::from_raw(c.value()) };
            let atom = match atom.get_tiny() {
                Some(atom) => atom,
                None => &**mchn.get_atom(&atom).unwrap(),
            };
            match mchn.alias_stream.get(atom).cloned() {
                Some(id) => {
                    let pi = {
                        let name = mchn.mk_atom("stream").unwrap();
                        let arity = Arity::try_from(1).unwrap();
                        let pi = Pi::from((name, arity));
                        cell::from_pi(pi)
                    };
                    let int = con::Int::try_from(id as isize).unwrap();
                    let c = con::from_int(int);
                    let id = cell::from_con(c);
                    let h = mchn.h;
                    let cell = cell::from_str(h + 1);
                    mchn.heap.extend_from_slice(&[cell, pi]);
                    mchn.h += 2;
                    mchn.heap.push(id);
                    mchn.h += 1;
                    mchn.regs[2] = cell;
                    mchn.unify(addr::reg(0), addr::reg(2));
                }
                None => mchn.fail = true,
            }
        }
        cell::Lis | cell::Str => unreachable!(),
    }
    None
}

pub(super) fn eos(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$stream_eos", 3);
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let (_, mut stream) = {
        let mode = None;
        let ty = None;
        let alias = false;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let update = {
        let cell = mchn.store(a1);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let atom = &**mchn.get_atom(&atom).unwrap();
        bool::from_str(atom).unwrap()
    };
    match (stream.kind(), stream.end_of_stream()) {
        (_, EndOfStream::At | EndOfStream::Past) => (),
        (stream::Kind::Stdin, EndOfStream::Not) => {
            if update {
                let eof = match stream.ty() {
                    stream::Type::Binary => stream.peek_byte().is_none(),
                    stream::Type::Text => stream.peek_char().is_none(),
                };
                if eof {
                    stream.set_end_of_stream(EndOfStream::At);
                }
            } else {
                stream.update_end_of_stream()
            }
        }
        (_, EndOfStream::Not) => stream.update_end_of_stream(),
    }
    let eos = match stream.end_of_stream() {
        EndOfStream::Not => "not",
        EndOfStream::At => "at",
        EndOfStream::Past => "past",
    };
    let name = mchn.mk_atom(eos).unwrap();
    let c = con::from_atom(name);
    let cell = cell::from_con(c);
    mchn.regs[3] = cell;
    mchn.unify(addr::reg(2), addr::reg(3));
    None
}

// pub(super) fn stream_eof_action(m: &mut Machine) -> Result<(), Cell> {}
// pub(super) fn stream_reposition(m: &mut Machine) -> Result<(), Cell> {}

pub(super) fn r#type(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$stream_type", 2);
    let a0 = mchn.deref(addr::reg(0));
    let (_, stream) = {
        let mode = None;
        let ty = None;
        let alias = false;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let ty = match stream.ty() {
        stream::Type::Binary => "binary",
        stream::Type::Text => "text",
    };
    let name = mchn.mk_atom(ty).unwrap();
    let c = con::from_atom(name);
    let cell = cell::from_con(c);
    mchn.regs[2] = cell;
    mchn.unify(addr::reg(1), addr::reg(2));
    None
}

pub(super) fn open_with_chars(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$open_with_chars", 7);
    let a0 = mchn.deref(addr::reg(0)); // Chars.
    let a1 = mchn.deref(addr::reg(1)); // Mode.
    let a2 = mchn.deref(addr::reg(2)); // Type.
    let a3 = mchn.deref(addr::reg(3)); // Reposition.
    let a4 = mchn.deref(addr::reg(4)); // EOF Action.
    let a5 = mchn.deref(addr::reg(5)); // Alias.
    let addrs_from = |a0: Addr| -> Vec<Addr> {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Con => {
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        addrs
    };
    let string: String = addrs_from(a0)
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
    let (mut read, mut truncate, mut append) = (false, false, false);
    {
        addrs_from(a1).into_iter().for_each(|a| {
            let cell = *mchn.store(a);
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let atom = unsafe { con::atom::from_raw(c.value()) };
            let text = match atom.get_tiny() {
                Some(atom) => atom,
                None => &**mchn.get_atom(&atom).unwrap(),
            };
            match text {
                "read" => read = true,
                "truncate" => truncate = true,
                "append" => append = true,
                _ => unreachable!(),
            }
        });
    }
    assert!(
        read || truncate || append,
        "Attempt to create a stream without a mode"
    );
    let ty = {
        let cell = *mchn.store(a2);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        match text {
            "text" => stream::Type::Text,
            "binary" => stream::Type::Binary,
            _ => unreachable!(),
        }
    };
    let reposition = {
        let cell = *mchn.store(a3);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    let eof_action = {
        let cell = *mchn.store(a4);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        match text {
            "error" => EofAction::Error,
            "eof_code" => EofAction::EofCode,
            "reset" => EofAction::Reset,
            _ => unreachable!(),
        }
    };
    let alias = 'alias: {
        let cell = *mchn.store(a4);
        if cell.tag() == cell::Ref {
            break 'alias None;
        }
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        Some(Box::from(text))
    };
    let permission_err = |mchn: &mut Machine, culprit| -> Cell {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let op = mchn.mk_atom("open").unwrap();
        let ty = mchn.mk_atom("source_sink").unwrap();
        mchn.permission_error(op, ty, culprit, pi)
    };
    match alias {
        Some(alias) if mchn.alias_stream.contains_key(&*alias) => {
            let h = mchn.h;
            let cell = cell::from_str(h + 1);
            let pi = {
                let name = mchn.mk_atom("alias").unwrap();
                let arity = Arity::try_from(1).unwrap();
                Pi::from((name, arity))
            };
            mchn.heap.extend_from_slice(&[cell, cell::from_pi(pi)]);
            mchn.h += 2;
            let alias = *mchn.store(a5);
            mchn.heap.push(alias);
            mchn.h += 1;
            let cell = permission_err(mchn, cell);
            return Some(mchn.throw(cell));
        }
        _ => (),
    }
    let stream = Stream::options()
        .read(read)
        .truncate(truncate)
        .append(append)
        .ty(ty)
        .reposition(reposition)
        .eof_action(eof_action)
        .open_with_bytes(string);
    let mut id = 0;
    while id < usize::MAX {
        if mchn.streams.get(&id).is_none() {
            mchn.streams.insert(id, stream);
            break;
        }
        id += 1;
    }
    assert!(id < usize::MAX);
    if let Some(alias) = alias {
        mchn.alias_stream.insert(prolog::Atom::from(&*alias), id);
    }
    let pi = {
        let name = mchn.mk_atom("stream").unwrap();
        let arity = Arity::try_from(1).unwrap();
        let pi = Pi::from((name, arity));
        cell::from_pi(pi)
    };
    let int = con::Int::try_from(id as isize).unwrap();
    let c = con::from_int(int);
    let id = cell::from_con(c);
    let h = mchn.h;
    let cell = cell::from_str(h + 1);
    mchn.heap.extend_from_slice(&[cell, pi]);
    mchn.h += 2;
    mchn.heap.push(id);
    mchn.h += 1;
    mchn.regs[7] = cell;
    mchn.unify(addr::reg(6), addr::reg(7));
    None
}

pub(super) fn from_file(mchn: &mut Machine) -> Option<Pa> {
    use std::io;

    let pi = ("$stream_from_file", 7);
    let a0 = mchn.deref(addr::reg(0)); // Path.
    let a1 = mchn.deref(addr::reg(1)); // Mode.
    let a2 = mchn.deref(addr::reg(2)); // Type.
    let a3 = mchn.deref(addr::reg(3)); // Reposition.
    let a4 = mchn.deref(addr::reg(4)); // EOF Action.
    let a5 = mchn.deref(addr::reg(5)); // Alias.
    let addrs_from = |a0: Addr| -> Vec<Addr> {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Con => {
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        addrs
    };
    let path: String = addrs_from(a0)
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
    let (mut read, mut truncate, mut append) = (false, false, false);
    {
        addrs_from(a1).into_iter().for_each(|a| {
            let cell = *mchn.store(a);
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let atom = unsafe { con::atom::from_raw(c.value()) };
            let text = match atom.get_tiny() {
                Some(atom) => atom,
                None => &**mchn.get_atom(&atom).unwrap(),
            };
            match text {
                "read" => read = true,
                "truncate" => truncate = true,
                "append" => append = true,
                _ => unreachable!(),
            }
        });
    }
    assert!(
        read || truncate || append,
        "Attempt to create a stream without a mode"
    );
    let ty = {
        let cell = *mchn.store(a2);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        match text {
            "text" => stream::Type::Text,
            "binary" => stream::Type::Binary,
            _ => unreachable!(),
        }
    };
    let reposition = {
        let cell = *mchn.store(a3);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    let eof_action = {
        let cell = *mchn.store(a4);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        match text {
            "error" => EofAction::Error,
            "eof_code" => EofAction::EofCode,
            "reset" => EofAction::Reset,
            _ => unreachable!(),
        }
    };
    let alias = 'alias: {
        let cell = *mchn.store(a5);
        if cell.tag() == cell::Ref {
            break 'alias None;
        }
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        Some(Box::from(text))
    };
    let permission_err = |mchn: &mut Machine, culprit| -> Cell {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let op = mchn.mk_atom("open").unwrap();
        let ty = mchn.mk_atom("source_sink").unwrap();
        mchn.permission_error(op, ty, culprit, pi)
    };
    match alias {
        Some(alias) if mchn.alias_stream.contains_key(&*alias) => {
            let h = mchn.h;
            let cell = cell::from_str(h + 1);
            let pi = {
                let name = mchn.mk_atom("alias").unwrap();
                let arity = Arity::try_from(1).unwrap();
                Pi::from((name, arity))
            };
            mchn.heap.extend_from_slice(&[cell, cell::from_pi(pi)]);
            mchn.h += 2;
            let alias = *mchn.store(a5);
            mchn.heap.push(alias);
            mchn.h += 1;
            let cell = permission_err(mchn, cell);
            return Some(mchn.throw(cell));
        }
        _ => (),
    }
    let stream = match Stream::options()
        .read(read)
        .truncate(truncate)
        .append(append)
        .ty(ty)
        .reposition(reposition)
        .eof_action(eof_action)
        .open_file(&*path)
    {
        Ok(stream) => stream,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom(pi.0).unwrap();
                    let arity = Arity::try_from(pi.1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let category = mchn.mk_atom("source_sink").unwrap();
            let path = *mchn.store(a0);
            let cell = mchn.existence_error(category, path, pi);
            return Some(mchn.throw(cell));
        }
        Err(e) if e.kind() == io::ErrorKind::PermissionDenied => {
            let path = *mchn.store(a0);
            let cell = permission_err(mchn, path);
            return Some(mchn.throw(cell));
        }
        Err(e) if e.kind() == io::ErrorKind::Other => {
            panic!("Other: {:?}", e)
        }
        Err(e) => panic!("Unknown error: {:?}, {:?}", e, e.to_string()),
    };
    let mut id = 0;
    while id < usize::MAX {
        if mchn.streams.get(&id).is_none() {
            mchn.streams.insert(id, stream);
            break;
        }
        id += 1;
    }
    assert!(id < usize::MAX);
    if let Some(alias) = alias {
        mchn.alias_stream.insert(prolog::Atom::from(&*alias), id);
    }
    let pi = {
        let name = mchn.mk_atom("stream").unwrap();
        let arity = Arity::try_from(1).unwrap();
        let pi = Pi::from((name, arity));
        cell::from_pi(pi)
    };
    let int = con::Int::try_from(id as isize).unwrap();
    let c = con::from_int(int);
    let id = cell::from_con(c);
    let h = mchn.h;
    let cell = cell::from_str(h + 1);
    mchn.heap.extend_from_slice(&[cell, pi]);
    mchn.h += 2;
    mchn.heap.push(id);
    mchn.h += 1;
    mchn.regs[7] = cell;
    mchn.unify(addr::reg(6), addr::reg(7));
    None
}

pub(super) fn close(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$stream_close", 2);
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let (stream_id, mut stream) = {
        let mode = None;
        let ty = None;
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let force = {
        let cell = *mchn.store(a1);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    match stream.close() {
        Err(e) if !force => {
            use crate::debug::P;

            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom(pi.0).unwrap();
                    let arity = Arity::try_from(pi.1).unwrap();
                    Pi::from((name, arity))
                }
            };
            log::warn!("{:?} error: {:?}", P(&*mchn, pi), e);
            // TODO: Finish this by emitting an error.
            None
        }
        _ => {
            // stdin, stdout, stderr cannot be removed.
            if stream_id > 2 {
                let _ = mchn.streams.remove(&stream_id);
            }
            for (alias, id) in
                [("user_input", 0), ("user_output", 1), ("user_error", 2)]
            {
                match mchn.alias_stream.get_mut(alias) {
                    Some(_id) if *_id == stream_id => *_id = id,
                    _ => (),
                }
            }
            let aliases: Vec<_> = mchn
                .alias_stream
                .iter()
                .filter(|&(_, &id)| id == stream_id)
                .map(|(alias, _)| alias.clone())
                .collect();
            for alias in aliases {
                let _ = mchn.alias_stream.remove(&alias);
            }
            None
        }
    }
}

pub(super) fn peek_byte(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$peek_byte", 2);
    let a0 = mchn.deref(addr::reg(0));
    let (_, mut stream) = {
        let mode = Some(Mode::Read);
        let ty = Some(stream::Type::Binary);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let eos = stream.end_of_stream();
    let pos = stream.position();
    match stream.end_of_stream() {
        EndOfStream::Not => (),
        EndOfStream::At => {
            mchn.fail = true;
            return None;
        }
        EndOfStream::Past => match stream.eof_action() {
            EofAction::Error => {
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let op = mchn.mk_atom("input").unwrap();
                let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                let term = *mchn.store(a0);
                let cell = mchn.permission_error(op, ty, term, pi);
                return Some(mchn.throw(cell));
            }
            EofAction::EofCode => {
                mchn.fail = true;
                return None;
            }
            EofAction::Reset => {
                // FIXME: Handle the `Err`or.
                let _ = stream.set_position(0);
            }
        },
    }
    match stream.peek_byte() {
        Some(Ok(b)) => {
            let int = mchn.mk_int(b as isize).unwrap();
            let c = cell::con::from_int(int);
            let cell = cell::from_con(c);
            mchn.regs[2] = cell;
            mchn.unify(addr::reg(1), addr::reg(2));
        }
        Some(Err(e)) => panic!("peek_byte: {:?}", e),
        None => {
            // Not clear.
            match (eos, stream.kind()) {
                (EndOfStream::Not, stream::Kind::Stdin) => {
                    stream.set_end_of_stream(EndOfStream::At);
                }
                _ => (),
            }
            mchn.fail = true;
        }
    }
    match (eos, pos) {
        (EndOfStream::Past, Some(pos)) => {
            // FIXME: Handle the `Err`or.
            let _ = stream.set_position(pos);
        }
        _ => (),
    }
    None
}

pub(super) fn peek_char(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$peek_char", 2);
    let a0 = mchn.deref(addr::reg(0));
    let (_, mut stream) = {
        let mode = Some(Mode::Read);
        let ty = Some(stream::Type::Text);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let eos = stream.end_of_stream();
    let pos = stream.position();
    match stream.end_of_stream() {
        EndOfStream::Not => (),
        EndOfStream::At => {
            mchn.fail = true;
            return None;
        }
        EndOfStream::Past => match stream.eof_action() {
            EofAction::Error => {
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let op = mchn.mk_atom("input").unwrap();
                let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                let term = *mchn.store(a0);
                let cell = mchn.permission_error(op, ty, term, pi);
                return Some(mchn.throw(cell));
            }
            EofAction::EofCode => {
                mchn.fail = true;
                return None;
            }
            EofAction::Reset => {
                // FIXME: Handle the `Err`or.
                let _ = stream.set_position(0);
            }
        },
    }
    match stream.peek_char() {
        Some(Ok(c)) => {
            let mut buffer = [0; 4];
            let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
            let c = cell::con::from_atom(name);
            let cell = cell::from_con(c);
            mchn.regs[2] = cell;
            mchn.unify(addr::reg(1), addr::reg(2));
        }
        Some(Err(e)) => panic!("peek_char: {:?}", e),
        None => {
            // Not clear.
            match (eos, stream.kind()) {
                (EndOfStream::Not, stream::Kind::Stdin) => {
                    stream.set_end_of_stream(EndOfStream::At);
                }
                _ => (),
            }
            mchn.fail = true;
        }
    }
    match (eos, pos) {
        (EndOfStream::Past, Some(pos)) => {
            // FIXME: Handle the `Err`or.
            let _ = stream.set_position(pos);
        }
        _ => (),
    }
    None
}

pub(super) fn get_byte(mchn: &mut Machine) -> Option<Pa> {
    let pi = ("$get_byte", 2);
    let a0 = mchn.deref(addr::reg(0));
    let (_, mut stream) = {
        let mode = Some(Mode::Read);
        let ty = Some(stream::Type::Binary);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    match stream.end_of_stream() {
        EndOfStream::Not => (),
        EndOfStream::At => {
            let _ = stream.next_byte();
            stream.set_end_of_stream(EndOfStream::Past);
            mchn.fail = true;
            return None;
        }
        EndOfStream::Past => match stream.eof_action() {
            EofAction::Error => {
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let op = mchn.mk_atom("input").unwrap();
                let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                let term = *mchn.store(a0);
                let cell = mchn.permission_error(op, ty, term, pi);
                return Some(mchn.throw(cell));
            }
            EofAction::EofCode => {
                mchn.fail = true;
                return None;
            }
            EofAction::Reset => {
                // FIXME: Handle the `Err`or.
                let _ = stream.reset();
            }
        },
    }
    let b = stream.next_byte();
    match b {
        Some(Ok(b)) => {
            stream.update_end_of_stream();
            let int = mchn.mk_int(b as isize).unwrap();
            let c = cell::con::from_int(int);
            let cell = cell::from_con(c);
            mchn.regs[2] = cell;
            mchn.unify(addr::reg(1), addr::reg(2));
        }
        // TODO: Handle the error.
        Some(Err(e)) => panic!("{:?}", e),
        None => {
            stream.set_end_of_stream(EndOfStream::Past);
            mchn.fail = true;
        }
    }
    None
}

pub(super) fn get_bytes(mchn: &mut Machine) -> Option<Pa> {
    use std::io::Read;

    let pi = ("$get_bytes", 4);
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2)); // Bs0
    let a3 = mchn.deref(addr::reg(3)); // Bs
    let (_, mut stream) = {
        let mode = Some(Mode::Read);
        let ty = Some(stream::Type::Binary);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let cell = *mchn.store(a1);
    let max = match cell.tag() {
        cell::Ref => None,
        cell::Con => {
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Int => {
                    let int = unsafe { con::int::from_raw(c.value()) };
                    match int.get_tiny() {
                        Some(int) => {
                            if int >= 0 {
                                Some(int as usize)
                            } else {
                                None
                            }
                        }
                        None => {
                            let int = mchn.get_int(&int).unwrap();
                            int.to_usize()
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
        _ => unreachable!(),
    };
    if let Some(0) = max {
        mchn.unify(a2, a3);
        return None;
    }
    match stream.end_of_stream() {
        EndOfStream::Not => (),
        EndOfStream::At => {
            let _ = stream.next_byte();
            stream.set_end_of_stream(EndOfStream::Past);
            mchn.unify(a2, a3);
            return None;
        }
        EndOfStream::Past => match stream.eof_action() {
            EofAction::Error => {
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let op = mchn.mk_atom("input").unwrap();
                let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                let term = *mchn.store(a0);
                let cell = mchn.permission_error(op, ty, term, pi);
                return Some(mchn.throw(cell));
            }
            EofAction::EofCode => {
                mchn.unify(a2, a3);
                return None;
            }
            EofAction::Reset => {
                // FIXME: Handle the `Err`or.
                let _ = stream.reset();
            }
        },
    }
    let mut bytes = Vec::new();
    if let Some(max) = max {
        let len = (&mut stream).take(max as _).read_to_end(&mut bytes).unwrap()
            as usize;
        if len >= max {
            stream.update_end_of_stream();
        } else {
            stream.set_end_of_stream(EndOfStream::Past);
        }
    } else {
        stream.read_to_end(&mut bytes).unwrap();
        stream.set_end_of_stream(EndOfStream::Past);
    }
    let cell = *mchn.store(a3);
    let mut list = match cell.tag() {
        cell::Ref if !bytes.is_empty() => {
            let a = unsafe { addr::from_raw(cell.value()) };
            match a.tag() {
                addr::Stack => {
                    let h = mchn.h;
                    let a = addr::heap(h);
                    let cell = cell::from_ref(a);
                    mchn.heap.push(cell);
                    mchn.h += 1;
                    mchn.bind(a3, a);
                    cell
                }
                _ => cell,
            }
        }
        _ => cell,
    };
    for b in bytes.into_iter().rev() {
        let h = mchn.h;
        let int = con::Int::try_from(b as isize).unwrap();
        let c = con::from_int(int);
        let cell = cell::from_con(c);
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[4] = list;
    mchn.unify(a2, addr::reg(4));
    None
}

pub(super) fn get_char(mchn: &mut Machine) -> Option<Pa> {
    // #[cfg(all(
    //     feature = "terminal",
    //     not(any(target_arch = "wasm32", target_os = "android"))
    // ))]
    // use core::io::IsTerminal;

    let pi = ("$get_char", 2);
    let a0 = mchn.deref(addr::reg(0));
    let (_, mut stream) = {
        let mode = Some(Mode::Read);
        let ty = Some(stream::Type::Text);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    // Loop because of `Stdin` and TTY.
    loop {
        match stream.end_of_stream() {
            EndOfStream::Not => break,
            EndOfStream::At => {
                let _ = stream.next_char();
                stream.set_end_of_stream(EndOfStream::Past);
                mchn.fail = true;
                return None;
            }
            EndOfStream::Past => match stream.eof_action() {
                EofAction::Error => {
                    let pi = match mchn.code_pi(mchn.p) {
                        Some(pi) => pi,
                        None => {
                            let name = mchn.mk_atom(pi.0).unwrap();
                            let arity = Arity::try_from(pi.1).unwrap();
                            Pi::from((name, arity))
                        }
                    };
                    let op = mchn.mk_atom("input").unwrap();
                    let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                    let term = *mchn.store(a0);
                    let cell = mchn.permission_error(op, ty, term, pi);
                    return Some(mchn.throw(cell));
                }
                EofAction::EofCode => {
                    mchn.fail = true;
                    return None;
                }
                EofAction::Reset => {
                    // FIXME: Handle the `Err`or.
                    let _ = stream.reset();
                }
            },
        }
    }
    let c = match stream.kind() {
        #[cfg(all(
            feature = "terminal",
            not(any(target_arch = "wasm32", target_os = "android"))
        ))]
        stream::Kind::Stdin => {
            let raw = &mut *stream.borrow_raw_mut();
            let inner = match raw {
                stream::raw::Stream::Stdin { inner, .. } => inner,
                _ => unreachable!(),
            };
            if inner.buffer().is_empty() && inner.get_ref().is_terminal() {
                if terminal::enable_raw_mode().is_ok() {
                    let key;
                    loop {
                        let key_ = event::read();
                        if let Ok(Event::Key(key_)) = key_ {
                            match key_.code {
                                KeyCode::Char(_)
                                | KeyCode::Enter
                                | KeyCode::Tab => {
                                    key = key_;
                                    break;
                                }
                                _ => (),
                            }
                        }
                    }
                    if let Err(e) = terminal::disable_raw_mode() {
                        panic!("failed to disable raw mode: {:?}", e);
                    }
                    match key {
                        KeyEvent {
                            code: KeyCode::Char('c'),
                            modifiers: KeyModifiers::CONTROL,
                            ..
                        } => {
                            #[cfg(all(
                                feature = "interrupt",
                                not(target_arch = "wasm32")
                            ))]
                            {
                                let pi = match mchn.code_pi(mchn.p) {
                                    Some(pi) => pi,
                                    None => {
                                        let name = mchn.mk_atom(pi.0).unwrap();
                                        let arity =
                                            Arity::try_from(pi.1).unwrap();
                                        Pi::from((name, arity))
                                    }
                                };
                                let cell = mchn.interruption_error(pi);
                                return Some(mchn.throw(cell));
                            }
                            #[cfg(any(
                                not(feature = "interrupt"),
                                target_arch = "wasm32"
                            ))]
                            Some(Ok('c')) // Ignore.
                        }
                        KeyEvent {
                            code: KeyCode::Char('d'),
                            modifiers: KeyModifiers::CONTROL,
                            ..
                        } => None,
                        KeyEvent { code, .. } => match code {
                            KeyCode::Enter => Some(Ok('\n')),
                            KeyCode::Tab => Some(Ok('\t')),
                            KeyCode::Char(c) => Some(Ok(c)),
                            _ => unreachable!(),
                        },
                    }
                } else {
                    log::warn!("failed to enable raw mode");
                    inner.next_char()
                }
            } else {
                inner.next_char()
            }
        }
        _ => stream.next_char(),
    };
    match c {
        Some(Ok(c)) => {
            stream.update_end_of_stream();
            let mut buffer = [0; 4];
            let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
            let c = cell::con::from_atom(name);
            let cell = cell::from_con(c);
            mchn.regs[2] = cell;
            mchn.unify(addr::reg(1), addr::reg(2));
        }
        // TODO: Handle the error.
        Some(Err(e)) => panic!("{:?}", e),
        None => {
            stream.set_end_of_stream(EndOfStream::Past);
            mchn.fail = true;
        }
    }
    None
}

pub(super) fn get_chars(mchn: &mut Machine) -> Option<Pa> {
    use std::io::{self, Read};

    let pi = ("$get_chars", 4);
    let representation_err = |mchn: &mut Machine, flag: &str| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let flag = mchn.mk_atom(flag).unwrap();
        let cell = mchn.representation_error(flag, pi);
        Some(mchn.throw(cell))
    };

    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let a2 = mchn.deref(addr::reg(2)); // Cs0
    let a3 = mchn.deref(addr::reg(3)); // Cs
    let (_, mut stream) = {
        let mode = Some(Mode::Read);
        let ty = Some(stream::Type::Text);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let cell = *mchn.store(a1);
    let max = match cell.tag() {
        cell::Ref => None,
        cell::Con => {
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Int => {
                    let int = unsafe { con::int::from_raw(c.value()) };
                    match int.get_tiny() {
                        Some(int) => {
                            if int >= 0 {
                                Some(int as usize)
                            } else {
                                None
                            }
                        }
                        None => {
                            let int = mchn.get_int(&int).unwrap();
                            int.to_usize()
                        }
                    }
                }
                _ => unreachable!(),
            }
        }
        _ => unreachable!(),
    };
    if let Some(0) = max {
        mchn.unify(a2, a3);
        return None;
    }
    match stream.end_of_stream() {
        EndOfStream::Not => (),
        EndOfStream::At => {
            let _ = stream.next_char();
            stream.set_end_of_stream(EndOfStream::Past);
            mchn.unify(a2, a3);
            return None;
        }
        EndOfStream::Past => match stream.eof_action() {
            EofAction::Error => {
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let op = mchn.mk_atom("input").unwrap();
                let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                let term = *mchn.store(a0);
                let cell = mchn.permission_error(op, ty, term, pi);
                return Some(mchn.throw(cell));
            }
            EofAction::EofCode => {
                mchn.unify(a2, a3);
                return None;
            }
            EofAction::Reset => {
                // FIXME: Handle the `Err`or.
                let _ = stream.reset();
            }
        },
    }
    let mut string = String::new();
    if let Some(max) = max {
        let mut len = 0;
        while len < max {
            match stream.next_char() {
                Some(Ok(c)) => string.push(c),
                Some(Err(e)) if e.kind() == io::ErrorKind::InvalidData => {
                    return representation_err(mchn, "character");
                }
                Some(Err(e)) => panic!("get_chars: {:?}", e),
                None => break,
            }
            len += 1;
        }
        // let len = (&mut stream)
        //     .take(max as _)
        //     .read_to_string(&mut string)
        //     .unwrap() as usize;
        if len >= max {
            stream.update_end_of_stream();
        } else {
            stream.set_end_of_stream(EndOfStream::Past);
        }
    } else {
        match stream.read_to_string(&mut string) {
            Ok(_) => (),
            Err(e) if e.kind() == io::ErrorKind::InvalidData => {
                return representation_err(mchn, "character");
            }
            Err(e) => panic!("get_chars: {:?}", e),
        }
        stream.set_end_of_stream(EndOfStream::Past);
    }
    let cell = *mchn.store(a3);
    let mut list = match cell.tag() {
        cell::Ref if !string.is_empty() => {
            let a = unsafe { addr::from_raw(cell.value()) };
            match a.tag() {
                addr::Stack => {
                    let h = mchn.h;
                    let a = addr::heap(h);
                    let cell = cell::from_ref(a);
                    mchn.heap.push(cell);
                    mchn.h += 1;
                    mchn.bind(a3, a);
                    cell
                }
                _ => cell,
            }
        }
        _ => cell,
    };
    let mut buffer = [0; 4];
    for c in string.chars().rev() {
        let h = mchn.h;
        let name = mchn.mk_atom(&*c.encode_utf8(&mut buffer)).unwrap();
        let c = cell::con::from_atom(name);
        let cell = cell::from_con(c);
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[4] = list;
    mchn.unify(a2, addr::reg(4));
    None
}

pub(super) fn read_term(mchn: &mut Machine) -> Option<Pa> {
    // use prolog::{Constant, Term};

    let pi = ("$stream_read", 5);
    let syntax_err = |mchn: &mut Machine, reason: &str| -> Option<Pa> {
        let reason = mchn.mk_atom(reason).unwrap();
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom(pi.0).unwrap();
                let arity = Arity::try_from(pi.1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.syntax_error(reason, pi);
        Some(mchn.throw(cell))
    };
    let a0 = mchn.deref(addr::reg(0));
    let (_, mut stream) = {
        let mode = Some(Mode::Read);
        let ty = Some(stream::Type::Text);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    match stream.end_of_stream() {
        EndOfStream::Not => (),
        EndOfStream::At => {
            let _ = stream.next_char();
            stream.set_end_of_stream(EndOfStream::Past);
            mchn.fail = true;
            return None;
        }
        EndOfStream::Past => match stream.eof_action() {
            EofAction::Error => {
                let pi = match mchn.code_pi(mchn.p) {
                    Some(pi) => pi,
                    None => {
                        let name = mchn.mk_atom(pi.0).unwrap();
                        let arity = Arity::try_from(pi.1).unwrap();
                        Pi::from((name, arity))
                    }
                };
                let op = mchn.mk_atom("input").unwrap();
                let ty = mchn.mk_atom("past_end_of_stream").unwrap();
                let term = *mchn.store(a0);
                let cell = mchn.permission_error(op, ty, term, pi);
                return Some(mchn.throw(cell));
            }
            EofAction::EofCode => {
                stream.set_end_of_stream(EndOfStream::Past);
                mchn.fail = true;
                return None;
            }
            EofAction::Reset => {
                // FIXME: Handle the `Err`or.
                let _ = stream.reset();
            }
        },
    }
    let term = {
        use std::io;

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
                        Some(Err(e))
                            if e.kind() == io::ErrorKind::InvalidData =>
                        {
                            let pi = match mchn.code_pi(mchn.p) {
                                Some(pi) => pi,
                                None => {
                                    let name = mchn.mk_atom(pi.0).unwrap();
                                    let arity = Arity::try_from(pi.1).unwrap();
                                    Pi::from((name, arity))
                                }
                            };
                            let flag = mchn.mk_atom("character").unwrap();
                            let cell = mchn.representation_error(flag, pi);
                            return Some(mchn.throw(cell));
                        }
                        Some(Err(e)) => {
                            stream.update_end_of_stream();
                            return syntax_err(mchn, &*e.to_string());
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
                            return syntax_err(mchn, &*e.to_string());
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
                            // stream.set_end_of_stream(EndOfStream::Past);
                            mchn.fail = true;
                            return None;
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
                return syntax_err(mchn, &*e.to_string());
            }
            for token in tokens.iter() {
                match token {
                    Token::Float(n) => match n.to_f64().unwrap() {
                        f if f.is_subnormal() => {
                            return syntax_err(mchn, "float_underflow");
                        }
                        f if f.is_infinite() => {
                            return syntax_err(mchn, "float_overflow");
                        }
                        f if f.is_finite() => (),
                        _ => unreachable!(),
                    },
                    _ => (),
                }
            }
            let mut parser = Parser::new(&mchn.ops, mchn.flags.double_quotes);
            let (result, tokens) = parser.read_term(tokens);
            stream.update_end_of_stream();
            match result {
                Ok(term) => break term,
                Err(e) => {
                    log::debug!("tokens: {:?}", tokens);
                    return syntax_err(mchn, &*e.to_string());
                }
            }
        }
    };
    // let term = match prolog::read_term(
    //     &mut stream,
    //     &mchn.ops,
    //     mchn.flags.double_quotes,
    // ) {
    //     Ok(Some(term)) => {
    //         stream.update_end_of_stream();
    //         term
    //     }
    //     Ok(None) => {
    //         stream.set_end_of_stream(EndOfStream::Past);
    //         mchn.fail = true;
    //         return None;
    //     }
    //     Err(e) => {
    //         use prolog::lexer;

    //         if let prolog::Error::Lexer(lexer::Error::UnexpectedEof) = e {
    //             stream.set_end_of_stream(EndOfStream::Past);
    //         } else {
    //             stream.update_end_of_stream();
    //         }
    //         let reason = mchn.mk_atom(&*e.to_string()).unwrap();
    //         let cell = mchn.syntax_error(reason, pi);
    //         return Some(mchn.throw(cell));
    //     }
    // };
    let (cell, vs, vs0, vns) = match mchn.term_to_heap(term) {
        Ok(result) => result,
        Err(cell) => {
            // let cell = mchn.syntax_error(reason, pi);
            return Some(mchn.throw(cell));
        }
    };
    let nil = {
        let name = cell::con::Atom::try_from("[]").unwrap();
        let c = cell::con::from_atom(name);
        cell::from_con(c)
    };
    let mut list = nil;
    for &var in vs.iter().rev() {
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[var, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[5] = list;
    mchn.unify(addr::reg(1), addr::reg(5));
    if mchn.fail {
        return None;
    }
    let mut cells = Vec::with_capacity(vns.len());
    let equal = {
        let name = cell::con::Atom::try_from("=").unwrap();
        let arity = Arity::try_from(2).unwrap();
        cell::from_pi(Pi::from((name, arity)))
    };
    for v in vs.iter().rev() {
        let (name, var) = match vns.iter().find(|(_, v0)| *v0 == v) {
            Some((name, var)) => (&**name, *var),
            None => continue,
        };
        let name = {
            let name = mchn.mk_atom(name).unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        let h = mchn.h;
        let cell = cell::from_str(h + 1);
        mchn.heap.extend_from_slice(&[cell, equal]);
        mchn.h += 2;
        mchn.heap.extend_from_slice(&[name, var]);
        mchn.h += 2; // Arity.
        cells.push(cell);
    }
    let mut list = nil;
    for cell in cells {
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[5] = list;
    mchn.unify(addr::reg(2), addr::reg(5));
    if mchn.fail {
        return None;
    }
    let singles: Vec<_> = vns.iter().filter(|&(_, v)| vs0[v] <= 1).collect();
    let mut cells = Vec::with_capacity(singles.len());
    for v in vs.iter().rev() {
        let (name, var) = match singles.iter().find(|(_, v0)| *v0 == v) {
            Some((name, var)) => (&***name, (*var).clone()),
            None => continue,
        };
        let name = {
            let name = mchn.mk_atom(name).unwrap();
            let c = cell::con::from_atom(name);
            cell::from_con(c)
        };
        let h = mchn.h;
        let cell = cell::from_str(h + 1);
        mchn.heap.extend_from_slice(&[cell, equal]);
        mchn.h += 2;
        mchn.heap.extend_from_slice(&[name, var]);
        mchn.h += 2; // Arity.
        cells.push(cell);
    }
    let mut list = nil;
    for cell in cells {
        let h = mchn.h;
        mchn.heap.extend_from_slice(&[cell, list]);
        mchn.h += 2;
        list = cell::from_lis(h);
    }
    mchn.regs[5] = list;
    mchn.unify(addr::reg(3), addr::reg(5));
    if mchn.fail {
        return None;
    }
    mchn.regs[5] = cell;
    mchn.unify(addr::reg(4), addr::reg(5));
    None
}

pub(super) fn put_byte(mchn: &mut Machine) -> Option<Pa> {
    use std::io::Write;

    let pi = ("$put_byte", 2);
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let (_, mut stream) = {
        let mode = Some(Mode::Write);
        let ty = Some(stream::Type::Binary);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let cell = *mchn.store(a1);
    assert_eq!(cell.tag(), cell::Con);
    let c = unsafe { con::from_raw(cell.value()) };
    assert_eq!(c.tag(), con::Int);
    let int = unsafe { con::int::from_raw(c.value()) };
    let b = u8::try_from(int.get_tiny().unwrap()).unwrap();
    // TODO: Handle error.
    let _ = stream.write_all(&[b]);
    if stream.end_of_stream() != EndOfStream::At {
        stream.update_end_of_stream();
    }
    None
}

pub(super) fn put_bytes(mchn: &mut Machine) -> Option<Pa> {
    use std::io::Write;

    let pi = ("$put_bytes", 2);
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let (_, mut stream) = {
        let mode = Some(Mode::Write);
        let ty = Some(stream::Type::Binary);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let bytes = {
        let mut bytes = Vec::new();
        let mut a = a1;
        loop {
            let cell = *mchn.store(a);
            match cell.tag() {
                cell::Con => {
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    a = mchn.deref(addr::heap(i));
                    {
                        let cell = *mchn.store(a);
                        assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Int);
                        let int = unsafe { con::int::from_raw(c.value()) };
                        let b = u8::try_from(int.get_tiny().unwrap()).unwrap();
                        bytes.push(b);
                    }
                    a = mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        bytes
    };
    // TODO: Handle error.
    let _ = stream.write_all(&bytes[..]);
    if stream.end_of_stream() != EndOfStream::At {
        stream.update_end_of_stream();
    }
    None
}

pub(super) fn put_char(mchn: &mut Machine) -> Option<Pa> {
    use std::io::Write;

    let pi = ("$put_char", 2);
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let (_, mut stream) = {
        let mode = Some(Mode::Write);
        let ty = Some(stream::Type::Text);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let cell = *mchn.store(a1);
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
    let mut buffer = [0; 4];
    let buffer = c.encode_utf8(&mut buffer);
    // TODO: Handle error.
    let _ = stream.write_all(buffer.as_bytes());
    if stream.end_of_stream() != EndOfStream::At {
        stream.update_end_of_stream();
    }
    None
}

pub(super) fn put_chars(mchn: &mut Machine) -> Option<Pa> {
    use std::io::Write;

    let pi = ("$put_chars", 2);
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let (_, mut stream) = {
        let mode = Some(Mode::Write);
        let ty = Some(stream::Type::Text);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let string = {
        let mut string = String::new();
        let mut a = a1;
        loop {
            let cell = *mchn.store(a);
            match cell.tag() {
                cell::Con => {
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    a = mchn.deref(addr::heap(i));
                    {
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
                        string.push(c);
                    }
                    a = mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        string
    };
    // TODO: Handle error.
    let _ = stream.write_all(&string.as_bytes());
    if stream.end_of_stream() != EndOfStream::At {
        stream.update_end_of_stream();
    }
    None
}

pub(super) fn flush(mchn: &mut Machine) -> Option<Pa> {
    use std::io::Write;

    let pi = ("$stream_flush", 2);
    let a0 = mchn.deref(addr::reg(0));
    let (_, mut stream) = {
        let mode = Some(Mode::Write);
        let ty = None;
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let _ = stream.flush();
    None
}

pub(super) fn write_atomic(mchn: &mut Machine) -> Option<Pa> {
    use std::io::Write;

    let pi = ("$write_atomic", 2);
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
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1));
    let (_, mut stream) = {
        let mode = Some(Mode::Write);
        let ty = None;
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    let cell = *mchn.store(a1);
    match cell.tag() {
        cell::Ref => return instantiation_err(mchn),
        cell::Con => {
            let c = unsafe { con::from_raw(cell.value()) };
            match c.tag() {
                con::Flt => {
                    let flt = unsafe { con::flt::from_raw(c.value()) };
                    let flt = mchn.get_flt(&flt).unwrap();
                    let _ = write!(stream, "{}", flt);
                }
                con::Int => {
                    let int = unsafe { con::int::from_raw(c.value()) };
                    match int.get_tiny() {
                        Some(int) => {
                            let _ = write!(stream, "{}", int);
                        }
                        None => {
                            let int = mchn.get_int(&int).unwrap();
                            let _ = write!(stream, "{}", int);
                        }
                    }
                }
                con::Atom => {
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    let atom = match atom.get_tiny() {
                        Some(atom) => atom,
                        None => &**mchn.get_atom(&atom).unwrap(),
                    };
                    let _ = write!(stream, "{}", atom);
                }
            }
        }
        cell::Lis | cell::Str => unreachable!(),
    }
    if stream.end_of_stream() != EndOfStream::At {
        stream.update_end_of_stream();
    }
    None
}

pub(super) fn write_term(mchn: &mut Machine) -> Option<Pa> {
    use core::iter;
    use std::io::Write;

    let pi = ("$write_term", 7);
    let addrs_from = |mchn: &Machine, a0: Addr| -> Vec<Addr> {
        let mut a = mchn.deref(a0);
        let mut addrs = Vec::new();
        loop {
            let cell = *mchn.store(a);
            a = match cell.tag() {
                cell::Con => {
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    assert_eq!(c.tag(), cell::con::Atom);
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    assert_eq!(atom.get_tiny().unwrap(), "[]");
                    break;
                }
                cell::Lis => {
                    let i = cell.value() as usize;
                    addrs.push(mchn.deref(addr::heap(i)));
                    mchn.deref(addr::heap(i + 1))
                }
                _ => unreachable!(),
            }
        }
        addrs
    };
    let a0 = mchn.deref(addr::reg(0));
    let a1 = mchn.deref(addr::reg(1)); // variable_names
    let a2 = mchn.deref(addr::reg(2)); // cycle_names
    let a3 = mchn.deref(addr::reg(3)); // squote
    let a4 = mchn.deref(addr::reg(4)); // dquote
    let a5 = mchn.deref(addr::reg(5)); // ops
    let a6 = mchn.deref(addr::reg(6)); // term
    let (_, mut stream) = {
        let mode = Some(Mode::Write);
        let ty = Some(stream::Type::Text);
        let alias = true;
        match stream_get(mchn, a0, mode, ty, alias, pi) {
            Ok((id, stream)) => (id, stream),
            Err(cell) => return Some(mchn.throw(cell)),
        }
    };
    // The order in `refs` is important.
    let refs: Vec<_> = {
        let equal = con::Atom::try_from("=").unwrap();
        iter::empty()
            .chain(addrs_from(mchn, a1).into_iter())
            .chain(addrs_from(mchn, a2).into_iter())
            .map(|a| {
                let cell = *mchn.store(a);
                assert_eq!(cell.tag(), cell::Str);
                let i = cell.value() as usize;
                let cell = mchn.heap[i];
                debug_assert_eq!(cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let pi = unsafe { con::pi::from_raw(c.value()) };
                assert!((pi.name(), *pi.arity()) == (equal, 2));
                let a = mchn.deref(addr::heap(i + 1));
                let cell = *mchn.store(a);
                debug_assert_eq!(cell.tag(), cell::Con);
                let c = unsafe { con::from_raw(cell.value()) };
                debug_assert_eq!(c.tag(), con::Atom);
                let atom = unsafe { con::atom::from_raw(c.value()) };
                let addr = mchn.deref(addr::heap(i + 2));
                (addr, atom)
            })
            .collect()
    };
    let squote = {
        let cell = *mchn.store(a3);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    let dquote = {
        let cell = *mchn.store(a4);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    let ops = {
        let cell = *mchn.store(a5);
        assert_eq!(cell.tag(), cell::Con);
        let c = unsafe { con::from_raw(cell.value()) };
        assert_eq!(c.tag(), con::Atom);
        let atom = unsafe { con::atom::from_raw(c.value()) };
        let text = match atom.get_tiny() {
            Some(atom) => atom,
            None => &**mchn.get_atom(&atom).unwrap(),
        };
        bool::from_str(text).unwrap()
    };
    // write_canonically(mchn, &mut stream, &refs, true, a6);
    if !ops {
        write_canonically(mchn, &mut stream, &refs, squote, a6);
    } else {
        // log::debug!(
        //     "{:?}",
        //     Writer {
        //         mchn,
        //         refs: &refs,
        //         acyclic: mchn.is_acyclic(a6),
        //         squote,
        //         dquote,
        //     }
        //     .write_term(
        //         &mut HashMap::new(),
        //         Priority::try_from(1200).unwrap(),
        //         None,
        //         a6
        //     )
        // );
        // Old code.
        // write_operationally(
        //     m,
        //     &mut stream,
        //     &refs,
        //     quoted,
        //     Priority::try_from(1200).unwrap(),
        //     a6,
        // );
        let acyclic = mchn.is_acyclic(a6);
        let _ = write!(
            stream,
            "{}",
            Writer { mchn, refs: &refs, acyclic, squote, dquote }.write_term(
                &mut HashMap::new(),
                Priority::try_from(1200).unwrap(),
                None,
                a6
            )
        );
    }
    if stream.end_of_stream() != EndOfStream::At {
        stream.update_end_of_stream();
    }
    None
}

pub(crate) fn write_canonically(
    mchn: &mut Machine,
    stream: &mut Stream,
    refs: &[(Addr, con::Atom)],
    squote: bool,
    a: Addr,
) {
    use std::io::{self, Write};

    fn write_con(
        mchn: &Machine,
        stream: &mut Stream,
        squote: bool,
        c: con::Con,
    ) -> io::Result<()> {
        match c.tag() {
            con::Flt => {
                let flt = unsafe { con::flt::from_raw(c.value()) };
                let flt = mchn.get_flt(&flt).unwrap();
                write!(stream, "{}", flt)
            }
            con::Int => {
                let int = unsafe { con::int::from_raw(c.value()) };
                match int.get_tiny() {
                    Some(int) => {
                        write!(stream, "{}", int)
                    }
                    None => {
                        let int = mchn.get_int(&int).unwrap();
                        write!(stream, "{}", int)
                    }
                }
            }
            con::Atom => {
                let atom = unsafe { con::atom::from_raw(c.value()) };
                let atom = match atom.get_tiny() {
                    Some(atom) => atom,
                    None => &**mchn.get_atom(&atom).unwrap(),
                };
                let atom = Cow::from(atom);
                let (atom, squote) =
                    if squote { self::squote(atom) } else { (atom, false) };
                if squote {
                    write!(stream, "'{}'", atom)
                } else {
                    write!(stream, "{}", atom)
                }
            }
        }
    }
    let ss = |start, size| start..start + size;
    let acyclic = mchn.is_acyclic(a);
    let mut visited = HashMap::new();
    let mut stack = Vec::new();
    let mut pdl = vec![a];
    let eq = |a0, a1| super::extralogical::cmp(mchn, a0, a1) == Ordering::Equal;
    while let Some(a) = pdl.pop() {
        let a = mchn.deref(a);
        let cell = *mchn.store(a);
        match cell.tag() {
            cell::Ref => {
                let a = unsafe { addr::from_raw(cell.value()) };
                let (_, name) = refs.iter().find(|&&(a0, _)| a0 == a).unwrap();
                let name = match name.get_tiny() {
                    Some(name) => name,
                    None => &*mchn.get_atom(&name).unwrap(),
                };
                let _ = write!(stream, "{}", name);
            }
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                let _ = write_con(mchn, stream, squote, c);
            }
            cell::Lis => {
                // let acyclic = acyclic || mchn.is_acyclic(a);
                let i = cell.value() as usize;
                let choice = if !acyclic
                    && (visited.contains_key(&a)
                        || visited.keys().any(|&a0| eq(a0, a)))
                {
                    // TODO: Investigate this leap of faith.
                    refs.iter().find(|&&(a0, _)| eq(a0, a))
                } else {
                    None
                };
                if let Some((_, name)) = choice {
                    let name = match name.get_tiny() {
                        Some(name) => name,
                        None => &*mchn.get_atom(&name).unwrap(),
                    };
                    let _ = write!(stream, "{}", name);
                } else {
                    *visited.entry(a).or_insert(0) += 1;
                    if squote {
                        let _ = write!(stream, "'.'(");
                    } else {
                        let _ = write!(stream, ".(");
                    }
                    let arity = 2;
                    stack.push((arity - 1, a));
                    pdl.extend(ss(i, arity).map(addr::heap).rev());
                    continue;
                }
            }
            cell::Str => {
                // let acyclic = acyclic || mchn.is_acyclic(a);
                let i = cell.value() as usize;
                let choice = if !acyclic
                    && (visited.contains_key(&a)
                        || visited.keys().any(|&a0| eq(a0, a)))
                {
                    // TODO: Investigate this leap of faith.
                    refs.iter().find(|&&(a0, _)| eq(a0, a))
                } else {
                    None
                };
                if let Some((_, name)) = choice {
                    let name = match name.get_tiny() {
                        Some(name) => name,
                        None => &*mchn.get_atom(&name).unwrap(),
                    };
                    let _ = write!(stream, "{}", name);
                } else {
                    *visited.entry(a).or_insert(0) += 1;
                    let cell = mchn.heap[i];
                    debug_assert_eq!(cell.tag(), cell::Con);
                    let c = unsafe { con::from_raw(cell.value()) };
                    debug_assert_eq!(c.tag(), con::Atom);
                    let pi = unsafe { con::pi::from_raw(c.value()) };
                    let (name, arity) = (pi.name(), *pi.arity() as usize);
                    let name = match name.get_tiny() {
                        Some(name) => name,
                        None => &*mchn.get_atom(&name).unwrap(),
                    };
                    let name = Cow::from(name);
                    let (name, quote) = if squote {
                        self::squote(name)
                    } else {
                        (name, squote)
                    };
                    if quote {
                        let _ = write!(stream, "'{}'(", name);
                    } else {
                        let _ = write!(stream, "{}(", name);
                    }
                    stack.push((arity - 1, a));
                    pdl.extend(ss(i + 1, arity).map(addr::heap).rev());
                    continue;
                }
            }
        }
        while let Some((arity, _)) = stack.last_mut() {
            if *arity == 0 {
                let _ = write!(stream, ")");
                let (_, a) = stack.pop().unwrap();
                let n = visited.get_mut(&a).unwrap();
                *n -= 1;
                if *n == 0 {
                    visited.remove(&a);
                }
            } else {
                *arity -= 1;
                let _ = write!(stream, ",");
                break;
            }
        }
    }
}

//*
use prolog::ops::{Priority, Specifier};

#[derive(Clone)]
pub(crate) struct Writer<'a> {
    pub(crate) mchn: &'a Machine,
    // pub(crate) stream: &'a mut Stream,
    pub(crate) refs: &'a [(Addr, con::Atom)],
    pub(crate) acyclic: bool,
    pub(crate) squote: bool,
    pub(crate) dquote: bool,
}

impl<'a> Writer<'a> {
    pub(crate) fn write_term(
        &self,
        visited: &mut HashMap<Addr, usize>,
        p0: Priority,
        s0: Option<Specifier>,
        a0: Addr,
    ) -> String {
        let mchn = self.mchn;
        let a = mchn.deref(a0);
        let cell = *mchn.store(a);
        match cell.tag() {
            cell::Ref => self.write_ref(a),
            cell::Con => {
                let c = unsafe { con::from_raw(cell.value()) };
                self.write_con(c, s0)
            }
            cell::Lis => self.write_lis(visited, p0, s0, a),
            cell::Str => self.write_str(visited, p0, s0, a),
        }
    }
    fn write_ref(&self, a: Addr) -> String {
        let (_, name) = self.refs.iter().find(|&&(a0, _)| a0 == a).unwrap();
        let name = match name.get_tiny() {
            Some(name) => name,
            None => &*self.mchn.get_atom(&name).unwrap(),
        };
        format!("{}", name)
    }
    fn write_con(&self, c: con::Con, s0: Option<Specifier>) -> String {
        match c.tag() {
            con::Flt => {
                let flt = unsafe { con::flt::from_raw(c.value()) };
                let flt = self.mchn.get_flt(&flt).unwrap();
                format!("{}", flt)
            }
            con::Int => {
                let int = unsafe { con::int::from_raw(c.value()) };
                match int.get_tiny() {
                    Some(int) => {
                        format!("{}", int)
                    }
                    None => {
                        let int = self.mchn.get_int(&int).unwrap();
                        format!("{}", int)
                    }
                }
            }
            con::Atom => {
                let atom = unsafe { con::atom::from_raw(c.value()) };
                let atom = match atom.get_tiny() {
                    Some(atom) => atom,
                    None => &**self.mchn.get_atom(&atom).unwrap(),
                };
                let atom = Cow::from(atom);
                let is_op = self.mchn.ops.get(&*atom).is_some();
                let (atom, squote) =
                    if self.squote { squote(atom) } else { (atom, false) };
                let atom = if squote {
                    Cow::from(format!("'{}'", atom))
                } else {
                    atom
                };
                if is_op && s0.is_some() {
                    format!("({})", atom)
                } else {
                    format!("{}", atom)
                }
            }
        }
    }
    fn write_lis(
        &self,
        visited: &mut HashMap<Addr, usize>,
        p0: Priority,
        s0: Option<Specifier>,
        a0: Addr,
    ) -> String {
        // let ss = |start, size| start..start + size;
        let mut buffer = String::new();
        let mchn = self.mchn;
        let eq =
            |a0, a1| super::extralogical::cmp(mchn, a0, a1) == Ordering::Equal;
        let acyclic = self.acyclic; // || mchn.is_acyclic(a0);
        let choice = if !acyclic
            && (visited.contains_key(&a0) || visited.keys().any(|&a| eq(a, a0)))
        {
            // TODO: Investigate this leap of faith.
            self.refs.iter().find(|&&(a, _)| eq(a, a0))
        } else {
            None
        };
        if let Some((_, name)) = choice {
            let name = match name.get_tiny() {
                Some(name) => name,
                None => &*mchn.get_atom(&name).unwrap(),
            };
            buffer = String::from(&*name)
        } else {
            let cell = *mchn.store(a0);
            assert_eq!(cell.tag(), cell::Lis);
            let i = cell.value() as usize;
            let (atom, arity) = (Cow::from("."), 2);
            let mut addrs = Vec::new();
            let la;
            {
                let mut visited2 = HashSet::new();
                let mut a = a0;
                loop {
                    if !acyclic
                        && (visited2.contains(&a)
                            || visited2.iter().any(|&a0| eq(a0, a)))
                    {
                        la = a;
                        break;
                    }
                    let _ = visited2.insert(a);
                    let cell = *mchn.store(a);
                    a = match cell.tag() {
                        cell::Lis => {
                            let i = cell.value() as usize;
                            addrs.push((a, mchn.deref(addr::heap(i))));
                            mchn.deref(addr::heap(i + 1))
                        }
                        _ => {
                            la = a;
                            break;
                        }
                    };
                    if !acyclic
                        && (visited.contains_key(&a)
                            || visited.keys().any(|&a0| eq(a0, a)))
                    {
                        la = a;
                        break;
                    }
                }
            }
            *visited.entry(a0).or_insert(0) += 1;
            let mut ops = match mchn.ops.get(&*atom) {
                Some(ops) => ops
                    .as_slice()
                    .iter()
                    .filter(|&(s, _)| s.arity() == arity)
                    .cloned()
                    .collect(),
                None => Vec::new(),
            };
            let dqoutes = self.dquote
                && 'dquote: {
                    let cell = *mchn.store(la);
                    let cell::Con = cell.tag() else {
                        break 'dquote false;
                    };
                    let c = unsafe { con::from_raw(cell.value()) };
                    let con::Atom = c.tag() else {
                        break 'dquote false;
                    };
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    atom.get_tiny() == Some("[]")
                }
                && addrs.iter().all(|&(_, a)| {
                    let cell = *mchn.store(a);
                    let cell::Con = cell.tag() else { return false };
                    let c = unsafe { con::from_raw(cell.value()) };
                    let con::Atom = c.tag() else { return false };
                    let atom = unsafe { con::atom::from_raw(c.value()) };
                    let atom = match atom.get_tiny() {
                        Some(atom) => atom,
                        None => &**mchn.get_atom(&atom).unwrap(),
                    };
                    atom.chars().count() == 1
                });
            if dqoutes {
                if self.dquote {
                    buffer.push('"');
                    for (_, a) in addrs {
                        let cell = *mchn.store(a);
                        assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Atom);
                        let atom = unsafe { con::atom::from_raw(c.value()) };
                        let atom = match atom.get_tiny() {
                            Some(atom) => atom,
                            None => &**mchn.get_atom(&atom).unwrap(),
                        };
                        for c in atom.chars() {
                            use core::fmt::Write;

                            match c {
                                '\x07' => buffer.push_str("\\a"),
                                '\x08' => buffer.push_str("\\b"),
                                '\x0c' => buffer.push_str("\\f"),
                                '\r' => buffer.push_str("\\r"),
                                '\t' => buffer.push_str("\\t"),
                                '\n' => buffer.push_str("\\n"),
                                '\x0b' => buffer.push_str("\\v"),
                                c if !prolog::lexer::prolog_char(c) => {
                                    // Error
                                    let _ =
                                        write!(buffer, "\\x{:x}\\", c as u32);
                                    // buffer.push_str(&format!(
                                    //     "\\x{:x}\\",
                                    //     c as u32
                                    // ));
                                }
                                '"' => buffer.push_str("\"\""),
                                '\\' => buffer.push_str("\\\\"),
                                c => buffer.push(c),
                            }
                        }
                    }
                    buffer.push('"');
                } else {
                    for (_, a) in addrs {
                        let cell = *mchn.store(a);
                        assert_eq!(cell.tag(), cell::Con);
                        let c = unsafe { con::from_raw(cell.value()) };
                        assert_eq!(c.tag(), con::Atom);
                        let atom = unsafe { con::atom::from_raw(c.value()) };
                        let atom = match atom.get_tiny() {
                            Some(atom) => atom,
                            None => &**mchn.get_atom(&atom).unwrap(),
                        };
                        buffer.push_str(atom);
                    }
                }
            } else if let Some((s, p)) = ops.pop() {
                let atom = Cow::from(&*atom);
                // if p > p0 {
                //     buffer.push('(');
                // }
                match s {
                    Specifier::XFX => {
                        let s = Some(s);
                        let a = addr::heap(i);
                        let buffer0 = self.write_term(visited, p - 1, s, a);
                        let buffer1 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        let a = addr::heap(i + 1);
                        let buffer2 = self.write_term(visited, p - 1, s, a);
                        buffer = format!(
                            "{}{}{}{}{}",
                            buffer0,
                            space(&buffer0, &buffer1),
                            buffer1,
                            space(&buffer1, &buffer2),
                            buffer2
                        );
                    }
                    Specifier::XFY => {
                        let paren = p0 == p
                            && match s0 {
                                Some(Specifier::YF) => true,
                                _ => false,
                            };
                        // if paren {
                        //     buffer.push('(');
                        // }
                        let s = Some(s);
                        let a = addr::heap(i);
                        let buffer0 = self.write_term(visited, p - 1, s, a);
                        let buffer1 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        let a = addr::heap(i + 1);
                        let buffer2 = self.write_term(visited, p, s, a);
                        buffer = format!(
                            "{}{}{}{}{}",
                            buffer0,
                            space(&buffer0, &buffer1),
                            buffer1,
                            space(&buffer1, &buffer2),
                            buffer2
                        );
                        // if paren {
                        //     buffer.push(')');
                        // }
                        if paren {
                            buffer = format!("({})", buffer);
                        }
                    }
                    Specifier::YFX => {
                        let s = Some(s);
                        let a = addr::heap(i);
                        let buffer0 = self.write_term(visited, p, s, a);
                        let buffer1 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        let a = addr::heap(i + 1);
                        let buffer2 = self.write_term(visited, p - 1, s, a);
                        buffer = format!(
                            "{}{}{}{}{}",
                            buffer0,
                            space(&buffer0, &buffer1),
                            buffer1,
                            space(&buffer1, &buffer2),
                            buffer2
                        );
                    }
                    _ => unreachable!(),
                }
                // if p > p0 {
                //     buffer.push(')');
                // }
                if p > p0 {
                    buffer = format!("({})", buffer);
                }
            } else {
                let p = Priority::try_from(999).unwrap();
                let s = None;
                buffer.push('[');
                let mut first = true;
                for &(a, a0) in addrs.iter() {
                    *visited.entry(a).or_insert(0) += 1;
                    if !first {
                        buffer.push(',');
                    } else {
                        first = false;
                    }
                    buffer.push_str(&self.write_term(visited, p, s, a0));
                }
                let cell = *mchn.store(la);
                if (|| {
                    let cell::Con = cell.tag() else { return true };
                    let c = unsafe { cell::con::from_raw(cell.value()) };
                    let cell::con::Atom = c.tag() else { return true };
                    let atom = unsafe { cell::con::atom::from_raw(c.value()) };
                    atom.get_tiny() != Some("[]")
                })() {
                    buffer.push('|');
                    buffer.push_str(&self.write_term(visited, p, s, la));
                }
                for (a, _) in addrs {
                    let n = visited.get_mut(&a).unwrap();
                    *n -= 1;
                    if *n == 0 {
                        visited.remove(&a);
                    }
                }
                buffer.push(']');
            }
            let n = visited.get_mut(&a0).unwrap();
            *n -= 1;
            if *n == 0 {
                visited.remove(&a0);
            }
        }
        buffer
    }
    fn write_str(
        &self,
        visited: &mut HashMap<Addr, usize>,
        p0: Priority,
        s0: Option<Specifier>,
        a0: Addr,
    ) -> String {
        let ss = |start, size| start..start + size;
        let mut buffer;
        let mchn = self.mchn;
        let eq =
            |a0, a1| super::extralogical::cmp(mchn, a0, a1) == Ordering::Equal;
        let acyclic = self.acyclic; // || mchn.is_acyclic(a0);
        let choice = if !acyclic
            && (visited.contains_key(&a0) || visited.keys().any(|&a| eq(a, a0)))
        {
            // TODO: Investigate this leap of faith.
            self.refs.iter().find(|&&(a, _)| eq(a, a0))
        } else {
            None
        };
        if let Some((_, name)) = choice {
            let name = match name.get_tiny() {
                Some(name) => name,
                None => &*mchn.get_atom(&name).unwrap(),
            };
            buffer = String::from(&*name)
        } else {
            *visited.entry(a0).or_insert(0) += 1;
            let cell = *mchn.store(a0);
            assert_eq!(cell.tag(), cell::Str);
            let i = cell.value() as usize;
            let cell = mchn.heap[i];
            assert_eq!(cell.tag(), cell::Con);
            let c = unsafe { con::from_raw(cell.value()) };
            assert_eq!(c.tag(), con::Atom);
            let pi = unsafe { con::pi::from_raw(c.value()) };
            let (atom, arity) = (pi.name(), *pi.arity() as usize);
            let atom = match atom.get_tiny() {
                Some(atom) => atom,
                None => &*mchn.get_atom(&atom).unwrap(),
            };
            let atom = Cow::from(&*atom);
            let ops = if arity > 0 && arity < 3 {
                match mchn.ops.get(&*atom) {
                    Some(ops) => ops
                        .as_slice()
                        .iter()
                        .filter(|&(s, _)| s.arity() == arity)
                        .cloned()
                        .collect(),
                    None => Vec::new(),
                }
            } else {
                Vec::new()
            };
            if let Some(&(s, p)) = ops.first() {
                // if p > p0 {
                //     buffer.push('(');
                // }
                match s {
                    Specifier::XFX => {
                        let paren = p == p0
                            && match s0 {
                                Some(Specifier::YFX | Specifier::YF) => true,
                                _ => false,
                            };
                        let s = Some(s);
                        let a = addr::heap(i + 1);
                        let buffer0 = self.write_term(visited, p - 1, s, a);
                        let buffer1 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        let a = addr::heap(i + 2);
                        let buffer2 = self.write_term(visited, p - 1, s, a);
                        buffer = format!(
                            "{}{}{}{}{}",
                            buffer0,
                            space(&buffer0, &buffer1),
                            buffer1,
                            space(&buffer1, &buffer2),
                            buffer2
                        );
                        if paren {
                            buffer = format!("({})", buffer);
                        }
                    }
                    Specifier::XFY => {
                        let paren = p0 == p
                            && match s0 {
                                Some(Specifier::YF | Specifier::YFX) => true,
                                _ => false,
                            };
                        // if paren {
                        //     buffer.push('(');
                        // }
                        let s = Some(s);
                        let a = addr::heap(i + 1);
                        let buffer0 = self.write_term(visited, p - 1, s, a);
                        let buffer1 = {
                            let (atom, squote) = if self.squote && atom != "," {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        let a = addr::heap(i + 2);
                        let buffer2 = self.write_term(visited, p, s, a);
                        buffer = format!(
                            "{}{}{}{}{}",
                            buffer0,
                            space(&buffer0, &buffer1),
                            buffer1,
                            space(&buffer1, &buffer2),
                            buffer2
                        );
                        // if paren {
                        //     buffer.push(')');
                        // }
                        if paren {
                            buffer = format!("({})", buffer);
                        }
                    }
                    Specifier::YFX => {
                        let s = Some(s);
                        let a = addr::heap(i + 1);
                        let buffer0 = self.write_term(visited, p, s, a);
                        let buffer1 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        let a = addr::heap(i + 2);
                        let buffer2 = self.write_term(visited, p - 1, s, a);
                        buffer = format!(
                            "{}{}{}{}{}",
                            buffer0,
                            space(&buffer0, &buffer1),
                            buffer1,
                            space(&buffer1, &buffer2),
                            buffer2
                        );
                    }
                    Specifier::FX => {
                        let minus = atom == "-";
                        let paren = false;
                        // let paren = p == p0
                        //     && match s0 {
                        //         Some(Specifier::YFX | Specifier::YF) => true,
                        //         _ => false,
                        //     };
                        let buffer0 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        let s = Some(s);
                        let a = addr::heap(i + 1);
                        let buffer1 = self.write_term(visited, p - 1, s, a);
                        let paren0 = minus
                            && buffer1
                                .chars()
                                .nth(0)
                                .map(prolog::lexer::decimal_digit_char)
                                .unwrap_or(false);
                        buffer = if paren0 {
                            format!("- ({})", buffer1)
                        } else {
                            let spc = buffer1.starts_with('(');
                            format!(
                                "{}{}{}",
                                buffer0,
                                if spc {
                                    " "
                                } else {
                                    space(&buffer0, &buffer1)
                                },
                                buffer1
                            )
                        };
                        // let spc = buffer1.starts_with('(');
                        // buffer = format!(
                        //     "{}{}{}{}{}",
                        //     buffer0,
                        //     if paren || spc {
                        //         " "
                        //     } else {
                        //         space(&buffer0, &buffer1)
                        //     },
                        //     if paren { "(" } else { "" },
                        //     buffer1,
                        //     if paren { ")" } else { "" },
                        // );
                        if paren {
                            buffer = format!("({})", buffer);
                        }
                    }
                    Specifier::FY => {
                        let minus = atom == "-";
                        let paren = p == p0
                            && match s0 {
                                Some(Specifier::YFX | Specifier::YF) => true,
                                _ => false,
                            };
                        log::debug!(
                            "paren: {:?} {:?} {:?}",
                            paren,
                            (p, p0),
                            s0
                        );
                        // if paren {
                        //     buffer.push('(');
                        // }
                        let buffer0 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        let s = Some(s);
                        let a = addr::heap(i + 1);
                        let buffer1 = self.write_term(visited, p, s, a);
                        let paren0 = minus
                            && buffer1
                                .chars()
                                .nth(0)
                                .map(prolog::lexer::decimal_digit_char)
                                .unwrap_or(false);
                        // let spc = buffer1.starts_with('(');
                        let spc = buffer1.chars().nth(0) == Some('(');
                        buffer = format!(
                            "{}{}{}{}{}",
                            buffer0,
                            if paren0 || spc {
                                " "
                            } else {
                                space(&buffer0, &buffer1)
                            },
                            if paren0 { "(" } else { "" },
                            buffer1,
                            if paren0 { ")" } else { "" },
                        );
                        // if paren {
                        //     buffer.push('(');
                        // }
                        if paren {
                            buffer = format!("({})", buffer);
                        }
                    }
                    Specifier::XF => {
                        let s = Some(s);
                        let a = addr::heap(i + 1);
                        let buffer0 = self.write_term(visited, p - 1, s, a);
                        let buffer1 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        buffer = format!(
                            "{}{}{}",
                            buffer0,
                            space(&buffer0, &buffer1),
                            buffer1,
                        );
                    }
                    Specifier::YF => {
                        let s = Some(s);
                        let a = addr::heap(i + 1);
                        let buffer0 = self.write_term(visited, p, s, a);
                        let buffer1 = {
                            let (atom, squote) = if self.squote {
                                self::squote(atom)
                            } else {
                                (atom, false)
                            };
                            if squote {
                                format!("'{}'", atom)
                            } else {
                                format!("{}", atom)
                            }
                        };
                        buffer = format!(
                            "{}{}{}",
                            buffer0,
                            space(&buffer0, &buffer1),
                            buffer1,
                        );
                    }
                }
                // if p > p0 {
                //     buffer.push(')');
                // }
                if p > p0 {
                    buffer = format!("({})", buffer);
                }
            } else if &*atom == "{}" && arity == 1 {
                let p = Priority::try_from(1200).unwrap();
                let s = None;
                let a = addr::heap(i + 1);
                buffer = format!("{{{}}}", self.write_term(visited, p, s, a));
            } else {
                buffer = {
                    let (atom, squote) = if self.squote {
                        self::squote(atom)
                    } else {
                        (atom, false)
                    };
                    if squote {
                        format!("'{}'", atom)
                    } else {
                        format!("{}", atom)
                    }
                };
                buffer.push('(');
                let mut first = true;
                let p = Priority::try_from(999).unwrap();
                let s = None;
                for a in ss(i + 1, arity).map(addr::heap) {
                    if !first {
                        buffer.push(',');
                    } else {
                        first = false;
                    }
                    buffer.push_str(&self.write_term(visited, p, s, a));
                }
                buffer.push(')');
            }
            let n = visited.get_mut(&a0).unwrap();
            *n -= 1;
            if *n == 0 {
                visited.remove(&a0);
            }
        }
        buffer
    }
}

fn space<'a>(a: &str, b: &str) -> &'a str {
    if a.is_empty() || b.is_empty() {
        ""
    } else {
        let a0 = a.chars().last().unwrap();
        let b0 = b.chars().next().unwrap();
        if false
            || (prolog::lexer::alphanumeric_char(a0)
                && prolog::lexer::alphanumeric_char(b0))
            || (prolog::lexer::graphic_token_char(a0)
                && prolog::lexer::graphic_token_char(b0))
            || (prolog::lexer::single_quote_char(a0)
                && prolog::lexer::single_quote_char(b0))
            || (a0 == '0' && prolog::lexer::single_quote_char(b0))
            || (prolog::lexer::decimal_digit_char(a0) && (b == "." || b == "e"))
        {
            " "
        } else {
            ""
        }
    }
}
// */
fn squote<'a>(atom: Cow<'a, str>) -> (Cow<'a, str>, bool) {
    use core::fmt::Write;

    if atom.chars().any(|c| {
        !prolog::lexer::prolog_char(c)
            || prolog::lexer::layout_char(c)
            || c == '\''
    }) {
        let mut s = String::new();
        for c in atom.chars() {
            match c {
                '\x07' => s.push_str("\\a"),
                '\x08' => s.push_str("\\b"),
                '\x0c' => s.push_str("\\f"),
                '\r' => s.push_str("\\r"),
                '\t' => s.push_str("\\t"),
                '\n' => s.push_str("\\n"),
                '\x0b' => s.push_str("\\v"),
                c if !prolog::lexer::prolog_char(c) => {
                    let _ = write!(s, "\\x{:x}\\", c as u32);
                }
                '\'' => s.push_str("''"),
                '\\' => s.push_str("\\\\"),
                c => s.push(c),
            }
        }
        (Cow::from(s), true)
    } else if atom.chars().any(|c| c == '\\')
        && atom.chars().any(|c| !prolog::lexer::graphic_token_char(c))
    {
        let mut s = String::new();
        for c in atom.chars() {
            match c {
                '\\' => s.push_str("\\\\"),
                c => s.push(c),
            }
        }
        (Cow::from(s), true)
    } else if &*atom == "[]" || &*atom == "{}" || &*atom == "!" || &*atom == ";"
    {
        (atom, false)
    } else {
        let quote = false
            || &*atom == "."
            || atom.is_empty()
            || atom.chars().any(prolog::lexer::solo_char)
            // || atom.chars().any(prolog::lexer::layout_char)
            || atom.chars().next().unwrap().is_uppercase()
            || atom.chars().next().unwrap().is_numeric()
            || atom.starts_with('_')
            || atom.starts_with("/*")
            || atom.chars().any(|c| "\"%`".contains(c))
            || (atom.chars().any(prolog::lexer::alphanumeric_char)
                && atom.chars().any(prolog::lexer::graphic_token_char));
        (atom, quote)
    }
}
