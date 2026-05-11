:- library("format").

c0(X, -X).

q0 :- c0(X, X).

c1(-X, X).

q1 :- c1(X, X).

c2(f(X,-X,_,_,_)).

q2 :- c2(f(X,X,_,_,_)).

c3(f(-X,X,_,_,_)).

q3 :- c3(f(X,X,_,_,_)).

c4(f(_,_,_,X,-X)).

q4 :- c4(f(_,_,_,X,X)).

c5(f(_,_,_,-X,X)).

q5 :- c5(f(_,_,_,X,X)).

q6 :- X = X, f(X) = X.

c7(X, -X) :-
    0 = 0,
    X = X.

q7 :- c7(X, X).

c8(-X, X) :-
    0 = 0,
    X = X.

q8 :- c8(X, X).

c9(f(X,-X,_,_,_)) :-
    0 = 0,
    X = X.

q9 :- c9(f(X,X,_,_,_)).

c10(f(-X,X,_,_,_)) :-
    0 = 0,
    X = X.

q10 :- c10(f(X,X,_,_,_)).

c11(f(_,_,_,X,-X)) :-
    0 = 0,
    X = X.

q11 :- c11(f(_,_,_,X,X)).

c12(f(_,_,_,-X,X)) :-
    0 = 0,
    X = X.

q12 :- c12(f(_,_,_,X,X)).

coden :-
    Is = [
        % put(value(x(0)),x(0)),
        put(variable(x(0)),x(0)),
        put(structure(f/1),x(1)),
        set(local_value(x(1))),
        control(execute((=)/2))
    ],
    '$pdb_assemble'(qn/0, Is).

test :-
    coden,
    '$list_element'([q0,q1,q2,q3,q4,q5,q6,\+qn,q7,q8,q9,q10,q11,q12], G_0),
    portray_clause(user_error, G_0),
    call(G_0),
    portray_clause(user_output, error-G_0),
    halt(1).

:- library("list").
code(PI) :-
    '$pdb_delink',
    '$pdb_disassemble'(PI, Is),
    list_map(portray_clause(user_output), Is).
