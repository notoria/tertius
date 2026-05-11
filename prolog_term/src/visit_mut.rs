use crate::{Atom, Constant, Flt, Int, Term, Var};

pub trait VisitorMut {
    fn visit_term(&mut self, term: &mut Term) {
        visit_term(self, term)
    }
    fn visit_variable(&mut self, _name: &mut Var) {}
    fn visit_atomic(&mut self, constant: &mut Constant) {
        visit_atomic(self, constant)
    }
    fn visit_flt(&mut self, _flt: &mut Flt) {}
    fn visit_int(&mut self, _int: &mut Int) {}
    fn visit_atom(&mut self, _name: &mut Atom) {}
}

fn visit_term<V>(visitor: &mut V, term: &mut Term)
where
    V: VisitorMut + ?Sized,
{
    match term {
        Term::Variable(name) => visitor.visit_variable(name),
        Term::Atomic(constant) => visitor.visit_atomic(constant),
        Term::Compound(name, args) => {
            visitor.visit_atom(name);
            args.iter_mut().for_each(|term| visitor.visit_term(term));
        }
    }
}

fn visit_atomic<V>(visitor: &mut V, constant: &mut Constant)
where
    V: VisitorMut + ?Sized,
{
    match constant {
        Constant::Flt(flt) => visitor.visit_flt(flt),
        Constant::Int(int) => visitor.visit_int(int),
        Constant::Atom(atom) => visitor.visit_atom(atom),
    }
}
