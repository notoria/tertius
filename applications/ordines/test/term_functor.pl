:- include("../tester.pl").

test(term_functor(_A,_A,_A)) :- error(error(instantiation_error,_B), term_functor(_A,_A,_A)).
test(term_functor(_A,_A,_B)) :- error(error(instantiation_error,_C), term_functor(_A,_A,_B)).
test(term_functor(_A,_B,_A)) :- error(error(instantiation_error,_C), term_functor(_A,_B,_A)).
test(term_functor(_A,_B,_B)) :- error(error(instantiation_error,_C), term_functor(_A,_B,_B)).
test(term_functor(_A,_B,_C)) :- error(error(instantiation_error,_D), term_functor(_A,_B,_C)).
test(term_functor(_A,_A,0)) :- error(error(instantiation_error,_B), term_functor(_A,_A,0)).
test(term_functor(_A,_B,0)) :- error(error(instantiation_error,_C), term_functor(_A,_B,0)).
test(term_functor(_A,_A,1)) :- error(error(instantiation_error,_B), term_functor(_A,_A,1)).
test(term_functor(_A,_B,1)) :- error(error(instantiation_error,_C), term_functor(_A,_B,1)).
test(term_functor(_A,_A,2)) :- error(error(instantiation_error,_B), term_functor(_A,_A,2)).
test(term_functor(_A,_B,2)) :- error(error(instantiation_error,_C), term_functor(_A,_B,2)).
test(term_functor(_A,_B,'.')) :- false(term_functor(_A,_B,'.')).
test(term_functor(_A,_B,'.'(_C))) :- false(term_functor(_A,_B,'.'(_C))).
test(term_functor(_A,_B,[_C|_D])) :- false(term_functor(_A,_B,[_C|_D])).
test(term_functor(_A,0,_A)) :- error(error(instantiation_error,_B), term_functor(_A,0,_A)).
test(term_functor(_A,0,_B)) :- error(error(instantiation_error,_C), term_functor(_A,0,_B)).
test(term_functor(_A,0,0)) :- true(term_functor(0,0,0), term_functor(_A,0,0)).
test(term_functor(_A,0,1)) :- false(term_functor(_A,0,1)).
test(term_functor(_A,0,2)) :- false(term_functor(_A,0,2)).
test(term_functor(_A,1,_A)) :- error(error(instantiation_error,_B), term_functor(_A,1,_A)).
test(term_functor(_A,1,_B)) :- error(error(instantiation_error,_C), term_functor(_A,1,_B)).
test(term_functor(_A,1,0)) :- true(term_functor(1,1,0), term_functor(_A,1,0)).
test(term_functor(_A,1,1)) :- false(term_functor(_A,1,1)).
test(term_functor(_A,1,2)) :- false(term_functor(_A,1,2)).
test(term_functor(_A,2,_A)) :- error(error(instantiation_error,_B), term_functor(_A,2,_A)).
test(term_functor(_A,2,_B)) :- error(error(instantiation_error,_C), term_functor(_A,2,_B)).
test(term_functor(_A,2,0)) :- true(term_functor(2,2,0), term_functor(_A,2,0)).
test(term_functor(_A,2,1)) :- false(term_functor(_A,2,1)).
test(term_functor(_A,2,2)) :- false(term_functor(_A,2,2)).
test(term_functor(_A,'.',_A)) :- error(error(instantiation_error,_B), term_functor(_A,'.',_A)).
test(term_functor(_A,'.',_B)) :- error(error(instantiation_error,_C), term_functor(_A,'.',_B)).
test(term_functor(_A,'.',0)) :- true(term_functor('.','.',0), term_functor(_A,'.',0)).
test(term_functor(_A,'.',1)) :- true(term_functor('.'(_B),'.',1), term_functor(_A,'.',1)).
test(term_functor(_A,'.',2)) :- true(term_functor([_B|_C],'.',2), term_functor(_A,'.',2)).
test(term_functor(_A,'.'(_B),_C)) :- false(term_functor(_A,'.'(_B),_C)).
test(term_functor(_A,[_B|_C],_D)) :- false(term_functor(_A,[_B|_C],_D)).
test(term_functor(0,_A,_B)) :- true(term_functor(0,0,0), term_functor(0,_A,_B)).
test(term_functor(0,_A,1)) :- false(term_functor(0,_A,1)).
test(term_functor(0,_A,2)) :- false(term_functor(0,_A,2)).
test(term_functor(0,1,_A)) :- false(term_functor(0,1,_A)).
test(term_functor(0,2,_A)) :- false(term_functor(0,2,_A)).
test(term_functor(0,'.',_A)) :- false(term_functor(0,'.',_A)).
test(term_functor(1,_A,_A)) :- false(term_functor(1,_A,_A)).
test(term_functor(1,_A,_B)) :- true(term_functor(1,1,0), term_functor(1,_A,_B)).
test(term_functor(1,_A,1)) :- false(term_functor(1,_A,1)).
test(term_functor(1,_A,2)) :- false(term_functor(1,_A,2)).
test(term_functor(1,0,_A)) :- false(term_functor(1,0,_A)).
test(term_functor(1,2,_A)) :- false(term_functor(1,2,_A)).
test(term_functor(1,'.',_A)) :- false(term_functor(1,'.',_A)).
test(term_functor(2,_A,_A)) :- false(term_functor(2,_A,_A)).
test(term_functor(2,_A,_B)) :- true(term_functor(2,2,0), term_functor(2,_A,_B)).
test(term_functor(2,_A,1)) :- false(term_functor(2,_A,1)).
test(term_functor(2,_A,2)) :- false(term_functor(2,_A,2)).
test(term_functor(2,0,_A)) :- false(term_functor(2,0,_A)).
test(term_functor(2,1,_A)) :- false(term_functor(2,1,_A)).
test(term_functor(2,'.',_A)) :- false(term_functor(2,'.',_A)).
test(term_functor('.',_A,_A)) :- false(term_functor('.',_A,_A)).
test(term_functor('.',_A,_B)) :- true(term_functor('.','.',0), term_functor('.',_A,_B)).
test(term_functor('.',_A,1)) :- false(term_functor('.',_A,1)).
test(term_functor('.',_A,2)) :- false(term_functor('.',_A,2)).
test(term_functor('.',0,_A)) :- false(term_functor('.',0,_A)).
test(term_functor('.',1,_A)) :- false(term_functor('.',1,_A)).
test(term_functor('.',2,_A)) :- false(term_functor('.',2,_A)).
test(term_functor('.'(_A),_B,_B)) :- false(term_functor('.'(_A),_B,_B)).
test(term_functor('.'(_A),_B,_C)) :- true(term_functor('.'(_D),'.',1), term_functor('.'(_A),_B,_C)).
test(term_functor('.'(_A),_B,0)) :- false(term_functor('.'(_A),_B,0)).
test(term_functor('.'(_A),_B,2)) :- false(term_functor('.'(_A),_B,2)).
test(term_functor('.'(_A),0,_B)) :- false(term_functor('.'(_A),0,_B)).
test(term_functor('.'(_A),1,_B)) :- false(term_functor('.'(_A),1,_B)).
test(term_functor('.'(_A),2,_B)) :- false(term_functor('.'(_A),2,_B)).
test(term_functor([_A|_B],_C,_C)) :- false(term_functor([_A|_B],_C,_C)).
test(term_functor([_A|_B],_C,_D)) :- true(term_functor([_E|_F],'.',2), term_functor([_A|_B],_C,_D)).
test(term_functor([_A|_B],_C,0)) :- false(term_functor([_A|_B],_C,0)).
test(term_functor([_A|_B],_C,1)) :- false(term_functor([_A|_B],_C,1)).
test(term_functor([_A|_B],0,_C)) :- false(term_functor([_A|_B],0,_C)).
test(term_functor([_A|_B],1,_C)) :- false(term_functor([_A|_B],1,_C)).
test(term_functor([_A|_B],2,_C)) :- false(term_functor([_A|_B],2,_C)).
