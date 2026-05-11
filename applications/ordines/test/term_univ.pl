:- include("../tester.pl").

test(_A=.._A) :- error(error(instantiation_error,_B), _A=.._A).
test(_A=.._B) :- error(error(instantiation_error,_C), _A=.._B).
test(_A=..0) :- false(_A=..0).
test(_A=..[]) :- false(_A=..[]).
test(_A=..'.') :- false(_A=..'.').
test(_A=..'.'(_B)) :- false(_A=..'.'(_B)).
test(_A=..[_A|_A]) :- error(error(instantiation_error,_B), _A=..[_A|_A]).
test(_A=..[_A|_B]) :- error(error(instantiation_error,_C), _A=..[_A|_B]).
test(_A=..[_B|_A]) :- error(error(instantiation_error,_C), _A=..[_B|_A]).
test(_A=..[_B|_B]) :- error(error(instantiation_error,_C), _A=..[_B|_B]).
test(_A=..[_B|_C]) :- error(error(instantiation_error,_D), _A=..[_B|_C]).
test(_A=..[0]) :- true(0=..[0], _A=..[0]).
test(_A=..[0,_B|_C]) :- false(_A=..[0,_B|_C]).
test(_A=..[[]]) :- true([]=..[[]], _A=..[[]]).
test(_A=..[[],_A|_A]) :- error(error(instantiation_error,_B), _A=..[[],_A|_A]).
test(_A=..[[],_A|_B]) :- error(error(instantiation_error,_C), _A=..[[],_A|_B]).
test(_A=..[[],_B|_A]) :- error(error(instantiation_error,_C), _A=..[[],_B|_A]).
test(_A=..[[],_B|_B]) :- error(error(instantiation_error,_C), _A=..[[],_B|_B]).
test(_A=..[[],_B|_C]) :- error(error(instantiation_error,_D), _A=..[[],_B|_C]).
test(_A=..['.']) :- true('.'=..['.'], _A=..['.']).
test(_A=..['.',_A|_A]) :- error(error(instantiation_error,_B), _A=..['.',_A|_A]).
test(_A=..['.',_A|_B]) :- error(error(instantiation_error,_C), _A=..['.',_A|_B]).
test(_A=..['.',_B|_A]) :- error(error(instantiation_error,_C), _A=..['.',_B|_A]).
test(_A=..['.',_B|_B]) :- error(error(instantiation_error,_C), _A=..['.',_B|_B]).
test(_A=..['.',_B|_C]) :- error(error(instantiation_error,_D), _A=..['.',_B|_C]).
test(0=.._A) :- true(0=..[0], 0=.._A).
test(0=..[_A|_A]) :- false(0=..[_A|_A]).
test([]=.._A) :- true([]=..[[]], []=.._A).
test('.'=.._A) :- true('.'=..['.'], '.'=.._A).
test('.'=..[_A|_A]) :- false('.'=..[_A|_A]).
test('.'(_A)=.._A) :- false('.'(_A)=.._A).
test('.'(_A)=.._B) :- true('.'(_C)=..['.',_C], '.'(_A)=.._B).
test('.'(_A)=..[_B|_A]) :- false('.'(_A)=..[_B|_A]).
test('.'(_A)=..[_B|_B]) :- false('.'(_A)=..[_B|_B]).
test([_A|_B]=.._A) :- false([_A|_B]=.._A).
test([_A|_B]=.._B) :- false([_A|_B]=.._B).
test([_A|_B]=.._C) :- true([_D|_E]=..['.',_D,_E], [_A|_B]=.._C).
test([_A|_B]=..[_C|_A]) :- false([_A|_B]=..[_C|_A]).
test([_A|_B]=..[_C|_B]) :- false([_A|_B]=..[_C|_B]).
test([_A|_B]=..[_C|_C]) :- false([_A|_B]=..[_C|_C]).
test('.'('.'(_A))=.._A) :- false('.'('.'(_A))=.._A).
test('.'('.'(_A))=..[_B|_A]) :- false('.'('.'(_A))=..[_B|_A]).
test('.'([_A|_B])=.._A) :- false('.'([_A|_B])=.._A).
test('.'([_A|_B])=.._B) :- false('.'([_A|_B])=.._B).
test('.'([_A|_B])=..[_C|_A]) :- false('.'([_A|_B])=..[_C|_A]).
test('.'([_A|_B])=..[_C|_B]) :- false('.'([_A|_B])=..[_C|_B]).
