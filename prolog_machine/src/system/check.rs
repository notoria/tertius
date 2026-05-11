use self::cell::con;
use crate::constants::*;
use crate::{Arity, Machine, Pa, Pi};
use crate::{addr, cell};

pub(super) fn variable(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a0);
    mchn.fail = !(cell.tag() == cell::Ref);
    None
}

pub(super) fn atomic(mchn: &mut Machine) -> Option<Pa> {
    let a = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a);
    match cell.tag() {
        cell::Ref => {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom("$atomic").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let cell = mchn.instantiation_error(pi);
            return Some(mchn.throw(cell));
        }
        cell::Con => (),
        cell::Lis | cell::Str => mchn.fail = true,
    }
    None
}

pub(super) fn compound(mchn: &mut Machine) -> Option<Pa> {
    let a = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a);
    match cell.tag() {
        cell::Ref => {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom("$compound").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let cell = mchn.instantiation_error(pi);
            return Some(mchn.throw(cell));
        }
        cell::Con => mchn.fail = true,
        cell::Lis | cell::Str => (),
    }
    None
}

pub(super) fn nonvariable(mchn: &mut Machine) -> Option<Pa> {
    let a0 = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a0);
    mchn.fail = !(cell.tag() != cell::Ref);
    None
}

pub(super) fn acyclic(mchn: &mut Machine) -> Option<Pa> {
    mchn.fail = !mchn.is_acyclic(addr::reg(0));
    None
}

pub(super) fn ground(mchn: &mut Machine) -> Option<Pa> {
    mchn.fail = !mchn.is_ground(addr::reg(0));
    None
}

pub(super) fn float(mchn: &mut Machine) -> Option<Pa> {
    let a = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a);
    match cell.tag() {
        cell::Ref => {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom("$float").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let cell = mchn.instantiation_error(pi);
            return Some(mchn.throw(cell));
        }
        cell::Con => {
            let c = unsafe { con::from_raw(cell.value()) };
            mchn.fail = !(c.tag() == con::Flt);
        }
        cell::Lis | cell::Str => mchn.fail = true,
    }
    None
}

pub(super) fn integer(mchn: &mut Machine) -> Option<Pa> {
    let a = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a);
    match cell.tag() {
        cell::Ref => {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom("$integer").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let cell = mchn.instantiation_error(pi);
            return Some(mchn.throw(cell));
        }
        cell::Con => {
            let c = unsafe { con::from_raw(cell.value()) };
            mchn.fail = !(c.tag() == con::Int);
        }
        cell::Lis | cell::Str => mchn.fail = true,
    }
    None
}

pub(super) fn atom(mchn: &mut Machine) -> Option<Pa> {
    let a = mchn.deref(addr::reg(0));
    let cell = *mchn.store(a);
    match cell.tag() {
        cell::Ref => {
            let pi = match mchn.code_pi(mchn.p) {
                Some(pi) => pi,
                None => {
                    let name = mchn.mk_atom("$atom").unwrap();
                    let arity = Arity::try_from(1).unwrap();
                    Pi::from((name, arity))
                }
            };
            let cell = mchn.instantiation_error(pi);
            return Some(mchn.throw(cell));
        }
        cell::Con => {
            let c = unsafe { con::from_raw(cell.value()) };
            mchn.fail = !(c.tag() == con::Atom);
        }
        cell::Lis | cell::Str => mchn.fail = true,
    }
    None
}

pub(super) fn body(mchn: &mut Machine) -> Option<Pa> {
    match mchn.is_body(addr::reg(0)) {
        Ok(valid) => mchn.fail = !valid,
        Err(cell) => return Some(mchn.throw(cell)),
    }
    None
}
