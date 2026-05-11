:- include("../tester.pl").

test(atom_chars(_A,_A)) :- error(error(instantiation_error,_B), atom_chars(_A,_A)).
test(atom_chars(_A,_B)) :- error(error(instantiation_error,_C), atom_chars(_A,_B)).
test(atom_chars(_A,0)) :- false(atom_chars(_A,0)).
test(atom_chars(_A,[])) :- true(atom_chars('',[]), atom_chars(_A,[])).
test(atom_chars(_A,'.')) :- false(atom_chars(_A,'.')).
test(atom_chars(_A,..)) :- false(atom_chars(_A,..)).
test(atom_chars(_A,'.'(_B))) :- false(atom_chars(_A,'.'(_B))).
test(atom_chars(_A,[_A|_A])) :- error(error(instantiation_error,_B), atom_chars(_A,[_A|_A])).
test(atom_chars(_A,[_A|_B])) :- error(error(instantiation_error,_C), atom_chars(_A,[_A|_B])).
test(atom_chars(_A,[_B|_A])) :- error(error(instantiation_error,_C), atom_chars(_A,[_B|_A])).
test(atom_chars(_A,[_B|_B])) :- error(error(instantiation_error,_C), atom_chars(_A,[_B|_B])).
test(atom_chars(_A,[_B|_C])) :- error(error(instantiation_error,_D), atom_chars(_A,[_B|_C])).
test(atom_chars(_A,['.'])) :- true(atom_chars('.',['.']), atom_chars(_A,['.'])).
test(atom_chars(_A,['.',_A|_A])) :- error(error(instantiation_error,_B), atom_chars(_A,['.',_A|_A])).
test(atom_chars(_A,['.',_A|_B])) :- error(error(instantiation_error,_C), atom_chars(_A,['.',_A|_B])).
test(atom_chars(_A,['.',_B|_A])) :- error(error(instantiation_error,_C), atom_chars(_A,['.',_B|_A])).
test(atom_chars(_A,['.',_B|_B])) :- error(error(instantiation_error,_C), atom_chars(_A,['.',_B|_B])).
test(atom_chars(_A,['.',_B|_C])) :- error(error(instantiation_error,_D), atom_chars(_A,['.',_B|_C])).
test(atom_chars(0,_A)) :- false(atom_chars(0,_A)).
test(atom_chars([],_A)) :- true(atom_chars([],['[',']']), atom_chars([],_A)).
test(atom_chars([],[])) :- false(atom_chars([],[])).
test(atom_chars([],[_A|_A])) :- false(atom_chars([],[_A|_A])).
test(atom_chars('.',_A)) :- true(atom_chars('.',['.']), atom_chars('.',_A)).
test(atom_chars('.',[])) :- false(atom_chars('.',[])).
test(atom_chars('.',[_A|_A])) :- false(atom_chars('.',[_A|_A])).
test(atom_chars(..,_A)) :- true(atom_chars(..,['.','.']), atom_chars(..,_A)).
test(atom_chars(..,[])) :- false(atom_chars(..,[])).
test(atom_chars(..,[_A|_A])) :- false(atom_chars(..,[_A|_A])).
test(atom_chars('.'(_A),_B)) :- false(atom_chars('.'(_A),_B)).
test(atom_chars([_A|_B],_C)) :- false(atom_chars([_A|_B],_C)).
