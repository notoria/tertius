use self::cell::con;
use crate::Arity;
use crate::{Machine, Pa, Pi};
use crate::{addr, cell};

pub(super) fn call(mchn: &mut Machine) -> Option<Pa> {
    use crate::Cell;
    use crate::arity;
    use crate::constants::MakeAtom;
    use crate::debug::P;
    use crate::types::flags::Unknown;

    let existence_err = |mchn: &mut Machine, what, culprit, pi| -> Cell {
        use self::con::atom::Atom;
        use self::con::int::Int;
        let _: Atom = what;
        let _: Pi = pi;
        let _: (_, arity::Raw) = culprit;
        let culprit = {
            let h = mchn.h;
            let cell0 = cell::from_str(h + 1);
            let cell1 = {
                let atom = Atom::try_from("/").unwrap();
                let arity = Arity::try_from(2).unwrap();
                let pi = Pi::from((atom, arity));
                cell::from_pi(pi)
            };
            mchn.heap.extend_from_slice(&[cell0, cell1]);
            mchn.h += 2;
            let name: Atom = culprit.0;
            let cell2 = cell::from_con(con::from_atom(name));
            let arity = Int::try_from(culprit.1 as isize).unwrap();
            let cell3 = cell::from_con(con::from_int(arity));
            mchn.heap.extend_from_slice(&[cell2, cell3]);
            mchn.h += 2;
            cell0
        };
        mchn.existence_error(what, culprit, pi)
    };
    let name = mchn.mk_atom("call").unwrap();
    let arity = Arity::try_from(mchn.noa as usize).unwrap();
    let pi = Pi::from((name, arity));
    match mchn.meta_call(pi) {
        Ok(pi) => {
            let (name, arity) = (pi.name(), *pi.arity() as usize);
            match name.get_tiny() {
                Some("!") if arity == 0 => {
                    let name = mchn.mk_atom("true").unwrap();
                    let arity = Arity::try_from(0).unwrap();
                    let pi = Pi::from((name, arity));
                    return Some(mchn.predicate_address(&pi).unwrap());
                }
                Some("," | ";" | "->") if arity == 2 => {
                    let h = mchn.h;
                    let cell = cell::from_str(h + 1);
                    mchn.heap.extend_from_slice(&[
                        cell,
                        cell::from_pi(pi),
                        mchn.regs[0],
                        mchn.regs[1],
                    ]);
                    mchn.h += 2 + arity;
                    mchn.regs[2] = cell;
                    match mchn.is_body(addr::reg(2)) {
                        Ok(valid) => {
                            if !valid {
                                let name = mchn.mk_atom("call").unwrap();
                                let arity = Arity::try_from(1).unwrap();
                                let pi = Pi::from((name, arity));
                                let ty = mchn.mk_atom("callable").unwrap();
                                let cell = mchn.type_error(ty, cell, pi);
                                return Some(mchn.throw(cell));
                                // mchn.fail = true;
                                // return None
                            }
                        }
                        Err(cell) => return Some(mchn.throw(cell)),
                    }
                    let name = mchn.mk_atom("$solve").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    let pi = Pi::from((name, arity));
                    mchn.regs[0] = cell;
                    match mchn.predicate_address(&pi) {
                        Some(pa) => return Some(pa),
                        None => panic!("'$solve'/1 not implemented"),
                    }
                    // mchn.heap.truncate(h);
                    // mchn.h = h;
                }
                _ => {
                    let name = &*P(&*mchn, &name);
                    match (name, arity) {
                        ("call" | "$exec", arity) if arity > 0 => {
                            let a = mchn.deref(addr::reg(0));
                            let cell = *mchn.store(a);
                            let ty = mchn.mk_atom("callable").unwrap();
                            let cell = mchn.type_error(ty, cell, pi);
                            return Some(mchn.throw(cell));
                            // mchn.fail = true;
                            // return None
                        }
                        _ => (),
                    }
                }
            }
            // log::debug!("meta_call: {:?}", P(&*mchn, pi));
            match mchn.predicate_address(&pi) {
                Some(pa) => Some(pa),
                None => match mchn.flags.unknown {
                    Unknown::Error => {
                        let what = mchn.mk_atom("procedure").unwrap();
                        let culprit = (pi.name(), *pi.arity());
                        let pi = match mchn.code_pi(mchn.p) {
                            Some(pi) => pi,
                            None => {
                                let call = mchn.mk_atom("call").unwrap();
                                let arity = Arity::try_from(1).unwrap();
                                Pi::from((call, arity))
                            }
                        };
                        let cell = existence_err(mchn, what, culprit, pi);
                        Some(mchn.throw(cell))
                    }
                    Unknown::Warn => {
                        log::warn!("unknown procedure {:?}", P(&*mchn, pi));
                        // let fail = mchn.mk_atom("false").unwrap();
                        // let arity = Arity::try_from(0).unwrap();
                        // pa::runtime(Pi::from((fail, arity)))
                        mchn.fail = true;
                        None
                    }
                    Unknown::Fail => {
                        // let fail = mchn.mk_atom("false").unwrap();
                        // let arity = Arity::try_from(0).unwrap();
                        // pa::runtime(Pi::from((fail, arity)))
                        mchn.fail = true;
                        None
                    }
                },
            }
        }
        Err(cell) => Some(mchn.throw(cell)),
    }
}

#[allow(unreachable_code)]
#[allow(clippy::useless_conversion)]
pub(super) fn halt(mchn: &mut Machine) -> Option<Pa> {
    use core::mem;
    use std::process;

    use crate::constants::*;

    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let instantiation_err = |mchn: &mut Machine| -> Option<Pa> {
        let pi = match mchn.code_pi(mchn.p) {
            Some(pi) => pi,
            None => {
                let name = mchn.mk_atom("$halt").unwrap();
                let arity = Arity::try_from(1).unwrap();
                Pi::from((name, arity))
            }
        };
        let cell = mchn.instantiation_error(pi);
        Some(mchn.throw(cell))
    };
    let a0 = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a0);
    if cell.tag() == cell::Ref {
        return instantiation_err(mchn);
    }
    let cell::Con = cell.tag() else { return fail(mchn) };
    let c = unsafe { con::from_raw(cell.value()) };
    let con::Int = c.tag() else { return fail(mchn) };
    let int = unsafe { con::int::from_raw(c.value()) };
    let code: i32 = match int.get_tiny() {
        // #[cfg(feature = "cell32")]
        // Some(code) => code,
        // #[cfg(feature = "cell64")]
        Some(code) => i32::try_from(code).unwrap(),
        None => {
            let int = mchn.get_int(&int).unwrap();
            int.to_i32().unwrap()
        }
    };
    mem::drop(mem::replace(mchn, Machine::empty()));
    process::exit(code);
    None
}
