use self::cell::con;
use crate::constants::*;
use crate::{Addr, Machine, Pa};
use crate::{addr, cell};

pub(super) fn skip_max(mchn: &mut Machine) -> Option<Pa> {
    let fail = |mchn: &mut Machine| -> Option<Pa> {
        mchn.fail = true;
        None
    };
    let f = |a0: Addr| -> Addr {
        let cell = *mchn.store(a0);
        match cell.tag() {
            cell::Lis => {
                let i = cell.value() as usize;
                mchn.deref(addr::heap(i + 1))
            }
            _ => a0,
        }
    };
    let a0 = mchn.deref(addr::reg(0)); // Skip
    let a1 = mchn.deref(addr::reg(1)); // Max
    let a2 = mchn.deref(addr::reg(2)); // Xs0
    let a3 = mchn.deref(addr::reg(3)); // Xs
    let max = 'max: {
        let cell = *mchn.store(a1);
        if cell.tag() == cell::Ref {
            break 'max None;
        }
        let cell::Con = cell.tag() else { return fail(mchn) };
        let c = unsafe { con::from_raw(cell.value()) };
        let con::Int = c.tag() else { return fail(mchn) };
        let int = unsafe { con::int::from_raw(c.value()) };
        match int.get_tiny() {
            Some(int) => {
                if int < 0 {
                    return fail(mchn);
                }
                Some(int as usize)
            }
            None => {
                let int = mchn.get_int(&int).unwrap();
                if int.is_negative() {
                    return fail(mchn);
                }
                int.to_usize()
            }
        }
    };
    // The maximum Skip:
    // If there is a cycle then
    // Skip = Mu + (K + 1) * Lambda, K in 0..sup
    // (for the smallest lambda) else
    // Skip = Mu
    let (skip, a) = {
        let a = a2;
        let (mut power, mut lambda) = (1, 1);
        let mut tortoise = a;
        let mut hare = f(a);
        while tortoise != hare {
            if power == lambda {
                tortoise = hare;
                power *= 2;
                lambda = 0;
            }
            hare = f(hare);
            lambda += 1;
        }
        tortoise = a;
        hare = a;
        for _ in 0..lambda {
            hare = f(hare);
        }
        let mut mu = 0;
        if let Some(max) = max {
            while mu < max && tortoise != hare {
                tortoise = f(tortoise);
                hare = f(hare);
                mu += 1;
            }
            if max <= mu {
                (max, tortoise)
            } else {
                let cell = *mchn.store(tortoise);
                match cell.tag() {
                    cell::Lis => {
                        let nu = max - mu;
                        if nu < lambda {
                            for _ in 0..nu {
                                tortoise = f(tortoise);
                            }
                            (max, tortoise)
                        } else {
                            (mu + lambda, tortoise)
                        }
                    }
                    _ => (mu, tortoise),
                }
            }
        } else {
            while tortoise != hare {
                tortoise = f(tortoise);
                hare = f(hare);
                mu += 1;
            }
            let cell = *mchn.store(tortoise);
            match cell.tag() {
                cell::Lis => (mu + lambda, tortoise),
                _ => (mu, tortoise),
            }
        }
    };
    let a4 = addr::reg(4);
    let cell = {
        let int = mchn.mk_int(isize::try_from(skip).unwrap()).unwrap();
        cell::from_con(con::from_int(int))
    };
    mchn.regs[4] = cell;
    for (z0, z) in [(a0, a4), (a3, a)] {
        mchn.unify(z0, z);
        if mchn.fail {
            break;
        }
    }
    None
}
