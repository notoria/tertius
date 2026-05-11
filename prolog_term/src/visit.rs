use crate::{Atom, Constant, Flt, Int, Term, Var};

pub trait Visitor<'term> {
    fn visit_term(&mut self, term: &'term Term) {
        visit_term(self, term)
    }
    fn visit_variable(&mut self, _name: &'term Var) {}
    fn visit_atomic(&mut self, constant: &'term Constant) {
        visit_atomic(self, constant)
    }
    fn visit_flt(&mut self, _flt: &'term Flt) {}
    fn visit_int(&mut self, _int: &'term Int) {}
    fn visit_atom(&mut self, _name: &'term Atom) {}
}

fn visit_term<'term, V>(visitor: &mut V, term: &'term Term)
where
    V: Visitor<'term> + ?Sized,
{
    match term {
        Term::Variable(name) => visitor.visit_variable(name),
        Term::Atomic(constant) => visitor.visit_atomic(constant),
        Term::Compound(name, args) => {
            visitor.visit_atom(name); // Does it make sense?
            args.iter().for_each(|term| visitor.visit_term(term));
        }
    }
}

fn visit_atomic<'term, V>(visitor: &mut V, constant: &'term Constant)
where
    V: Visitor<'term> + ?Sized,
{
    match constant {
        Constant::Flt(flt) => visitor.visit_flt(flt),
        Constant::Int(int) => visitor.visit_int(int),
        Constant::Atom(atom) => visitor.visit_atom(atom),
    }
}
