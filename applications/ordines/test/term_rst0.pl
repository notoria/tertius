:- include("../tester.pl").

test(term_rst0(_A,_A,_A)) :- error(error(instantiation_error,_B), term_rst0(_A,_A,_A)).
test(term_rst0(_A,_A,_B)) :- error(error(instantiation_error,_C), term_rst0(_A,_A,_B)).
test(term_rst0(_A,_B,_A)) :- error(error(instantiation_error,_C), term_rst0(_A,_B,_A)).
test(term_rst0(_A,_B,_B)) :- error(error(instantiation_error,_C), term_rst0(_A,_B,_B)).
test(term_rst0(_A,_B,_C)) :- error(error(instantiation_error,_D), term_rst0(_A,_B,_C)).
test(term_rst0(_A,_A,0)) :- error(error(instantiation_error,_B), term_rst0(_A,_A,0)).
test(term_rst0(_A,_B,0)) :- error(error(instantiation_error,_C), term_rst0(_A,_B,0)).
test(term_rst0(_A,_A,1)) :- error(error(instantiation_error,_B), term_rst0(_A,_A,1)).
test(term_rst0(_A,_B,1)) :- error(error(instantiation_error,_C), term_rst0(_A,_B,1)).
test(term_rst0(_A,_A,2)) :- error(error(instantiation_error,_B), term_rst0(_A,_A,2)).
test(term_rst0(_A,_B,2)) :- error(error(instantiation_error,_C), term_rst0(_A,_B,2)).
test(term_rst0(_A,_A,'.')) :- error(error(instantiation_error,_B), term_rst0(_A,_A,'.')).
test(term_rst0(_A,_B,'.')) :- error(error(instantiation_error,_C), term_rst0(_A,_B,'.')).
test(term_rst0(_A,_A,'.'(_A))) :- error(error(instantiation_error,_B), term_rst0(_A,_A,'.'(_A))).
test(term_rst0(_A,_A,'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(_A,_A,'.'(_B))).
test(term_rst0(_A,_B,'.'(_A))) :- error(error(instantiation_error,_C), term_rst0(_A,_B,'.'(_A))).
test(term_rst0(_A,_B,'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(_A,_B,'.'(_B))).
test(term_rst0(_A,_B,'.'(_C))) :- error(error(instantiation_error,_D), term_rst0(_A,_B,'.'(_C))).
test(term_rst0(_A,_A,[_A|_A])) :- error(error(instantiation_error,_B), term_rst0(_A,_A,[_A|_A])).
test(term_rst0(_A,_A,[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,_A,[_A|_B])).
test(term_rst0(_A,_A,[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,_A,[_B|_A])).
test(term_rst0(_A,_A,[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,_A,[_B|_B])).
test(term_rst0(_A,_A,[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,_A,[_B|_C])).
test(term_rst0(_A,_B,[_A|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,_B,[_A|_A])).
test(term_rst0(_A,_B,[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,_B,[_A|_B])).
test(term_rst0(_A,_B,[_A|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,_B,[_A|_C])).
test(term_rst0(_A,_B,[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,_B,[_B|_A])).
test(term_rst0(_A,_B,[_C|_A])) :- error(error(instantiation_error,_D), term_rst0(_A,_B,[_C|_A])).
test(term_rst0(_A,_B,[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,_B,[_B|_B])).
test(term_rst0(_A,_B,[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,_B,[_B|_C])).
test(term_rst0(_A,_B,[_C|_B])) :- error(error(instantiation_error,_D), term_rst0(_A,_B,[_C|_B])).
test(term_rst0(_A,_B,[_C|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,_B,[_C|_C])).
test(term_rst0(_A,_B,[_C|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,_B,[_C|_D])).
test(term_rst0(_A,0,_B)) :- false(term_rst0(_A,0,_B)).
test(term_rst0(_A,1,_B)) :- false(term_rst0(_A,1,_B)).
test(term_rst0(_A,2,_B)) :- false(term_rst0(_A,2,_B)).
test(term_rst0(_A,'.',_B)) :- false(term_rst0(_A,'.',_B)).
test(term_rst0(_A,'.'(_A),_A)) :- error(error(instantiation_error,_B), term_rst0(_A,'.'(_A),_A)).
test(term_rst0(_A,'.'(_A),_B)) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_A),_B)).
test(term_rst0(_A,'.'(_B),_A)) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),_A)).
test(term_rst0(_A,'.'(_B),_B)) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),_B)).
test(term_rst0(_A,'.'(_B),_C)) :- error(error(instantiation_error,_D), term_rst0(_A,'.'(_B),_C)).
test(term_rst0(_A,'.'(_A),0)) :- error(error(instantiation_error,_B), term_rst0(_A,'.'(_A),0)).
test(term_rst0(_A,'.'(_B),0)) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),0)).
test(term_rst0(_A,'.'(_A),1)) :- error(error(instantiation_error,_B), term_rst0(_A,'.'(_A),1)).
test(term_rst0(_A,'.'(_B),1)) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),1)).
test(term_rst0(_A,'.'(_A),2)) :- error(error(instantiation_error,_B), term_rst0(_A,'.'(_A),2)).
test(term_rst0(_A,'.'(_B),2)) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),2)).
test(term_rst0(_A,'.'(_A),'.')) :- error(error(instantiation_error,_B), term_rst0(_A,'.'(_A),'.')).
test(term_rst0(_A,'.'(_B),'.')) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),'.')).
test(term_rst0(_A,'.'(_A),'.'(_A))) :- error(error(instantiation_error,_B), term_rst0(_A,'.'(_A),'.'(_A))).
test(term_rst0(_A,'.'(_A),'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_A),'.'(_B))).
test(term_rst0(_A,'.'(_B),'.'(_A))) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),'.'(_A))).
test(term_rst0(_A,'.'(_B),'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),'.'(_B))).
test(term_rst0(_A,'.'(_B),'.'(_C))) :- error(error(instantiation_error,_D), term_rst0(_A,'.'(_B),'.'(_C))).
test(term_rst0(_A,'.'(_A),[_A|_A])) :- error(error(instantiation_error,_B), term_rst0(_A,'.'(_A),[_A|_A])).
test(term_rst0(_A,'.'(_A),[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_A),[_A|_B])).
test(term_rst0(_A,'.'(_A),[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_A),[_B|_A])).
test(term_rst0(_A,'.'(_A),[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_A),[_B|_B])).
test(term_rst0(_A,'.'(_A),[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,'.'(_A),[_B|_C])).
test(term_rst0(_A,'.'(_B),[_A|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),[_A|_A])).
test(term_rst0(_A,'.'(_B),[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),[_A|_B])).
test(term_rst0(_A,'.'(_B),[_A|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,'.'(_B),[_A|_C])).
test(term_rst0(_A,'.'(_B),[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),[_B|_A])).
test(term_rst0(_A,'.'(_B),[_C|_A])) :- error(error(instantiation_error,_D), term_rst0(_A,'.'(_B),[_C|_A])).
test(term_rst0(_A,'.'(_B),[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,'.'(_B),[_B|_B])).
test(term_rst0(_A,'.'(_B),[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,'.'(_B),[_B|_C])).
test(term_rst0(_A,'.'(_B),[_C|_B])) :- error(error(instantiation_error,_D), term_rst0(_A,'.'(_B),[_C|_B])).
test(term_rst0(_A,'.'(_B),[_C|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,'.'(_B),[_C|_C])).
test(term_rst0(_A,'.'(_B),[_C|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,'.'(_B),[_C|_D])).
test(term_rst0(_A,[_A|_A],_A)) :- error(error(instantiation_error,_B), term_rst0(_A,[_A|_A],_A)).
test(term_rst0(_A,[_A|_A],_B)) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_A],_B)).
test(term_rst0(_A,[_A|_B],_A)) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],_A)).
test(term_rst0(_A,[_A|_B],_B)) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],_B)).
test(term_rst0(_A,[_A|_B],_C)) :- error(error(instantiation_error,_D), term_rst0(_A,[_A|_B],_C)).
test(term_rst0(_A,[_B|_A],_A)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],_A)).
test(term_rst0(_A,[_B|_A],_B)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],_B)).
test(term_rst0(_A,[_B|_A],_C)) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_A],_C)).
test(term_rst0(_A,[_B|_B],_A)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],_A)).
test(term_rst0(_A,[_B|_C],_A)) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],_A)).
test(term_rst0(_A,[_B|_B],_B)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],_B)).
test(term_rst0(_A,[_B|_B],_C)) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_B],_C)).
test(term_rst0(_A,[_B|_C],_B)) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],_B)).
test(term_rst0(_A,[_B|_C],_C)) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],_C)).
test(term_rst0(_A,[_B|_C],_D)) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],_D)).
test(term_rst0(_A,[_A|_A],0)) :- error(error(instantiation_error,_B), term_rst0(_A,[_A|_A],0)).
test(term_rst0(_A,[_A|_B],0)) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],0)).
test(term_rst0(_A,[_B|_A],0)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],0)).
test(term_rst0(_A,[_B|_B],0)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],0)).
test(term_rst0(_A,[_B|_C],0)) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],0)).
test(term_rst0(_A,[_A|_A],1)) :- error(error(instantiation_error,_B), term_rst0(_A,[_A|_A],1)).
test(term_rst0(_A,[_A|_B],1)) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],1)).
test(term_rst0(_A,[_B|_A],1)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],1)).
test(term_rst0(_A,[_B|_B],1)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],1)).
test(term_rst0(_A,[_B|_C],1)) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],1)).
test(term_rst0(_A,[_A|_A],2)) :- error(error(instantiation_error,_B), term_rst0(_A,[_A|_A],2)).
test(term_rst0(_A,[_A|_B],2)) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],2)).
test(term_rst0(_A,[_B|_A],2)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],2)).
test(term_rst0(_A,[_B|_B],2)) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],2)).
test(term_rst0(_A,[_B|_C],2)) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],2)).
test(term_rst0(_A,[_A|_A],'.')) :- error(error(instantiation_error,_B), term_rst0(_A,[_A|_A],'.')).
test(term_rst0(_A,[_A|_B],'.')) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],'.')).
test(term_rst0(_A,[_B|_A],'.')) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],'.')).
test(term_rst0(_A,[_B|_B],'.')) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],'.')).
test(term_rst0(_A,[_B|_C],'.')) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],'.')).
test(term_rst0(_A,[_A|_A],'.'(_A))) :- error(error(instantiation_error,_B), term_rst0(_A,[_A|_A],'.'(_A))).
test(term_rst0(_A,[_A|_A],'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_A],'.'(_B))).
test(term_rst0(_A,[_A|_B],'.'(_A))) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],'.'(_A))).
test(term_rst0(_A,[_A|_B],'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],'.'(_B))).
test(term_rst0(_A,[_A|_B],'.'(_C))) :- error(error(instantiation_error,_D), term_rst0(_A,[_A|_B],'.'(_C))).
test(term_rst0(_A,[_B|_A],'.'(_A))) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],'.'(_A))).
test(term_rst0(_A,[_B|_A],'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],'.'(_B))).
test(term_rst0(_A,[_B|_A],'.'(_C))) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_A],'.'(_C))).
test(term_rst0(_A,[_B|_B],'.'(_A))) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],'.'(_A))).
test(term_rst0(_A,[_B|_C],'.'(_A))) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],'.'(_A))).
test(term_rst0(_A,[_B|_B],'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],'.'(_B))).
test(term_rst0(_A,[_B|_B],'.'(_C))) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_B],'.'(_C))).
test(term_rst0(_A,[_B|_C],'.'(_B))) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],'.'(_B))).
test(term_rst0(_A,[_B|_C],'.'(_C))) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],'.'(_C))).
test(term_rst0(_A,[_B|_C],'.'(_D))) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],'.'(_D))).
test(term_rst0(_A,[_A|_A],[_A|_A])) :- error(error(instantiation_error,_B), term_rst0(_A,[_A|_A],[_A|_A])).
test(term_rst0(_A,[_A|_A],[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_A],[_A|_B])).
test(term_rst0(_A,[_A|_A],[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_A],[_B|_A])).
test(term_rst0(_A,[_A|_A],[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_A],[_B|_B])).
test(term_rst0(_A,[_A|_A],[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_A|_A],[_B|_C])).
test(term_rst0(_A,[_A|_B],[_A|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],[_A|_A])).
test(term_rst0(_A,[_A|_B],[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],[_A|_B])).
test(term_rst0(_A,[_A|_B],[_A|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_A|_B],[_A|_C])).
test(term_rst0(_A,[_A|_B],[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],[_B|_A])).
test(term_rst0(_A,[_A|_B],[_C|_A])) :- error(error(instantiation_error,_D), term_rst0(_A,[_A|_B],[_C|_A])).
test(term_rst0(_A,[_A|_B],[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,[_A|_B],[_B|_B])).
test(term_rst0(_A,[_A|_B],[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_A|_B],[_B|_C])).
test(term_rst0(_A,[_A|_B],[_C|_B])) :- error(error(instantiation_error,_D), term_rst0(_A,[_A|_B],[_C|_B])).
test(term_rst0(_A,[_A|_B],[_C|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_A|_B],[_C|_C])).
test(term_rst0(_A,[_A|_B],[_C|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,[_A|_B],[_C|_D])).
test(term_rst0(_A,[_B|_A],[_A|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],[_A|_A])).
test(term_rst0(_A,[_B|_A],[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],[_A|_B])).
test(term_rst0(_A,[_B|_A],[_A|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_A],[_A|_C])).
test(term_rst0(_A,[_B|_A],[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],[_B|_A])).
test(term_rst0(_A,[_B|_A],[_C|_A])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_A],[_C|_A])).
test(term_rst0(_A,[_B|_A],[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_A],[_B|_B])).
test(term_rst0(_A,[_B|_A],[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_A],[_B|_C])).
test(term_rst0(_A,[_B|_A],[_C|_B])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_A],[_C|_B])).
test(term_rst0(_A,[_B|_A],[_C|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_A],[_C|_C])).
test(term_rst0(_A,[_B|_A],[_C|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_A],[_C|_D])).
test(term_rst0(_A,[_B|_B],[_A|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],[_A|_A])).
test(term_rst0(_A,[_B|_C],[_A|_A])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_A|_A])).
test(term_rst0(_A,[_B|_B],[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],[_A|_B])).
test(term_rst0(_A,[_B|_B],[_A|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_B],[_A|_C])).
test(term_rst0(_A,[_B|_C],[_A|_B])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_A|_B])).
test(term_rst0(_A,[_B|_C],[_A|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_A|_C])).
test(term_rst0(_A,[_B|_C],[_A|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],[_A|_D])).
test(term_rst0(_A,[_B|_B],[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],[_B|_A])).
test(term_rst0(_A,[_B|_B],[_C|_A])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_B],[_C|_A])).
test(term_rst0(_A,[_B|_C],[_B|_A])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_B|_A])).
test(term_rst0(_A,[_B|_C],[_C|_A])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_C|_A])).
test(term_rst0(_A,[_B|_C],[_D|_A])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],[_D|_A])).
test(term_rst0(_A,[_B|_B],[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(_A,[_B|_B],[_B|_B])).
test(term_rst0(_A,[_B|_B],[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_B],[_B|_C])).
test(term_rst0(_A,[_B|_B],[_C|_B])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_B],[_C|_B])).
test(term_rst0(_A,[_B|_B],[_C|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_B],[_C|_C])).
test(term_rst0(_A,[_B|_B],[_C|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_B],[_C|_D])).
test(term_rst0(_A,[_B|_C],[_B|_B])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_B|_B])).
test(term_rst0(_A,[_B|_C],[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_B|_C])).
test(term_rst0(_A,[_B|_C],[_B|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],[_B|_D])).
test(term_rst0(_A,[_B|_C],[_C|_B])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_C|_B])).
test(term_rst0(_A,[_B|_C],[_D|_B])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],[_D|_B])).
test(term_rst0(_A,[_B|_C],[_C|_C])) :- error(error(instantiation_error,_D), term_rst0(_A,[_B|_C],[_C|_C])).
test(term_rst0(_A,[_B|_C],[_C|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],[_C|_D])).
test(term_rst0(_A,[_B|_C],[_D|_C])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],[_D|_C])).
test(term_rst0(_A,[_B|_C],[_D|_D])) :- error(error(instantiation_error,_E), term_rst0(_A,[_B|_C],[_D|_D])).
test(term_rst0(_A,[_B|_C],[_D|_E])) :- error(error(instantiation_error,_F), term_rst0(_A,[_B|_C],[_D|_E])).
test(term_rst0(0,_A,_A)) :- error(error(instantiation_error,_B), term_rst0(0,_A,_A)).
test(term_rst0(0,_A,_B)) :- error(error(instantiation_error,_C), term_rst0(0,_A,_B)).
test(term_rst0(0,_A,0)) :- error(error(instantiation_error,_B), term_rst0(0,_A,0)).
test(term_rst0(0,_A,1)) :- error(error(instantiation_error,_B), term_rst0(0,_A,1)).
test(term_rst0(0,_A,2)) :- error(error(instantiation_error,_B), term_rst0(0,_A,2)).
test(term_rst0(0,_A,'.')) :- error(error(instantiation_error,_B), term_rst0(0,_A,'.')).
test(term_rst0(0,_A,'.'(_A))) :- error(error(instantiation_error,_B), term_rst0(0,_A,'.'(_A))).
test(term_rst0(0,_A,'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(0,_A,'.'(_B))).
test(term_rst0(0,_A,[_A|_A])) :- error(error(instantiation_error,_B), term_rst0(0,_A,[_A|_A])).
test(term_rst0(0,_A,[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(0,_A,[_A|_B])).
test(term_rst0(0,_A,[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(0,_A,[_B|_A])).
test(term_rst0(0,_A,[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(0,_A,[_B|_B])).
test(term_rst0(0,_A,[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(0,_A,[_B|_C])).
test(term_rst0(0,'.'(_A),_B)) :- true(term_rst0(0,'.'(_C),'.'(_D)), term_rst0(0,'.'(_A),_B)).
test(term_rst0(0,'.'(_A),0)) :- false(term_rst0(0,'.'(_A),0)).
test(term_rst0(0,'.'(_A),1)) :- false(term_rst0(0,'.'(_A),1)).
test(term_rst0(0,'.'(_A),2)) :- false(term_rst0(0,'.'(_A),2)).
test(term_rst0(0,'.'(_A),'.')) :- false(term_rst0(0,'.'(_A),'.')).
test(term_rst0(0,'.'(_A),[_B|_C])) :- false(term_rst0(0,'.'(_A),[_B|_C])).
test(term_rst0(0,[_A|_B],_B)) :- false(term_rst0(0,[_A|_B],_B)).
test(term_rst0(0,[_A|_B],_C)) :- true(term_rst0(0,[_D|_E],[_F|_E]), term_rst0(0,[_A|_B],_C)).
test(term_rst0(0,[_A|_B],0)) :- false(term_rst0(0,[_A|_B],0)).
test(term_rst0(0,[_A|_B],1)) :- false(term_rst0(0,[_A|_B],1)).
test(term_rst0(0,[_A|_B],2)) :- false(term_rst0(0,[_A|_B],2)).
test(term_rst0(0,[_A|_B],'.')) :- false(term_rst0(0,[_A|_B],'.')).
test(term_rst0(0,[_A|_B],'.'(_C))) :- false(term_rst0(0,[_A|_B],'.'(_C))).
test(term_rst0(1,_A,_A)) :- error(error(instantiation_error,_B), term_rst0(1,_A,_A)).
test(term_rst0(1,_A,_B)) :- error(error(instantiation_error,_C), term_rst0(1,_A,_B)).
test(term_rst0(1,_A,0)) :- error(error(instantiation_error,_B), term_rst0(1,_A,0)).
test(term_rst0(1,_A,1)) :- error(error(instantiation_error,_B), term_rst0(1,_A,1)).
test(term_rst0(1,_A,2)) :- error(error(instantiation_error,_B), term_rst0(1,_A,2)).
test(term_rst0(1,_A,'.')) :- error(error(instantiation_error,_B), term_rst0(1,_A,'.')).
test(term_rst0(1,_A,'.'(_A))) :- error(error(instantiation_error,_B), term_rst0(1,_A,'.'(_A))).
test(term_rst0(1,_A,'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(1,_A,'.'(_B))).
test(term_rst0(1,_A,[_A|_A])) :- error(error(instantiation_error,_B), term_rst0(1,_A,[_A|_A])).
test(term_rst0(1,_A,[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(1,_A,[_A|_B])).
test(term_rst0(1,_A,[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(1,_A,[_B|_A])).
test(term_rst0(1,_A,[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(1,_A,[_B|_B])).
test(term_rst0(1,_A,[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(1,_A,[_B|_C])).
test(term_rst0(1,'.'(_A),_B)) :- false(term_rst0(1,'.'(_A),_B)).
test(term_rst0(1,[_A|_B],_A)) :- false(term_rst0(1,[_A|_B],_A)).
test(term_rst0(1,[_A|_B],_C)) :- true(term_rst0(1,[_D|_E],[_D|_F]), term_rst0(1,[_A|_B],_C)).
test(term_rst0(1,[_A|_B],0)) :- false(term_rst0(1,[_A|_B],0)).
test(term_rst0(1,[_A|_B],1)) :- false(term_rst0(1,[_A|_B],1)).
test(term_rst0(1,[_A|_B],2)) :- false(term_rst0(1,[_A|_B],2)).
test(term_rst0(1,[_A|_B],'.')) :- false(term_rst0(1,[_A|_B],'.')).
test(term_rst0(1,[_A|_B],'.'(_C))) :- false(term_rst0(1,[_A|_B],'.'(_C))).
test(term_rst0(2,_A,_A)) :- error(error(instantiation_error,_B), term_rst0(2,_A,_A)).
test(term_rst0(2,_A,_B)) :- error(error(instantiation_error,_C), term_rst0(2,_A,_B)).
test(term_rst0(2,_A,0)) :- error(error(instantiation_error,_B), term_rst0(2,_A,0)).
test(term_rst0(2,_A,1)) :- error(error(instantiation_error,_B), term_rst0(2,_A,1)).
test(term_rst0(2,_A,2)) :- error(error(instantiation_error,_B), term_rst0(2,_A,2)).
test(term_rst0(2,_A,'.')) :- error(error(instantiation_error,_B), term_rst0(2,_A,'.')).
test(term_rst0(2,_A,'.'(_A))) :- error(error(instantiation_error,_B), term_rst0(2,_A,'.'(_A))).
test(term_rst0(2,_A,'.'(_B))) :- error(error(instantiation_error,_C), term_rst0(2,_A,'.'(_B))).
test(term_rst0(2,_A,[_A|_A])) :- error(error(instantiation_error,_B), term_rst0(2,_A,[_A|_A])).
test(term_rst0(2,_A,[_A|_B])) :- error(error(instantiation_error,_C), term_rst0(2,_A,[_A|_B])).
test(term_rst0(2,_A,[_B|_A])) :- error(error(instantiation_error,_C), term_rst0(2,_A,[_B|_A])).
test(term_rst0(2,_A,[_B|_B])) :- error(error(instantiation_error,_C), term_rst0(2,_A,[_B|_B])).
test(term_rst0(2,_A,[_B|_C])) :- error(error(instantiation_error,_D), term_rst0(2,_A,[_B|_C])).
test(term_rst0(2,'.'(_A),_B)) :- false(term_rst0(2,'.'(_A),_B)).
test(term_rst0(2,[_A|_B],_C)) :- false(term_rst0(2,[_A|_B],_C)).
test(term_rst0('.',_A,_B)) :- false(term_rst0('.',_A,_B)).
test(term_rst0('.'(_A),_B,_C)) :- false(term_rst0('.'(_A),_B,_C)).
test(term_rst0([_A|_B],_C,_D)) :- false(term_rst0([_A|_B],_C,_D)).
