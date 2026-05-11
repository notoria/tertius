#![allow(dead_code)]
#[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
use core::sync::atomic::Ordering as AtomicOrdering;

use self::cell::con;
use self::con::atom::Atom;
use crate::cell;
use crate::constants::*;
use crate::{Arity, Cell, Machine, Pi};

impl Machine {
    pub fn error(&mut self, name: Atom, args: &[Cell], pi: Pi) -> Cell {
        use crate::addr;
        use crate::debug::P;

        // use crate::debug::P;
        // log::debug!("heap: {:?} {}", &self.heap[..], self.h);
        // log::debug!("heap: {:?} {}", P(&*self, &self.heap[..]), self.h);
        self.ball.clear();
        self.ball.push(cell::from_ref(addr::reg(addr::MAX))); // Dummy.
        let cell0 = match args.len() {
            0 => cell::from_con(con::from_atom(name)),
            2 if &*P(&*self, &name) == "." => {
                let h = self.h;
                cell::from_lis(h)
            }
            arity => {
                let h = self.h;
                let cell0 = cell::from_str(h + 1);
                let pi = {
                    let arity = Arity::try_from(arity).unwrap();
                    Pi::from((name, arity))
                };
                self.heap.extend_from_slice(&[cell0, cell::from_pi(pi)]);
                self.h += 2;
                self.heap.extend_from_slice(args);
                self.h += arity;
                cell0
            }
        };
        let cell1 = {
            let (name, arity) = (pi.name(), pi.arity());
            let c1 = cell::from_con(con::from_atom(name));
            let c2 = {
                let arity = con::Int::try_from(*arity as isize).unwrap();
                cell::from_con(con::from_int(arity))
            };
            let fn0 = {
                let name = Atom::try_from("/").unwrap();
                let arity = Arity::try_from(2).unwrap();
                cell::from_pi(Pi::from((name, arity)))
            };
            let h = self.h;
            let str0 = cell::from_str(h + 1);
            self.heap.extend_from_slice(&[str0, fn0]);
            self.h += 2;
            self.heap.extend_from_slice(&[c1, c2]);
            self.h += 2;
            str0
        };
        let error = {
            let name = self.mk_atom("error").unwrap();
            let arity = Arity::try_from(2).unwrap();
            cell::from_pi(Pi::from((name, arity)))
        };
        let h = self.h;
        let cell = cell::from_str(h + 1);
        self.heap.extend_from_slice(&[cell, error]);
        self.h += 2;
        self.heap.extend_from_slice(&[cell0, cell1]);
        self.h += 2;

        // log::debug!("heap: {:?} {}", P(&*self, &self.heap[..]), self.h);

        cell
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "interrupt"))]
    pub fn interruption_error(&mut self, pi: Pi) -> Cell {
        use crate::addr;

        self.interrupt.store(false, AtomicOrdering::SeqCst);
        let _ = pi;
        // let name = self.mk_atom("$interruption_thrown").unwrap();
        // self.ball.clear();
        // self.ball.push(cell::from_ref(addr::reg(addr::MAX))); // Dummy.
        // self.error(name, &[], pi)

        self.ball.clear();
        self.ball.push(cell::from_ref(addr::reg(addr::MAX))); // Dummy.
        let name = self.mk_atom("interrupt").unwrap();
        let c = cell::con::from_atom(name);
        cell::from_con(c)
    }

    pub fn instantiation_error(&mut self, pi: Pi) -> Cell {
        let name = self.mk_atom("instantiation_error").unwrap();
        self.error(name, &[], pi)
    }

    pub fn type_error(&mut self, ty: Atom, culprit: Cell, pi: Pi) -> Cell {
        let name = self.mk_atom("type_error").unwrap();
        let ty = cell::from_con(con::from_atom(ty));
        self.error(name, &[ty, culprit], pi)
    }

    pub fn existence_error(
        &mut self,
        category: Atom,
        culprit: Cell,
        pi: Pi,
    ) -> Cell {
        let name = self.mk_atom("existence_error").unwrap();
        let category = cell::from_con(con::from_atom(category));
        self.error(name, &[category, culprit], pi)
    }

    pub fn permission_error(
        &mut self,
        operation: Atom,
        ty: Atom,
        culprit: Cell,
        pi: Pi,
    ) -> Cell {
        let name = self.mk_atom("permission_error").unwrap();
        let operation = cell::from_con(con::from_atom(operation));
        let ty = cell::from_con(con::from_atom(ty));
        self.error(name, &[operation, ty, culprit], pi)
    }

    pub fn domain_error(&mut self, domain: Atom, term: Cell, pi: Pi) -> Cell {
        let name = self.mk_atom("domain_error").unwrap();
        let domain = cell::from_con(con::from_atom(domain));
        self.error(name, &[domain, term], pi)
    }

    pub fn representation_error(&mut self, flag: Atom, pi: Pi) -> Cell {
        let name = self.mk_atom("representation_error").unwrap();
        let flag = cell::from_con(con::from_atom(flag));
        self.error(name, &[flag], pi)
    }

    pub fn syntax_error(&mut self, syntax: Atom, pi: Pi) -> Cell {
        let name = self.mk_atom("syntax_error").unwrap();
        let syntax = cell::from_con(con::from_atom(syntax));
        self.error(name, &[syntax], pi)
    }

    pub fn resource_error(&mut self, resource: Atom, pi: Pi) -> Cell {
        let name = self.mk_atom("resource_error").unwrap();
        let resource = cell::from_con(con::from_atom(resource));
        self.error(name, &[resource], pi)
    }
}
