use core::cmp::Ordering;

use prolog::{Atom, Flt, Int};

use self::cell::con;
use crate::Machine;
use crate::arity;
use crate::cell;

pub trait MakeFlt<T> {
    fn mk_flt(&mut self, flt: T) -> Result<con::Flt, T>;
}

pub trait MakeInt<T> {
    fn mk_int(&mut self, int: T) -> Result<con::Int, T>;
}

pub trait MakeAtom<T> {
    fn mk_atom(&mut self, atom: T) -> Result<con::Atom, T>;
}

impl MakeFlt<f64> for Machine {
    fn mk_flt(&mut self, flt: f64) -> Result<con::Flt, f64> {
        use con::flt;
        {
            let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1;
            if self.strgs.flts.values.len() >= limit {
                return Err(flt);
            }
            if !flt.is_finite() {
                return Err(flt);
            }
            let flt = Flt::try_from(flt).unwrap();
            // let f = |&i| &self.strgs.flts.values[i].1;
            let i = match self
                .strgs
                .flts
                .indices
                .binary_search_by_key(&&flt, |&i| &self.strgs.flts.values[i].1)
            {
                Ok(i) => self.strgs.flts.indices[i],
                Err(i) => {
                    let j = self.strgs.flts.values.len();
                    self.strgs.flts.indices.insert(i, j);
                    self.strgs.flts.values.push((0, flt));
                    j
                }
            };
            let value = i as cell::Raw;
            let flt = unsafe { flt::from_raw(value as cell::Raw) };
            Ok(flt)
        }
    }
}

impl<'a> MakeFlt<&'a Flt> for Machine {
    fn mk_flt(&mut self, flt: &'a Flt) -> Result<con::Flt, &'a Flt> {
        use con::flt;
        {
            let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1;
            if self.strgs.flts.values.len() >= limit {
                return Err(flt);
            }
            // let f = |&i| &self.strgs.flts.values[i].1;
            let i =
                match self.strgs.flts.indices.binary_search_by_key(&flt, |&i| {
                    &self.strgs.flts.values[i].1
                }) {
                    Ok(i) => self.strgs.flts.indices[i],
                    Err(i) => {
                        let j = self.strgs.flts.values.len();
                        self.strgs.flts.indices.insert(i, j);
                        self.strgs.flts.values.push((0, Flt::clone(flt)));
                        j
                    }
                };
            let value = i as cell::Raw;
            let flt = unsafe { flt::from_raw(value as cell::Raw) };
            Ok(flt)
        }
    }
}

impl MakeFlt<Flt> for Machine {
    fn mk_flt(&mut self, flt: Flt) -> Result<con::Flt, Flt> {
        use con::flt;
        {
            let limit = (1 << (flt::BITS - flt::tag::BITS)) - 1;
            if self.strgs.flts.values.len() >= limit {
                return Err(flt);
            }
            // let f = |&i| &self.strgs.flts.values[i].1;
            let i = match self
                .strgs
                .flts
                .indices
                .binary_search_by_key(&&flt, |&i| &self.strgs.flts.values[i].1)
            {
                Ok(i) => self.strgs.flts.indices[i],
                Err(i) => {
                    let j = self.strgs.flts.values.len();
                    self.strgs.flts.indices.insert(i, j);
                    self.strgs.flts.values.push((0, flt));
                    j
                }
            };
            let value = i as cell::Raw;
            let flt = unsafe { flt::from_raw(value as cell::Raw) };
            Ok(flt)
        }
    }
}

impl MakeInt<isize> for Machine {
    fn mk_int(&mut self, int: isize) -> Result<con::Int, isize> {
        use con::int;

        match con::Int::try_from(int) {
            Ok(int) => Ok(int),
            Err(int) => {
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1;
                if self.strgs.ints.values.len() >= limit {
                    return Err(int);
                }
                // let f = |&i| {
                //     let int0 = &self.strgs.ints.values[i].1;
                //     match int0.to_isize() {
                //         Some(int0) => int0.cmp(&int),
                //         None => match int0 {
                //             int0 if int0.is_negative() => Ordering::Less,
                //             int0 if int0.is_positive() => Ordering::Greater,
                //             _ => unreachable!(),
                //             // _ => unsafe { core::hint::unreachable_unchecked() },
                //         },
                //     }
                // };
                let i = match self.strgs.ints.indices.binary_search_by(|&i| {
                    let int0 = &self.strgs.ints.values[i].1;
                    match int0.to_isize() {
                        Some(int0) => int0.cmp(&int),
                        None => match int0 {
                            int0 if int0.is_negative() => Ordering::Less,
                            int0 if int0.is_positive() => Ordering::Greater,
                            _ => unreachable!(),
                            // _ => unsafe { core::hint::unreachable_unchecked() },
                        },
                    }
                }) {
                    Ok(i) => self.strgs.ints.indices[i],
                    Err(i) => {
                        log::trace!("int: {:?}", int);
                        let j = self.strgs.ints.values.len();
                        self.strgs.ints.indices.insert(i, j);
                        self.strgs.ints.values.push((0, Int::from(int)));
                        j
                    }
                };
                let mut value = i as cell::Raw;
                value = int::Huge as cell::Raw | value << int::tag::BITS;
                let int = unsafe { int::from_raw(value as cell::Raw) };
                Ok(int)
            }
        }
    }
}

impl<'a> MakeInt<&'a Int> for Machine {
    fn mk_int(&mut self, int: &'a Int) -> Result<con::Int, &'a Int> {
        use con::int;

        match int.to_isize() {
            Some(int0) => match self.mk_int(int0) {
                Ok(con) => Ok(con),
                Err(_) => Err(int),
            },
            None => {
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1;
                if self.strgs.ints.values.len() >= limit {
                    return Err(int);
                }
                // let f = |&i| &self.strgs.ints.values[i].1;
                let i = match self
                    .strgs
                    .ints
                    .indices
                    .binary_search_by_key(&int, |&i| {
                        &self.strgs.ints.values[i].1
                    }) {
                    Ok(i) => self.strgs.ints.indices[i],
                    Err(i) => {
                        log::trace!("int: {:?}", int);
                        let j = self.strgs.ints.values.len();
                        self.strgs.ints.indices.insert(i, j);
                        self.strgs.ints.values.push((0, Int::clone(int)));
                        j
                    }
                };
                let mut value = i as cell::Raw;
                value = int::Huge as cell::Raw | value << int::tag::BITS;
                let int = unsafe { int::from_raw(value as cell::Raw) };
                Ok(int)
            }
        }
    }
}

impl MakeInt<Int> for Machine {
    fn mk_int(&mut self, int: Int) -> Result<con::Int, Int> {
        use con::int;

        match int.to_isize() {
            Some(int0) => match self.mk_int(int0) {
                Ok(con) => Ok(con),
                Err(_) => Err(int),
            },
            None => {
                let limit = (1 << (int::BITS - int::tag::BITS)) - 1;
                if self.strgs.ints.values.len() >= limit {
                    return Err(int);
                }
                // let f = |&i| &self.strgs.ints.values[i].1;
                let i = match self
                    .strgs
                    .ints
                    .indices
                    .binary_search_by_key(&&int, |&i| {
                        &self.strgs.ints.values[i].1
                    }) {
                    Ok(i) => self.strgs.ints.indices[i],
                    Err(i) => {
                        log::trace!("int: {:?}", int);
                        let j = self.strgs.ints.values.len();
                        self.strgs.ints.indices.insert(i, j);
                        self.strgs.ints.values.push((0, int));
                        j
                    }
                };
                let mut value = i as cell::Raw;
                value = int::Huge as cell::Raw | value << int::tag::BITS;
                let int = unsafe { int::from_raw(value as cell::Raw) };
                Ok(int)
            }
        }
    }
}

impl<'a> MakeAtom<&'a str> for Machine {
    fn mk_atom(&mut self, atom: &'a str) -> Result<con::Atom, &'a str> {
        use con::atom;

        match atom::Atom::try_from(atom) {
            Ok(atom) => Ok(atom),
            Err(_) => {
                let limit = (1 << (atom::BITS - atom::tag::BITS)) - 1;
                if self.strgs.atoms.values.len() >= limit {
                    return Err(atom);
                }
                // let f = |&i| &*self.strgs.atoms.values[i].1;
                let i = match self
                    .strgs
                    .atoms
                    .indices
                    .binary_search_by_key(&atom, |&i| {
                        &*self.strgs.atoms.values[i].1
                    }) {
                    Ok(i) => self.strgs.atoms.indices[i],
                    Err(i) => {
                        // log::trace!("atom: {:?}", atom);
                        let j = self.strgs.atoms.values.len();
                        self.strgs.atoms.indices.insert(i, j);
                        self.strgs.atoms.values.push((0, Atom::from(atom)));
                        j
                    }
                };
                let value = i as atom::Raw
                    | (atom::Huge as atom::Raw) << atom::len::BITS;
                let atom = unsafe {
                    atom::from_raw((value as cell::Raw) << arity::BITS)
                };
                Ok(atom)
            }
        }
    }
}

impl<'a> MakeAtom<&'a Atom> for Machine {
    fn mk_atom(&mut self, atom: &'a Atom) -> Result<con::Atom, &'a Atom> {
        use con::atom;

        match atom::Atom::try_from(&**atom) {
            Ok(atom) => Ok(atom),
            Err(_) => {
                let limit = (1 << (atom::BITS - atom::tag::BITS)) - 1;
                if self.strgs.atoms.values.len() >= limit {
                    return Err(atom);
                }
                // let f = |&i| &self.strgs.atoms.values[i].1;
                let i = match self
                    .strgs
                    .atoms
                    .indices
                    .binary_search_by_key(&atom, |&i| {
                        &self.strgs.atoms.values[i].1
                    }) {
                    Ok(i) => self.strgs.atoms.indices[i],
                    Err(i) => {
                        // log::trace!("atom: {:?}", atom);
                        let j = self.strgs.atoms.values.len();
                        self.strgs.atoms.indices.insert(i, j);
                        self.strgs.atoms.values.push((0, Atom::clone(atom)));
                        j
                    }
                };
                let value = i as atom::Raw
                    | (atom::Huge as atom::Raw) << atom::len::BITS;
                let atom = unsafe {
                    atom::from_raw((value as cell::Raw) << arity::BITS)
                };
                Ok(atom)
            }
        }
    }
}

impl MakeAtom<Atom> for Machine {
    fn mk_atom(&mut self, atom: Atom) -> Result<con::Atom, Atom> {
        use con::atom;

        match atom::Atom::try_from(&*atom) {
            Ok(atom) => Ok(atom),
            Err(_) => {
                let limit = (1 << (atom::BITS - atom::tag::BITS)) - 1;
                if self.strgs.atoms.values.len() >= limit {
                    return Err(atom);
                }
                // let f = |&i| &self.strgs.atoms.values[i].1;
                let i = match self
                    .strgs
                    .atoms
                    .indices
                    .binary_search_by_key(&&atom, |&i| {
                        &self.strgs.atoms.values[i].1
                    }) {
                    Ok(i) => self.strgs.atoms.indices[i],
                    Err(i) => {
                        // log::trace!("atom: {:?}", atom);
                        let j = self.strgs.atoms.values.len();
                        self.strgs.atoms.indices.insert(i, j);
                        self.strgs.atoms.values.push((0, atom));
                        j
                    }
                };
                let value = i as atom::Raw
                    | (atom::Huge as atom::Raw) << atom::len::BITS;
                let atom = unsafe {
                    atom::from_raw((value as cell::Raw) << arity::BITS)
                };
                Ok(atom)
            }
        }
    }
}

impl Machine {
    pub fn get_flt(&self, flt: &con::flt::Flt) -> Option<&Flt> {
        Some(&self.strgs.flts.values[flt.value() as usize].1)
    }

    pub fn get_int(&self, int: &con::int::Int) -> Option<&Int> {
        use con::int;

        match int.tag() {
            int::Huge => Some(&self.strgs.ints.values[int.value() as usize].1),
            int::Tiny => None,
        }
    }

    pub fn get_atom(&self, atom: &con::atom::Atom) -> Option<&Atom> {
        use con::atom;

        match atom.tag() {
            atom::Huge => {
                Some(&self.strgs.atoms.values[atom.value() as usize].1)
            }
            atom::Tiny => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Machine;

    #[test]
    fn int() {
        let mut mchn = Machine::options().build();
        let int0 = mchn.mk_int(isize::MIN).unwrap();
        let int1 = mchn.mk_int(0).unwrap();
        let int2 = mchn.mk_int(isize::MAX).unwrap();
        let int3 = mchn.mk_int(isize::MIN).unwrap();
        let int4 = mchn.mk_int(0).unwrap();
        let int5 = mchn.mk_int(isize::MAX).unwrap();
        // println!(
        //     "{:?} {:?} {:?} {:?} {:?} {:?}",
        //     (int0.tag(), int0.into_raw()),
        //     (int1.tag(), int1.into_raw()),
        //     (int2.tag(), int2.into_raw()),
        //     (int3.tag(), int3.into_raw()),
        //     (int4.tag(), int4.into_raw()),
        //     (int5.tag(), int5.into_raw())
        // );
        assert!(int0 == int3);
        assert!(int1 == int4);
        assert!(int2 == int5);
    }

    #[test]
    fn atom() {
        let mut mchn = Machine::options().build();
        let atom0 = mchn.mk_atom("").unwrap();
        let atom1 = mchn.mk_atom(".").unwrap();
        let atom2 = mchn.mk_atom("[]").unwrap();
        let atom3 = mchn.mk_atom("hello").unwrap();
        let atom4 = mchn.mk_atom("").unwrap();
        let atom5 = mchn.mk_atom(".").unwrap();
        let atom6 = mchn.mk_atom("[]").unwrap();
        let atom7 = mchn.mk_atom("hello").unwrap();
        assert!(atom0 == atom4);
        assert!(atom1 == atom5);
        assert!(atom2 == atom6);
        assert!(atom3 == atom7);
    }
}
