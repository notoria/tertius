% Ordines: Wed, 25 Mar 2026 06:31:56 +0100

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Operators.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

?-('$op'(1200, xfx, :-)).
?-('$op'(1200,  fx, ?-)).
?- '$op'(1200,  fx, :-).
?- '$op'(1100, xfy, ;).
?- '$op'(1050, xfy, ->).
%?- '$op'(1000, xfy, ',').

?- '$op'( 900,  fy, \+).

?- '$op'( 700, xfx, =).
?- '$op'( 700, xfx, \=).
?- '$op'( 700, xfx, =..).

?- '$op'( 700, xfx, ==).
?- '$op'( 700, xfx, \==).
?- '$op'( 700, xfx, @=).
?- '$op'( 700, xfx, @\=).
?- '$op'( 700, xfx, @<).
?- '$op'( 700, xfx, @>).
?- '$op'( 700, xfx, @=<).
?- '$op'( 700, xfx, @>=).

?- '$op'( 700, xfx, is).
?- '$op'( 700, xfx, =:=).
?- '$op'( 700, xfx, =\=).
?- '$op'( 700, xfx, <).
?- '$op'( 700, xfx, >).
?- '$op'( 700, xfx, =<).
?- '$op'( 700, xfx, >=).

?- '$op'( 500, yfx, +).
?- '$op'( 500, yfx, -).
?- '$op'( 500, yfx, /\).
?- '$op'( 500, yfx, \/).

?- '$op'( 400, yfx, *).
?- '$op'( 400, yfx, /).
?- '$op'( 400, yfx, //).
?- '$op'( 400, yfx, div).
?- '$op'( 400, yfx, mod).
?- '$op'( 400, yfx, rem).
?- '$op'( 400, yfx, <<).
?- '$op'( 400, yfx, >>).

?- '$op'( 200, xfx, **).

?- '$op'( 200, xfy, ^).

?- '$op'( 200, fy, -).
?- '$op'( 200, fy, \).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Control 0.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

?- '$pdb_assemble'(false/0, [control(return)]).

?- '$pdb_assemble'(true/0, [control(proceed)]).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Exception.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Source: http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.57.4354

catch(G, C, R) :-
    '$block'(get, Block),
    '$catch'(G, C, R, Block).

'$catch'(G, _, _, Block) :-
    % Install new block.
    '$b'(get, NewBlock),
    '$block'(put, NewBlock),
    call(G),
    '$end_block'(Block, NewBlock).
'$catch'(_, C, R, Block) :-
    % Reset.
    '$block'(put, Block),
    % Recorded ball.
    '$ball'(get, Ball),
    '$found_ball'(Ball, C, R).

'$found_ball'(Ball, Ball, R) :-
    !,
    '$ball'(erase, _),
    call(R).
'$found_ball'(_, _, _) :-
    '$unwind_stack'.

'$end_block'(Block, NewBlock) :-
    % Reset block.
    '$block'(put, Block),
    '$block'(clean, NewBlock).
'$end_block'(_Block, NewBlock) :-
    % Reset block.
    '$block'(put, NewBlock),
    false.

'$unwind_stack' :-
    '$block'(get, Block),
    '$b'(put, Block),
    false.

% It must be considered undefined behaviour if the error isn't caught.
% In this implementation, only failure happens.
throw(Ball) :-
    '$variable'(Ball),
    throw(error(instantiation_error,/(throw,1))).
throw(Ball) :-
    '$ball'(put, Ball),
    '$unwind_stack'.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Utils.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$list_append'([], []).
'$list_append'([Es0|Ess], Es) :-
    '$list_append'(Es0, Es1, Es),
    '$list_append'(Ess, Es1).

'$list_append'([], Es, Es).
'$list_append'([E|Es0], Es1, [E|Es]) :-
    '$list_append'(Es0, Es1, Es).

% '$list_element'([E|_], E).
% '$list_element'([_|Es], E) :-
%     '$list_element'(Es, E).

'$list_element'([E|Es], E0) :-
    '$list_element'(Es, E, E0).

% '$list_element'(_, E, E).
% '$list_element'([E|Es], _, E0) :-
%     '$list_element'(Es, E, E0).

?- '$pdb_assemble'('$list_element'/3, [
        switch_on(term(0,1,2,1,2)),
        choice(try_me_else(3)),
        get(value(x(1)),x(2)),
        control(proceed),
        choice(trust_me),
        get(list,x(0)),
        unify(variable(x(1))),
        unify(variable(x(0))),
        control(execute('$list_element'/3))
    ]).

'$list_foldl'(_, [], S, S).
'$list_foldl'(G_3, [E|Es], S0, S) :-
    call(G_3, E, S0, S1),
    '$list_foldl'(G_3, Es, S1, S).

'$list_last'([E0|Es], E) :-
    '$list_last'(Es, E0, E).

'$list_last'([], E, E).
'$list_last'([E0|Es], _, E) :-
    '$list_last'(Es, E0, E).

'$list_map'(_G_1, []).
'$list_map'(G_1, [E|Es]) :-
    call(G_1, E),
    '$list_map'(G_1, Es).

'$list_map'(_G_2, [], []).
'$list_map'(G_2, [E0|Es0], [E|Es]) :-
    call(G_2, E0, E),
    '$list_map'(G_2, Es0, Es).

'$list_map'(_G_3, [], [], []).
'$list_map'(G_3, [E0|Es0], [E1|Es1], [E|Es]) :-
    call(G_3, E0, E1, E),
    '$list_map'(G_3, Es0, Es1, Es).

'$list_reversed'(Es0, Es) :-
    '$list_equisized'(Es0, Es),
    '$list_reversed'(Es0, [], Es).

'$list_reversed'([], Es, Es).
'$list_reversed'([E|Es0], Es1, Es) :-
    '$list_reversed'(Es0, [E|Es1], Es).

% '$list_congruent'/2.
'$list_equisized'([], []).
'$list_equisized'([_|As], [_|Bs]) :-
    '$list_equisized'(As, Bs).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    State.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

prolog_flag(F, V) :-
    '$prolog_flag'(get, F, V).

prolog_operator(P, S, N) :-
    '$prolog_ops'(get, Ops),
    '$list_element'(Ops, op(P,S,N)).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Control 1.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

once(G_0) :-
    call(G_0), !.

halt :-
    '$halt'(0).

halt(N) :-
    '$variable'(N), !,
    throw(error(instantiation_error,halt/1)).
halt(N) :-
    \+ '$integer'(N), !,
    throw(error(type_error(integer,N),halt/1)).
halt(N) :-
    '$halt'(N).

/* ','(G0, G) :- '$get_b0'(B0), '$exec'(G0), '$put_b0'(B0), '$exec'(G), '$put_b'(B0).
?- '$pdb_assemble'((',')/2, [
        control(allocate(2)),
        cut(get(y(0))),
        get(variable(y(1)), x(1)),
        control(call('$exec'/1,2)),
        cut(set(y(0))),
        put(value(y(1)), x(0)),
        control(call('$exec'/1,1)),
        cut(set(y(0))),
        control(deallocate),
        control(proceed)
    ]).
% */

%% ?- '$pdb_assemble'(!/0, [cut(neck),control(proceed)]).

/* ->(G0, G) :- '$get_b0'(B0), once(G0), '$put_b0'(B0), '$exec'(G).
?- '$pdb_assemble'((->)/2, [
        control(allocate(2)),
        cut(get(y(0))),
        get(variable(y(1)),x(1)),
        control(call(once/1,2)),
        put(value(y(1)),x(0)),
        cut(set(y(0))),
        control(call('$exec'/1,1)),
        cut(set(y(0))),
        control(deallocate),
        control(proceed)
    ]).
% */

% (G0 ; G) :-
%     cut(get(x(2))),
%     ;(G0, G, M).
% 
% ;((G0->G), _, M) :-
%     once(G0), !(M),
%     call(G),
%     cut(set(M)).
% ;(G, _, M) :-
%     G \= (_->_),
%     cut(set(M)),
%     call(G),
%     cut(set(M)).
% ;(_, G, M) :-
%     cut(set(M)),
%     call(G),
%     cut(set(M)).
% 
% ((G0->G ; _) :-
%     once(G0), !,
%     call(G).
% (G ; _) :-
%     G \= (_->_),
%     call(G).
% (_ ; G) :-
%     call(G).
/*
?- '$pdb_assemble'((;)/2, [
        control(allocate(5)),
        get(variable(y(1)),x(0)),
        get(variable(y(2)),x(1)),
        cut(get(y(0))),

        cut(block),
        choice(try_me_else(14)),
        put(value(y(1)),x(0)),
        get(structure((->)/2),x(0)),
        unify(variable(x(0))),
        unify(variable(y(3))),
        cut(get(y(4))),
        control(call(once/1,5)),
        cut(down(y(4))),
        cut(set(y(0))),
        put(value(y(3)),x(0)),
        control(call('$exec'/1,1)),
        cut(set(y(0))),
        control(deallocate),
        control(proceed),

        choice(retry_me_else(11)),
        put(value(y(1)),x(0)),
        put(structure((->)/2),x(1)),
        set(void(2)),
        control(call((\=)/2,2)),
        cut(set(y(0))),
        put(value(y(1)),x(0)),
        control(call('$exec'/1,1)),
        cut(set(y(0))),
        control(deallocate),
        control(proceed),

        choice(trust_me),
        cut(set(y(0))),
        put(value(y(2)),x(0)),
        control(call('$exec'/1,1)),
        cut(set(y(0))),
        control(deallocate),
        control(proceed)
    ]).
% */

% ?- '$pdb_assemble'((;)/2, [
%         control(allocate(1)),
%         cut(get(y(0))),
%         put(value(y(0)),x(2)),
%         control(call('$disj'/3,1)),
%         cut(set(y(0))),
%         control(deallocate),
%         control(proceed)
%     ]).
% 
% ?- '$pdb_assemble'('$disj'/3, [
%         cut(block),
%         choice(try_me_else(15)),
%         control(allocate(3)),
%         get(variable(y(0)),x(2)),
%         get(structure((->)/2),x(0)),
%         unify(variable(x(0))),
%         unify(variable(y(1))),
%         cut(get(y(2))),
%         control(call(once/1,3)),
%         cut(down(y(2))),
%         cut(set(y(0))),
%         put(value(y(1)),x(0)),
%         control(call('$exec'/1,1)),
%         cut(set(y(0))),
%         control(deallocate),
%         control(proceed),
% 
%         choice(retry_me_else(13)),
%         control(allocate(2)),
%         get(variable(y(0)),x(2)),
%         get(variable(y(1)),x(0)),
%         put(structure((->)/2),x(1)),
%         set(void(2)),
%         control(call((\=)/2,2)),
%         cut(set(y(0))),
%         put(value(y(1)),x(0)),
%         control(call('$exec'/1,1)),
%         cut(set(y(0))),
%         control(deallocate),
%         control(proceed),
% 
%         choice(trust_me),
%         control(allocate(1)),
%         get(variable(y(0)),x(2)),
%         cut(set(y(0))),
%         put(value(x(1)),x(0)),
%         control(call('$exec'/1,1)),
%         cut(set(y(0))),
%         control(deallocate),
%         control(proceed)
%     ]).

% ?- '$pdb_assemble'((;)/2, [
%         get(variable(x(2)), x(0)),
%         cut(get(x(0))),
%         cut(block),
%         choice(try_me_else(15)),
%         control(allocate(3)),
%         get(variable(y(0)), x(0)), % Store B0.
%         get(structure((->)/2), x(2)),
%         unify(variable(x(0))),
%         unify(variable(y(1))),
%         cut(get(y(2))),
%         control(call(once/1, 3)),
%         cut(down(y(2))),
%         cut(set(y(0))),
%         put(value(y(1)), x(0)),
%         control(call('$exec'/1,2)),
%         cut(set(y(0))),
%         control(deallocate),
%         control(proceed),
% 
%         choice(retry_me_else(9)),
%         control(allocate(2)),
%         get(variable(y(0)),x(0)),
%         get(variable(y(1)),x(2)),
%         put(structure((->)/2), x(1)),
%         set(void(2)),
%         control(call((\=)/2,1)),
%         cut(set(y(0))),
%         put(value(x(2)), x(0)),
%         control(call('$exec'/1,1)),
%         cut(set(y(0))),
%         control(deallocate),
%         control(proceed),
% 
%         choice(trust_me),
%         control(allocate(1)),
%         get(variable(y(0)),x(0)),
%         cut(set(x(0))),
%         put(value(x(1)), x(0)),
%         control(call('$exec'/1,1)),
%         cut(set(y(0))),
%         control(deallocate),
%         control(proceed)
%     ]).
% 
%     /*
%     [
%         set_noa(3), % Something like this.
%         cut(get(x(2)),
%         cut(block),
%         choice(try_me_else(13)),
%         control(allocate(3)),
%         get(structure((->)/2), x(3)),
%         unify(variable(x(0))),
%         unify(variable(y(0))),
%         get(variable(y(1)), x(2)), % Store B0.
%         cut(get(y(2))),
%         control(call(once/1, 3)),
%         cut(down(y(2))),
%         cut(set(y(1))),
%         put(value(y(0)), x(0)),
%         control(deallocate),
%         control(execute('$exec'/1)),
% 
%         choice(retry_me_else(3)),
%         cut(set(x(2))),
%         control(execute('$exec'/1)),
% 
%         choice(trust_me),
%         cut(set(x(2))),
%         put(value(x(1)), x(0)),
%         control(execute('$exec'/1))
%     ]
%     % */

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Check.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Extralogical.
variable(T) :-
    '$variable'(T).

atomic(T) :-
    '$atomic'(T).

compound(T) :-
    '$compound'(T).

% Extralogical.
nonvariable(T) :-
    '$nonvariable'(T).

% Extralogical.
ground(T) :-
    '$ground'(T).

% Extralogical.
acyclic(T) :-
    '$acyclic'(T).

float(T) :-
    '$float'(T).

integer(T) :-
    '$integer'(T).

atom(T) :-
    '$atom'(T).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Extralogical.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% (==)/2, (\==)/2

sort(Es0, Es) :-
    '$sort'(@<, Es0, Es).

variant(T0, T1) :-
    '$variant'(T0, T1).

'$$subsumes'(General, Specific) :-
    '$unique_variables'(Specific, SVs0),
    General = Specific,
    '$unique_variables'(SVs0, SVs1),
    SVs0 == SVs1.

subsumes(General, Specific) :-
   \+ \+ '$$subsumes'(General, Specific).

copy(T, U) :-
    '$copy'(T, U).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Miscellaneous.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

repeat.
repeat :-
    repeat.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Not Logical.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

\=(A, A) :-
    !, false.
\=(_, _).

\+(G_0) :-
    call(G_0), !,
    false.
\+(_).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    dif/2.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

=(E, E).

dif(X, Y) :-
    X \== Y,
    '$dif'(X, Y).

'$dif'(X, X) :-
    !,
    throw(error(instantiation_error,dif/2)).
'$dif'(_, _).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Integer.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% integer_between(A, B, N) :-
%     '$list_element'([A,B,N], T),
%     '$nonvariable'(T),
%     \+ '$integer'(T), !,
%     throw(error(type_error(integer,T),integer_between/3)).
% integer_between(A, B, _N) :-
%     '$list_element'([A,B], T),
%     '$variable'(T), !,
%     throw(error(instantiation_error,integer_between/3)).
integer_between(A, B, N) :-
    '$nonvariable'(N), !,
    A @=< B,
    A @=< N,
    N @=< B.
integer_between(A, B, N) :-
    A @< B,
    '$integer_between'(A, B, N).
integer_between(A, B, B) :-
    A @=< B.

% '$integer_between'(A, A, N) :-
%     !,
%     N = A.
'$integer_between'(A, _, A).
'$integer_between'(A0, B, N) :-
    '$integer_add'(1, A0, A),
    A @< B,
    '$integer_between'(A, B, N).

% range(A, B, N) :-
%     '$list_element'([A,B,N], T),
%     '$nonvariable'(T),
%     \+ '$integer'(T), !,
%     throw(error(type_error(integer,T),range/3)).
% range(A, B, _N) :-
%     '$list_element'([A,B], T),
%     '$variable'(T), !,
%     throw(error(instantiation_error,range/3)).
% range(A, B, N) :-
%     '$nonvariable'(N), !,
%     A @< B,
%     A @=< N,
%     N @< B.
% range(A, B, N) :-
%     A @< B,
%     '$range'(A, B, N).
% 
% '$range'(A, _, A).
% '$range'(A0, B, N) :-
%     '$integer_add'(1, A0, A),
%     A @< B,
%     '$range'(A, B, N).

% succ(S0, S) :-
%     '$variable'(S0),
%     '$variable'(S), !,
%     throw(error(instantiation_error,succ/2)).
% succ(S0, S) :-
%     '$list_element'([S0,S], T),
%     '$nonvariable'(T),
%     \+ '$integer'(T), !,
%     throw(error(type_error(integer,T),succ/2)).
% succ(S0, S) :-
%     '$list_element'([S0,S], T),
%     '$nonvariable'(T),
%     T @< 0, !,
%     throw(error(domain_error(not_less_than_zero,T), succ/2)).
succ(S0, S) :-
    '$integer_add'(S0, 1, S),
    S0 @>= 0.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Number.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

number_chars(N, Cs) :-
    '$list_skip_max'(_, _, Cs, Cs0),
    '$acyclic'(Cs0),
    '$number_chars'(N, Cs).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Atom.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

atom_chars(A, Cs) :-
    '$atom_chars'(A, Cs).

% atom_concat(A, B, AB) :-
%     '$atom_concat'(A, B, AB).
atom_concat(A, B, AB) :-
    '$nonvariable'(A),
    '$nonvariable'(B), !,
    '$atom'(A),
    '$atom'(B),
    '$atom_chars'(A, As),
    '$atom_chars'(B, Bs),
    '$list_append'(As, Bs, AsBs),
    '$atom_chars'(AB, AsBs).
atom_concat(A, B, AB) :-
    '$nonvariable'(AB), !,
    '$atom'(AB),
    '$atom_chars'(AB, AsBs),
    '$list_append'(As, Bs, AsBs),
    '$atom_chars'(A, As),
    '$atom_chars'(B, Bs).

atom_length(A, N) :-
    '$atom_length'(A, N).

char_code(Ch, Co) :-
    '$char_code'(Ch, Co).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    call_nth/2
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% call_nth(_, N) :-
%     '$nonvariable'(N),
%     \+ '$integer'(N), !,
%     throw(error(type_error(integer,N),call_nth/2)).
call_nth(G_0, N) :-
    '$variable'(N), !,
    '$call_nth'(G_0, N).
call_nth(G_0, N) :-
    '$integer'(N), !,
    N @> 0,
    '$call_nth'(G_0, N), !.
% call_nth(_, N) :-
%     throw(error(type_error(integer,N),call_nth/2)).

% '$call_nth'(?term, ?integer).
?- Is = [
        control(allocate(3)),
        get(variable(y(0)),x(1)), % To unify later.
        put(constant(0),x(1)),
        get(variable(y(1)),x(1)), % Counter set to zero.

        control(call(call/1,3)),

        put(constant(1),x(0)),
        put(value(y(1)),x(1)),
        put(variable(y(2)),x(2)), % Reset cell.
        control(call('$integer_add'/3,3)),

        put(value(y(2)),x(2)), % Replace address of y(2) with value.
        get(variable(y(1)),x(2)), % Avoid unify to avoid backtracking.
        get(value(y(0)),x(2)), % Unify.

        control(deallocate),
        control(proceed)
    ],
    '$pdb_assemble'('$call_nth'/2, Is).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    countall/2
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

countall(G_0, C) :-
    '$countall'(G_0, C).

?- Is = [
        control(allocate(3)),
        get(variable(y(0)),x(1)), % To unify later.
        put(constant(0),x(1)),
        get(variable(y(1)),x(1)), % Counter set to zero.

        choice(try_me_else(9)),
            control(call(call/1,3)),

            put(constant(1),x(0)),
            put(value(y(1)),x(1)),
            put(variable(y(2)),x(2)), % Reset cell.
            control(call('$integer_add'/3,3)),

            put(value(y(2)),x(2)), % Replace address of y(2) with value.
            get(variable(y(1)),x(2)), % Avoid unify to avoid backtracking.
            control(return),

        choice(trust_me),
            put(value(y(0)),x(1)),
            get(value(y(1)),x(1)), % Unify.

        control(deallocate),
        control(proceed)
    ],
    '$pdb_assemble'('$countall'/2, Is).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    findall/[3,4].
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

findall(Template, Goal, Instances) :-
    findall(Template, Goal, Instances, []).

% findall(Template, Goal, Instances, Tail) :-
%     '$skip_max_list'(_, _, Instances, Zs),
%     '$nonvariable'(Zs),
%     Zs \= [], !,
%     throw(error(type_error(list,Instances),findall/4)).
% findall(Template, Goal, Instances, Tail) :-
%     '$skip_max_list'(_, _, Tail, Zs),
%     '$nonvariable'(Zs),
%     Zs \= [], !,
%     throw(error(type_error(list,Tail),findall/4)).
findall(Template, Goal, Instances, Tail) :-
    '$istorage_reserve'(Key),
    catch(
        '$findall'(Key, Template, Goal, Instances, Tail),
        E,
        '$find_all_exit'(Key, E)
    ).

'$findall'(Key, Template, Goal, _Instances, _Tail) :-
    % catch(Goal, E, ('$find_all_remove'(Key), throw(a))),
    % catch(Goal, E, '$find_all_exit'(Key, E)),
    call(Goal),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, Template),
    false.
'$findall'(Key, _Template, _Goal, Instances, Tail) :-
    '$istorage_list'(fifo, Key, Instances, Tail),
    '$istorage_release'(Key).

'$find_all_exit'(Key, E) :-
    '$istorage_release'(Key),
    throw(E).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    call_step/4
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

call_step(G_0, N, S0, S) :-
    variable(N), !,
    findall(G_0, G_0, S0, S).
call_step(G_0, N, S0, S) :-
    integer(N), !,
    N @> 0,
    findall(G_0, '$call_step'(G_0, N), S0, S).

% '$call_step'(G_0, N) :-
%     call_nth(G_0, N0),
%     (   N0 @> N,
%         !,
%         false
%     ;   true
%     ).

?- Is = [
        cut(block),
        control(allocate(3)),

        get(variable(y(1)),x(1)), % N

        cut(get(y(0))),

        put(variable(y(2)),x(1)), % N0
        control(call('$call_nth'/2,3)),

        put(value(y(2)),x(0)), % N0
        put(value(y(1)),x(1)), % N
        put(value(y(0)),x(2)),
        control(deallocate),
        control(execute('$call_step$0'/3))
    ],
    '$pdb_assemble'('$call_step'/2, Is).
?- Is = [
        choice(try_me_else(7)),
            control(allocate(1)),
            get(variable(y(0)),x(2)),
            control(call((@>)/2,1)),
            cut(down(y(0))),
            control(deallocate),
            control(return),
        choice(trust_me),
            control(proceed)
    ],
    '$pdb_assemble'('$call_step$0'/3, Is).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    execute_cleanup/2.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$cleanup'(E, C) :-
    catch(C, _, true),
    throw(E).
'$cleanup'(E, _) :-
    throw(E).

'$cleanup'(B, B, C, B0) :-
    call(C),
    '$b'(put, B0).
'$cleanup'(B, B, _, B0) :-
    '$b'(put, B0).
'$cleanup'(_, _, _, _).

'$execute_cleanup'(G, C, B0) :-
    '$b'(get, B1),
    catch(G, E, '$cleanup'(E, C)),
    '$b'(get, B),
    '$cleanup'(B1, B, C, B0).
'$execute_cleanup'(_, C, _) :-
    call(C), !,
    false.

execute_cleanup(G, C) :-
    '$b'(get, B0),
    '$execute_cleanup'(G, C, B0).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Control 2.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% call(T) :-
%     term_functor(T, N/A), '$write_atomic'(user_error, 'the first'), '$put_char'(user_error, '\n'), '$stream_flush'(user_error),
%     '$solve'(T).

'$solve'(T) :-
    '$goal_from_term'(T, G),
    catch(catch('$$solve'(G), cut, false), err(E), throw(E)).

'$$solve'(G0) :-
    '$term_functor'(G0, call, A),
    A @> 0, !,
    F = call/A,
    G0 =.. [call|As],
    '$term_from_call'(F, As, T),
    catch('$goal_from_term'(T, G1), error(E,_), throw(error(E,F))),
    '$optimize_body'(G1, G),
    catch('$$solve'(G), cut, false).
'$$solve'(true) :-
    !,
    true.
'$$solve'(false) :-
    !,
    false.
'$$solve'(!).
'$$solve'(!) :-
    throw(cut).
'$$solve'((G0,G)) :-
    !,
    '$$solve'(G0),
    '$$solve'(G).
'$$solve'((G0->G;_)) :-
    catch('$$solve'(G0), cut, false), !,
    '$$solve'(G).
'$$solve'((G;_)) :-
    \+ subsumes((_->_), G),
    '$$solve'(G).
'$$solve'((_;G)) :-
    !,
    '$$solve'(G).
'$$solve'((G0->G)) :-
    !,
    catch('$$solve'(G0), cut, false), !,
    '$$solve'(G).
'$$solve'(once(G)) :-
    !,
    '$$solve'(call(G)), !.
% '$$solve'(catch(G, E, R)) :-
%     !,
%     catch('$solve'(call(G)), err(E), '$solve'(call(R))).
% '$$solve'(throw(E)) :-
%     !,
%     throw(err(E)).
'$$solve'(G) :-
    catch(G, E, throw(err(E))).

'$goal_from_term'(T, G) :-
    '$body'(T), !,
    G = T.
'$goal_from_term'(T, _) :-
    throw(error(type_error(callable,T),_)).

'$term_from_call'(F, [T0|_], _) :-
    variable(T0),
    throw(error(instantiation_error,F)).
'$term_from_call'(F, [T0|_], _) :-
    '$term_functor'(T0, N, _),
    \+ atom(N),
    throw(error(type_error(callable,T0),F)).
'$term_from_call'(_, [T0|As0], T) :-
    T0 =.. As1,
    '$list_append'(As1, As0, As),
    T =.. As.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Bindings.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$binding_quotient'(N, Cs) :-
    N @= 0, !,
    Cs = [].
'$binding_quotient'(N, Cs) :-
    '$integer_chars'(N, Cs).

% Type, Integer, Name.
'$binding_tin'(fabricated, I, N) :-
    '$integer_ddqr'(floor, I, 26, Q, R),
    '$integer_add'(0'A, R, L0),
    '$char_code'(L, L0),
    '$binding_quotient'(Q, Cs),
    '$atom_chars'(N, ['_',L|Cs]).
'$binding_tin'(numbervars, I, N) :-
    '$integer_ddqr'(floor, I, 26, Q, R),
    '$integer_add'(0'A, R, L0),
    '$char_code'(L, L0),
    '$binding_quotient'(Q, Cs),
    '$atom_chars'(N, [L|Cs]).
'$binding_tin'(numericals, I, N) :-
    '$integer_chars'(I, Cs),
    '$atom_chars'(N, ['_'|Cs]).

'$binding_name'(Type, Ns0, N, I0, I) :-
    '$binding_tin'(Type, I0, N),
    '$list_map'(@\=(N), Ns0), !,
    '$integer_add'(1, I0, I).
'$binding_name'(Type, Ns0, N, I0, I) :-
    '$integer_add'(1, I0, I1),
    '$binding_name'(Type, Ns0, N, I1, I).

'$binding_names'(_, Ts0, _, T, I0, I, TNs0, TNs) :-
    '$list_element'(Ts0, T0), T0 == T, !,
    I = I0,
    TNs = TNs0.
'$binding_names'(Type, _, Ns0, T, I0, I, [N=T|TNs], TNs) :-
    '$binding_name'(Type, Ns0, N, I0, I).

'$foldl'(_G__3, [], S, S, T, T).
'$foldl'(G__3, [E|Es], S0, S, T0, T) :-
    call(G__3, E, S0, S1, T0, T1),
    '$foldl'(G__3, Es, S1, S, T1, T).

'$binding_names'(Type, Ts0, Ns0, Ts, TNs0, TNs) :-
    call('$foldl'('$binding_names'(Type, Ts0, Ns0), Ts, 0, _), TNs0, TNs).

'$bindings_extract'([], [], [], []).
'$bindings_extract'([N=T|TNs0], VNs, CNs, TNs) :-
    '$variable'(T), !,
    VNs = [N=T|VNs0],
    '$bindings_extract'(TNs0, VNs0, CNs, TNs).
'$bindings_extract'([N=T|TNs0], VNs, CNs, TNs) :-
    \+ '$acyclic'(T), !,
    % '$term_cycles'(T, Cs),
    % '$list_element'(Cs, C), T == C, !,
    CNs = [N=T|CNs0],
    '$bindings_extract'(TNs0, VNs, CNs0, TNs).
'$bindings_extract'([N=T|TNs0], VNs, CNs, [N=T|TNs]) :-
    '$bindings_extract'(TNs0, VNs, CNs, TNs).

'$bindings_simplify'(Cs0, C, S0, S) :-
    '$descendants'(C, Cs1),
    '$list_element'(Cs0, C0),
    '$list_element'(Cs1, C1),
    C0 == C1, !,
    S = S0.
'$bindings_simplify'(_, C, [C|S], S).

% '$bindings_simplify'([], []).
% '$bindings_simplify'([C0|Cs0], Cs) :-
%     '$term_descendants'(C0, Cs1),
%     '$list_element'(Cs0, C1),
%     '$list_element'(Cs1, C),
%     C1 == C, !,
%     '$bindings_simplify'(Cs0, Cs).
% '$bindings_simplify'([C|Cs0], [C|Cs]) :-
%     '$bindings_simplify'(Cs0, Cs).

'$binding_equation'(N=T, V=T, N=V).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Term.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

term_compare(R, T, U) :-
    '$term_compare'(R, T, U, _, _).

=..(Term, [N|As]) :-
    '$term_univ'(Term, N, As).

term_arg0(N, T, A) :-
    '$term_arg0'(get, N, T, A).

term_rst0(N, T0, T) :-
    '$term_rst0'(N, T0, T).

term_functor(T, F/A) :-
    '$term_functor'(T, F, A).

% terms_statistics(Ts, tallies(UCs))
% terms_statistics(Ts, uniques(Us))
% terms_statistics(Ts, singles(Ss))
%
% terms_statistics(Ts, counts(UCs))
% terms_statistics(Ts, occurrences(UCs))
% terms_statistics(Ts, instances(UCs))
% terms_statistics(Ts, singulars(Us))
% terms_statistics(Ts, singletons(Ss))
% terms_statistics(Ts, S) :-
%     '$terms_statistics'(Ts, S).

% Extralogical.
term_child(T0, T) :-
    '$term_child'([], T0, T).

'$term_child'(Ts0, T0, _) :-
    '$list_element'(Ts0, T1), T1 == T0, !,
    false.
'$term_child'(_Ts0, T, T).
'$term_child'(Ts0, T0, T) :-
    '$nonvariable'(T0),
    '$term_univ'(T0, [_|Ts]),
    '$list_element'(Ts, T1),
    '$term_child'([T0|Ts0], T1, T).

% Extralogical.
% Proper descendants.
term_descendants(T, Ts) :-
    '$descendants'(T, Ts).
%     '$term_descendants'([], [T], [T|Ts], []).
% 
% '$term_descendants'(Us, [], S, S).
% '$term_descendants'(Us, [T0|Ts0], S0, S) :-
%     '$list_element'(Us, U), U == T0, !,
%     '$term_descendants'(Us, Ts0, S0, S).
% '$term_descendants'(Us, [T0|Ts0], S0, S) :-
%     '$variable'(T0), !,
%     S0 = [T0|S1],
%     '$term_descendants'([T0|Us], Ts0, S1, S).
% '$term_descendants'(Us, [T0|Ts0], [T0|S0], S) :-
%     '$term_univ'(T0, [_|Ts1]),
%     '$list_append'(Ts1, Ts0, Ts),
%     '$term_descendants'([T0|Us], Ts, S0, S).

% Extralogical.
'$term_cycles'(T, Cs) :-
    '$acyclic'(T), !,
    Cs = [].
'$term_cycles'(T, Cs) :-
    term_descendants(T, Ts),
    '$$term_cycles'(Ts, Cs).

'$$term_cycles'([], []).
'$$term_cycles'([T|Ts], Cs) :-
    '$acyclic'(T), !,
    '$$term_cycles'(Ts, Cs).
'$$term_cycles'([T|Ts], [T|Cs]) :-
    '$$term_cycles'(Ts, Cs).

term_from_chars(Term, Options0, Cs0, Cs) :-
    '$list_reversed'(
        [variables(_),variable_names(_),singletons(_)|Options0],
        Options
    ),
    '$list_element'(Options, variables(Vs)),
    '$list_element'(Options, variable_names(VNs)),
    '$list_element'(Options, singletons(Ss)), !,
    '$term_from_chars'(Term, Vs, VNs, Ss, Cs0, Cs).

term_to_chars(Term, Options0, Cs0, Cs) :-
    '$list_reversed'(
        [variable_names([]),cycle_names([]),squote(true),dquote(false),ops(false)|Options0],
        Options
    ),
    '$list_element'(Options, variable_names(VNs0)),
    '$list_element'(Options, cycle_names(CNs0)),
    '$list_element'(Options, squote(SQ)),
    '$list_element'(Options, dquote(DQ)),
    '$list_element'(Options, ops(I)), !,
        % TODO: in '$term_to_chars'/6? No.
    % Extract.
    '$list_map'('$term_arg0'(get, 0), VNs0, Ns0),
    '$list_map'('$term_arg0'(get, 0), CNs0, Ns1),
    '$list_append'(Ns0, Ns1, Ns),
    '$list_map'('$term_arg0'(get, 1), VNs0, Ts0),
    '$list_map'('$term_arg0'(get, 1), CNs0, Ts1),
    '$list_append'(Ts0, Ts1, Ts),
    % Variables.
    '$unique_variables'(Term, Vs),
    '$binding_names'(fabricated, Ts, Ns, Vs, VNs, VNs0),
    % Cycles.
    '$list_map'('$term_arg0'(get, 1), CNs0, Rs0),
    '$term_cycles'(Term, Rs1),
    '$list_foldl'('$bindings_simplify'(Rs0), Rs1, Rs, []),
    '$binding_names'(numericals, Ts, Ns, Rs, CNs, CNs0), !,
    % Write.
    '$term_to_chars'(Term, VNs, CNs, SQ, DQ, I, Cs0, Cs).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Stream.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

open_stream_with_chars(Cs, Modes, Options0, Stream) :-
    % Mode: [read,write,create,append,truncate]
    '$list_reversed'(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    '$list_element'(Options, type(T)),
    '$list_element'(Options, reposition(R)),
    '$list_element'(Options, eof_action(EoS)),
    '$list_element'(Options, alias(A)), !,
    % '$stream_open'(chars(Cs,Modes,Type,Reposition,EoS,Alias), Stream).
    % '$stream_open'(chars, Cs, M, T, R, EoS, A, Stream).
    '$open_with_chars'(Cs, Modes, T, R, EoS, A, Stream).

stream_from_file(Path, Modes, Options0, Stream) :-
    % Mode: [read,write,create,append,truncate]
    '$list_reversed'(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    '$list_element'(Options, type(T)),
    '$list_element'(Options, reposition(R)),
    '$list_element'(Options, eof_action(EoS)),
    '$list_element'(Options, alias(A)), !,
    % '$stream_open'(file(Path,Modes,Type,Reposition,EoS,Alias), Stream).
    % '$stream_open'(file, Path, M, T, R, EoS, A, Stream).
    '$stream_from_file'(Path, Modes, T, R, EoS, A, Stream).

stream_close(Stream, Options0) :-
    '$list_reversed'([force(false)|Options0], Options),
    '$list_element'(Options, force(Force)), !,
    '$stream_close'(Stream, Force).

write_to_stream(Stream, Options0, Term) :-
    '$list_reversed'(
        [variable_names([]),cycle_names([]),squote(true),dquote(false),ops(false)|Options0],
        Options
    ),
    '$list_element'(Options, variable_names(VNs0)),
    '$list_element'(Options, cycle_names(CNs0)),
    '$list_element'(Options, squote(SQ)),
    '$list_element'(Options, dquote(DQ)),
    '$list_element'(Options, ops(I)), !,
        % TODO: in '$write_term'/6?
    % Extract.
    '$list_map'('$term_arg0'(get, 0), VNs0, Ns0),
    '$list_map'('$term_arg0'(get, 0), CNs0, Ns1),
    '$list_append'(Ns0, Ns1, Ns),
    '$list_map'('$term_arg0'(get, 1), VNs0, Ts0),
    '$list_map'('$term_arg0'(get, 1), CNs0, Ts1),
    '$list_append'(Ts0, Ts1, Ts),
    % Variables.
    '$unique_variables'(Term, Vs),
    '$binding_names'(fabricated, Ts, Ns, Vs, VNs, VNs0),
    % Cycles.
    '$list_map'('$term_arg0'(get, 1), CNs0, Cs0),
    '$term_cycles'(Term, Cs1),
    '$list_foldl'('$bindings_simplify'(Cs0), Cs1, Cs, []),
    '$binding_names'(numericals, Ts, Ns, Cs, CNs, CNs0), !,
    % Write.
    % '$stream_write'(term(VNs,CNs,SQ,DQ,I), Stream, Term).
    '$stream_write'(Stream, VNs, CNs, SQ, DQ, I, Term).

put_byte(_Stream, Byte) :-
    '$variable'(Byte),
    throw(error(instantiation_error,put_byte/2)).
put_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ '$integer'(Byte),
    throw(error(type_error(byte,Byte),put_byte/2)).
put_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0),
    throw(error(type_error(byte,Byte),put_byte/2)).
put_byte(Stream, Byte) :-
    % '$stream_put'(byte, Stream, Byte).
    '$put_byte'(Stream, Byte).

put_char(_Stream, Char) :-
    '$variable'(Char),
    throw(error(instantiation_error,put_char/2)).
put_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ '$atom'(Char), !,
    throw(error(type_error(character,Char),put_char/2)).
put_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),put_char/2)).
put_char(Stream, Char) :-
    % '$stream_put'(char, Stream, Char).
    '$put_char'(Stream, Char).

write(A) :-
    '$write_atomic'(user_output, A).

writeq(A) :-
    write_to_stream(user_output, [ops(true)], A).

nl :-
    '$put_char'(user_output, '\n').

nl(Stream) :-
    '$put_char'(Stream, '\n').

flush_stream(Stream) :-
    '$stream_flush'(Stream).

peek_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ '$integer'(Byte), !,
    throw(error(type_error(integer,Byte),peek_byte/2)).
peek_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0), !,
    throw(error(type_error(byte,Byte),peek_byte/2)).
peek_byte(Stream, Byte) :-
    % '$stream_peek'(byte, Stream, Byte).
    '$peek_byte'(Stream, Byte).

peek_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ '$atom'(Char, 1), !,
    throw(error(type_error(character,Char),peek_char/2)).
peek_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),peek_char/2)).
peek_char(Stream, Char) :-
    % '$stream_peek'(char, Stream, Char).
    '$peek_char'(Stream, Char).

get_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ '$integer'(Byte), !,
    throw(error(type_error(integer,Byte),get_byte/2)).
get_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0), !,
    throw(error(type_error(byte,Byte),get_byte/2)).
get_byte(Stream, Byte) :-
    % '$stream_get'(byte, Stream, Byte).
    '$get_byte'(Stream, Byte).

get_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ '$atom'(Char), !,
    throw(error(type_error(atom,Char),get_char/2)).
get_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),get_char/2)).
get_char(Stream, Char) :-
    % How to handle instantiation error?
    % can_be(char, Char, get_char/2),
    % can_be(stream(text), Stream, get_char/2),
    % '$stream_get'(char, Stream, Char).
    '$get_char'(Stream, Char).

stream_read(Stream, Options0, Term) :-
    '$list_reversed'(
        [variables(_),variable_names(_),singletons(_)|Options0],
        Options
    ),
    '$list_element'(Options, variables(Vs)),
    '$list_element'(Options, variable_names(VNs)),
    '$list_element'(Options, singletons(Ss)), !,
    % '$stream_read'(term(Vs,VNs,Ss), Stream, Term).
    '$stream_read'(Stream, Vs, VNs, Ss, Term).

stream_property(Stream, file_name(F)) :-
    % '$stream_get'(file_name, Stream, Name).
    '$stream_file_name'(Stream, F).
stream_property(Stream, modes(Modes)) :-
    % '$stream_get'(modes, Stream, Modes).
    '$stream_modes'(Stream, Modes).
stream_property(Stream, alias(Alias)) :-
    % '$stream_get'(alias, Stream, Alias).
    '$stream_alias'(Stream, Alias).
stream_property(Stream, end_of_stream(Eos)) :-
    % '$stream_get'(eos(true), Stream, Eos).
    '$stream_eos'(Stream, true, Eos).
stream_property(Stream, eof_action(EofA)) :-
    % '$stream_get'(eofa, Stream, EofA).
    '$stream_eof_action'(Stream, EofA).
stream_property(Stream, reposition(Bool)) :-
    % '$stream_get'(reposition, Stream, Bool).
    '$stream_reposition'(Stream, Bool).
stream_property(Stream, type(Type)) :-
    % '$stream_get'(type, Stream, Type).
    '$stream_type'(Stream, Type).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Log.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$log_single'(A, '_'=A).

'$log_names'(Term, VNs) :-
    '$single_variables'(Term, Vs0),
    '$unique_variables'(Vs0+Term, Vs),
    '$list_append'(Vs0, Vs1, Vs),
    '$list_map'('$log_single', Vs0, VNs0),
    '$binding_names'(numbervars, [], [], Vs1, VNs1, []),
    '$list_append'(VNs0, VNs1, VNs).

'$log_space'(Cs0, Cs1, Cs) :-
    '$list_skip_max'(S, _, Cs0, _),
    '$integer_add'(1, S0, S),
    '$list_skip_max'(S0, S0, Cs0, [C|_]),
    '$atom'(C),
    '$list_element'("#$&*+-./:<=>?@\\^~", C), !,
    '$list_append'(" .\n", Cs, Cs1).
'$log_space'(_, Cs1, Cs) :-
    '$list_append'(".\n", Cs, Cs1).

'$log_term'(Term, Cs0, Cs) :-
    '$log_names'(Term, VNs),
    Os = [variable_names(VNs),ops(true),squote(true),dquote(true)],
    term_to_chars(Term, Os, Cs0, Cs1),
    '$log_space'(Cs0, Cs1, Cs).

'$log_warn'(Se, T) :-
    '$list_append'("% ", Cs0, Cs),
    '$log_term'(T, Cs0, []),
    '$list_map'('$stream_put'(char, Se), Cs),
    '$stream_flush'(Se).

'$log_warn'(Se, G, T) :-
    catch(\+ G, _, true),
    '$log_warn'(Se, T),
    false.
'$log_warn'(_, _, _).

'$log_error'(Se, T) :-
    '$log_warn'(Se, T),
    '$halt'(1).

'$log_error'(Se, G, T) :-
    catch(\+ G, _, true),
    '$log_warn'(Se, T),
    '$halt'(1).
'$log_error'(_, _, _).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Term Expansion.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$te_load'(C) :-
    '$variable'(C),
    throw(error(instantiation_error,'$te_load'/1)).
'$te_load'(C) :-
    '$te_storage'(Key),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, C),
    %% '$istorage_remove'(Key, Idx, C),
    '$istorage_list'(fifo, Key, Cs, []),
    '$pdb_delink',
    '$pdb_remove'([term_expansion/3]),
    '$pdb_compile'(Cs).

'$te'(_, TEs) :-
    '$list_skip_max'(_, _, TEs, Tail),
    '$term_functor'(Tail, N, A),
    []/0 \= N/A, !,
    false.
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(_,_,Ts)),
    nonvariable(Ts),
    throw(error(expansion_uninstantiation(T0,Ts),_)).
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(_,Ts0,Ts)),
    '$list_skip_max'(_, _, Ts0, Ts1),
    Ts1 \== Ts,
    throw(error(expansion_bindings(T0,Ts0,Ts),_)).
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(T,_,_)),
    \+ subsumes(T, T0),
    throw(error(expansion_uninstantiation(T0,T),_)).
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(_,Ts,[])),
    \+ acyclic(Ts),
    throw(error(expansion_cycle(T0,Ts),_)).
'$te'(T0, TEs) :-
    '$list_element'(TEs, term_expansion(_,Ts,[])),
    '$list_element'(Ts, V),
    variable(V),
    throw(error(expansion_variable(T0,Ts),_)).
'$te'(T0, [term_expansion(_,Ts0,[]),term_expansion(_,Ts1,[])|_]) :-
    throw(error(expansion_multiple(T0,Ts0,Ts1),_)).
'$te'(_, [_]) :-
    !.
'$te'(T, TEs) :-
    TEs = [_|_],
    throw(error(unreachable_error(T-TEs),_)).

'$term_expand'(T0, _) :-
    '$variable'(T0), !,
    throw(error(instantiation_error,'$term_expand'/2)).
'$term_expand'(T0, Ts) :-
    call_step(term_expansion(T0, _, _), 2, Gs, []),
    Gs = [_|_],
    '$te'(T0, Gs), !,
    [term_expansion(T0,Ts0,[])] = Gs,
    '$list_map'('$term_expand', Ts0, Tss0),
    '$list_append'(Tss0, Ts).
'$term_expand'(T, [T]).

expand_term(T0, T) :-
    '$term_expand'(T0, Ts),
    '$list_element'(Ts, T).

?-
    \+ '$pdb_contains'('$te_storage'/1),
    '$istorage_reserve'(Key),
    '$pdb_compile'(
        [('$te_storage'(Key) :- true),(term_expansion(_,_,_):-false)]
    ).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Goal Expansion.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$ge_load'(C) :-
    '$variable'(C),
    throw(error(instantiation_error,'$ge_load'/1)).
'$ge_load'(C) :-
    '$ge_storage'(Key),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, C),
    %% '$istorage_remove'(Key, Idx, C),
    '$istorage_list'(fifo, Key, Cs, []),
    '$pdb_delink',
    '$pdb_remove'([goal_expansion/2]),
    '$pdb_compile'(Cs).

'$ge'(_, GEs) :-
    '$list_skip_max'(_, _, GEs, Tail),
    '$term_functor'(Tail, N, A),
    []/0 \= N/A, !,
    false.
'$ge'(G0, GEs) :-
    '$list_element'(GEs, goal_expansion(G,_)),
    \+ subsumes(G, G0),
    throw(error(expansion_uninstantiation(G0,G),_)).
'$ge'(G0, GEs) :-
    '$list_element'(GEs, goal_expansion(G0,G)),
    \+ acyclic(G),
    throw(error(expansion_cycle(G0,G),_)).
'$ge'(G0, GEs) :-
    '$list_element'(GEs, goal_expansion(_,V)),
    variable(V),
    throw(error(expansion_variable(G0,V),_)).
'$ge'(G0, GEs) :-
    '$list_element'(GEs, goal_expansion(G0,G)),
    \+ catch('$body'(G), _, false),
    throw(error(expansion_body(G0,G),_)).
'$ge'(G, [goal_expansion(_,G0),goal_expansion(_,G1)|_]) :-
    throw(error(expansion_multiple(G,G0,G1),_)).
'$ge'(_, [_]) :-
    !.
'$ge'(G, GEs) :-
    GEs = [_|_],
    throw(error(unreachable_error(G-GEs),_)).

'$goal_expand'(G0, _) :-
    '$variable'(G0), !,
    throw(error(instantiation_error,'$goal_expand'/2)).
'$goal_expand'(G0, G) :-
    call_step(goal_expansion(G0, _), 2, Gs, []),
    Gs = [_|_],
    '$ge'(G0, Gs), !,
    [goal_expansion(G0,G1)] = Gs,
    '$goal_expand'(G1, G).
'$goal_expand'((G0,G1), G) :-
    !,
    '$goal_expand'(G0, G2),
    '$goal_expand'(G1, G3),
    G = (G2,G3).
'$goal_expand'((G0;G1), G) :-
    !,
    '$goal_expand'(G0, G2),
    '$goal_expand'(G1, G3),
    G = (G2;G3).
'$goal_expand'((G0->G1), G) :-
    !,
    '$goal_expand'(G0, G2),
    '$goal_expand'(G1, G3),
    G = (G2->G3).
'$goal_expand'(G, G).

expand_goal(G0, G) :-
    '$goal_expand'(G0, G).

?-
    \+ '$pdb_contains'('$ge_storage'/1),
    '$istorage_reserve'(Key),
    '$pdb_compile'(
        [('$ge_storage'(Key) :- true),(goal_expansion(_,_):-false)]
    ).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    "Optimizer".
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% '$optimize_query'(Q, _) :-
%     '$term_functor'(Q, N, A),
%     (N/A) \= ((?-)/1), !,
%     throw(error(domain_error(query,Q),'$optimize_query'/2)).
% '$optimize_query'((?-G), _) :-
%     \+ catch('$body'(G), _, false),
%     !,
%     throw(error(domain_error(query,(?-G)),'$optimize_query'/2)).
% '$optimize_query'((?-G0), Q) :-
%     % false,
%     '$optimize_body'(G0, G),
%     G0 \= G,
%     !,
%     '$optimize_query'((?-G), Q).
% '$optimize_query'(C, C).

'$optimize_clause'(C, _) :-
    '$term_functor'(C, N, A),
    N/A \= (:-)/2, !,
    throw(error(domain_error(clause,C),'$optimize_clause'/2)).
'$optimize_clause'((H:-_), _) :-
    '$variable'(H), !,
    throw(error(instantiation_error,'$optimize_clause'/2)).
'$optimize_clause'((H:-G), _) :-
    \+ catch('$body'((H,G)), _, false),
    !,
    throw(error(domain_error(clause,(H:-G)),'$optimize_clause'/2)).
'$optimize_clause'((H:-G), _) :-
    '$list_element'([(_,_),(_;_),(_->_)], H),
    !,
    throw(error(domain_error(clause,(H:-G)),'$optimize_clause'/2)).
'$optimize_clause'((H:-G0), C) :-
    % false,
    '$optimize_body'(G0, G),
    G0 \= G,
    !,
    '$optimize_clause'((H:-G), C).
'$optimize_clause'(C, C).

'$optimize_body'(G0, G) :-
    '$$optimize_body'(G0, G1),
    G0 \= G1, !,
    '$optimize_body'(G1, G).
'$optimize_body'(G, G).

% Depth-first search transformations.
% '$optimize_body'(G, _) :-
%     '$body'(G),
%     false.
'$$optimize_body'((true,G0), G) :-
    % \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((G0,true), G) :-
    % \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((false,_G0), G) :-
    % \+ '$$optimize_body'(_G0, _),
    G = false.
'$$optimize_body'(((G0,false),_G1), G) :-
    % \+ '$$optimize_body'(G0, _),
    % \+ '$$optimize_body'(_G1, _),
    G = (G0,false).
'$$optimize_body'((!,(!,G0)), G) :- % cut.
    % \+ '$$optimize_body'(G0, _),
    G = (!,G0).
'$$optimize_body'(((G0,!),!), G) :- % cut.
    % \+ '$$optimize_body'(G0, _),
    G = (G0,!).
'$$optimize_body'((!,!), !). % cut.
'$$optimize_body'((G0,H), (G,H)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((H,G0), (H,G)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((G0;_G1), G) :- % cut.
    % \+ '$$optimize_body'(G0, _),
    % \+ '$$optimize_body'(_G1, _),
    '$body_first_cut'(G0),
    G = G0.
% '$$optimize_body'((!;_), !). % cut.
'$$optimize_body'((false;G0), G) :-
    % \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((G0;false), G) :-
    % \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((true->G0;G1), G) :- % if-then-else.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    G = G0.
'$$optimize_body'((false->G0;G1), G) :- % if-then-else.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    G = G1.
'$$optimize_body'((!->G0;G1), G) :- % if-then-else.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    G = (true->G0;G1).
'$$optimize_body'((G0->G1;false), G) :- % if-then-else.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    % dif(G1, true),
    % G = ((G0->true),G1).
    '$list_map'(dif(G0), [true,false,!]),
    G = (once(G0),G1).
'$$optimize_body'((G0->H0;H), (G->H0;H)) :- % if-then-else. % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((H0->G0;H), (H0->G;H)) :- % if-then-else. % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((G0;H), (G;H)) :- % walk.
    '$term_functor'(G0, N0, A0),
    dif(N0/A0, (->)/2),
    '$$optimize_body'(G0, G),
    '$term_functor'(G, N, A),
    dif(N/A, (->)/2).
'$$optimize_body'((H;G0), (H;G)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((true->G0), G) :- % if-then.
    % false,
    \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((false->G0), G) :- % if-then.
    % false,
    \+ '$$optimize_body'(G0, _),
    G = false.
'$$optimize_body'((!->G0), G) :- % if-then.
    % false,
    \+ '$$optimize_body'(G0, _),
    G = (true->G0).
'$$optimize_body'((G0->G1), G) :- % if-then.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    % dif(G1, true),
    % G = ((G0->true),G1).
    '$list_map'(dif(G0), [true,false,!]),
    G = (once(G0),G1).
'$$optimize_body'((G0->H), (G->H)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((H->G0), (H->G)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'(G0, G) :-
    G0 =.. [call|[F|As0]],
    '$nonvariable'(F),
    '$term_functor'(F, N, _),
    '$atom'(N),
    F =.. [N|As1],
    '$list_append'(As1, As0, As),
    G1 =.. [N|As],
    catch('$body'(G1), _, false),
    \+ '$body_has_cut'(G1),
    G = G1.
'$$optimize_body'(G0, G) :-
    G0 =.. [call|[F|As0]],
    '$nonvariable'(F),
    '$compound'(F),
    F =.. [N|As1],
    '$list_append'([N|As1], As0, As),
    G =.. [call|As].
'$$optimize_body'(G0, G) :-
    false,
    G0 =.. [call|[N0|As0]],
    '$nonvariable'(N0),
    '$atom'(N0),
    G1 =.. [N0|As0],
    catch('$body'(G1), _, false),
    '$$optimize_body'(G1, G2),
    G2 =.. [N|As],
    G =.. [call|[N|As]].

'$body_first_cut'(!).
'$body_first_cut'((G,_)) :-
    '$body_first_cut'(G).
'$body_first_cut'((G;_)) :-
    '$body_first_cut'(G).
% '$body_first_cut'((true->G)) :-
%     '$body_first_cut'(G).

'$body_has_if_then'((_->_)).
'$body_has_if_then'((G,_)) :-
    '$body_has_if_then'(G).
'$body_has_if_then'((_,G)) :-
    '$body_has_if_then'(G).
'$body_has_if_then'((G;_)) :-
    '$body_has_if_then'(G).
'$body_has_if_then'((_;G)) :-
    '$body_has_if_then'(G).

% '$body'(G_0) :-
%     '$variable'(G_0), !,
%     throw(error(instantiation_error,'$body'/1)).
% '$body'((G0_0,G_0)) :-
%     !,
%     '$body'(G0_0),
%     '$body'(G_0).
% '$body'((G0_0;G_0)) :-
%     !,
%     '$body'(G0_0),
%     '$body'(G_0).
% '$body'((G0_0->G_0)) :-
%     !,
%     '$body'(G0_0),
%     '$body'(G_0).
% '$body'(G_0) :-
%     '$callable'(G_0).

'$is_body'(G_0) :-
    '$variable'(G_0), !,
    false.
'$is_body'((G0_0,G_0)) :-
    !,
    '$is_body'(G0_0),
    '$is_body'(G_0).
'$is_body'((G0_0;G_0)) :-
    !,
    '$is_body'(G0_0),
    '$is_body'(G_0).
'$is_body'((G0_0->G_0)) :-
    !,
    '$is_body'(G0_0),
    '$is_body'(G_0).
'$is_body'(G_0) :-
    '$callable'(G_0).

'$callable'(T) :-
    '$atom'(T), !.
'$callable'(T) :-
    '$compound'(T), !.

'$body_has_cut'(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,'$body_has_cut'/1)).
'$body_has_cut'(!).
'$body_has_cut'((G,_)) :-
    '$body_has_cut'(G).
'$body_has_cut'((_,G)) :-
    '$body_has_cut'(G).
'$body_has_cut'((G;_)) :-
    '$body_has_cut'(G).
'$body_has_cut'((_;G)) :-
    '$body_has_cut'(G).
'$body_has_cut'((_->G)) :-
    '$body_has_cut'(G).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Validation.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% valid(T) :-
%     '$variable'(T),
%     throw(error(instantiation_error,valid/1)).
% valid((H:-G)) :-
%     '$body'(H),
%     \+ construct(H),
%     '$body'(G).
% valid((?-G)) :-
%     '$body'(G).

'$directive'((:-D)) :-
    '$variable'(D),
    throw(error(instantiation_error,directive/1)).
'$directive'((:-_)).

'$construct'(G) :-
    '$term_functor'(G, call, A),
    A @> 0, !.
'$construct'(true).
'$construct'(false).
'$construct'(!).
'$construct'((_,_)).
'$construct'((_;_)).
'$construct'((_->_)).
'$construct'(throw(_)).
'$construct'(catch(_,_,_)).

'$clause'((H:-G)) :-
    '$body'(H),
    \+ '$list_element'([(:-_),(?-_),(_:-_)], H),
    \+ '$construct'(H),
    '$body'(G).

'$query'((?-G)) :-
    '$body'(G).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Compiler.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

?-
    \+ '$pdb_contains'('$clauses_storage'/1),
    '$istorage_reserve'(Key),
    '$pdb_compile'([('$clauses_storage'(Key) :- true)]).

'$compile_overwrite$0'(PI, [C|_]) :-
    '$clause_indicator'(C, PI).

'$compile_overwrite'(PI) :-
    '$pdb_contains'(PI),
    '$pdb_remove'([PI]).

'$compile_overwrite'(_, []).
'$compile_overwrite'(Se, [C0|Cs0]) :-
    Cs1 = [_|_],
    '$clause_indicator'(C0, PI),
    '$list_append'(Cs1, Cs, [C0|Cs0]),
    \+ '$compile_overwrite$0'(PI, Cs), !,
    '$log_warn'(Se, \+ '$compile_overwrite'(PI), overwrite(PI)),
    '$pdb_delink',
    '$pdb_compile'(Cs1),
    '$compile_overwrite'(Se, Cs).

'$compile'(Se) :-
    '$clauses_storage'(Key),
    '$istorage_list'(fifo, Key, Cs, []),
    '$log_error'(Se, '$compile_overwrite'(Se, Cs), system_error(compile)),
    '$istorage_clear'(Key),
    false.
'$compile'(_Se).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Query.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$execute'(G_0, E, Succeed) :-
    '$unique_variables'(G_0, Vs),
    C = (?-([S|Vs]) :- '$pdb_remove'([(?-)/1]), '$gc', G_0, S = true),
    '$pdb_compile'([C]),
    catch(?-([Succeed|Vs]), E0, '$execute_error'(Succeed, E0, E)).

'$execute_error'(false, E, E).

'$post_execute'(Se, State, Err, Succeed, true) :-
    Succeed = false,
    '$variable'(Err),
    term_arg0(1, State, Cs0),
    '$list_append'(Cs0, "false.\n", Cs),
    '$list_map'('$stream_put'(char, Se), Cs), %@
    '$stream_flush'(Se).
'$post_execute'(_, _, _, _, true).

'$last_execute'(false) :-
    !.
'$last_execute'( true).

% terms_equations
'$$terms_equations'([], [true]).
'$$terms_equations'([T|Ts], [T|Ts]).

'$terms_equations'(Err, TNs0, Terms, VNs, CNs) :-
    '$variable'(Err), !,
    % Extract.
    '$list_map'('$term_arg0'(get, 0), TNs0, Ns0),
    '$list_map'('$term_arg0'(get, 1), TNs0, Ts0),
    '$bindings_extract'(TNs0, VNs0, CNs0, _),
    % Variables.
    '$unique_variables'(TNs0, Vs),
    '$binding_names'(fabricated, Ts0, Ns0, Vs, VNs1, []),
    % Cycles.
    '$list_map'('$term_arg0'(get, 1), CNs0, Cs0),
    '$term_cycles'(TNs0, Cs1),
    '$list_foldl'('$bindings_simplify'(Cs0), Cs1, Cs, []),
    '$binding_names'(numericals, Ts0, Ns0, Cs, CNs1, []),
    % Equations.
    '$list_map'('$binding_equation', VNs1, Terms1, VNs2),
    '$list_map'('$binding_equation', CNs1, Terms2, VNs3),
    '$list_map'('$binding_equation', TNs0, Terms0, VNs4),
    '$list_append'([VNs0,VNs1,VNs2,VNs3,VNs4], VNs),
    '$list_append'([CNs0,CNs1], CNs),
    % Remove duplicated and uninteresting variables.
    '$list_append'([Terms0,Terms1,Terms2], Terms3),
    '$list_reversed'(Terms3, RevTerms),
    '$nice'(RevTerms, [], Terms4),
    '$$terms_equations'(Terms4, Terms).
'$terms_equations'(Err, _, Terms, VNs, CNs) :-
    '$unique_variables'(Err, Vs),
    '$term_cycles'(Err, Cs),
    % Bindings.
    '$binding_names'(fabricated, [], [], Vs, VNs0, []),
    '$binding_names'(numericals, [], [], Cs, CNs, []),
    % Equations.
    '$list_map'('$binding_equation', CNs, Terms0, VNs1),
    '$list_append'([VNs0,VNs1], VNs),
    '$list_append'(Terms0, [throw(Err)], Terms).

% nice
'$nice_count'(G_1, E, N0, N) :-
    call(G_1, E), !,
    '$integer_add'(1, N0, N).
'$nice_count'(_, _, N, N).

'$nice_helper1'(0, _, _, _, Ts, Ts).
'$nice_helper1'(1, T, N, Ts0, Ts, [T=N|Ts]) :-
    '$list_map'('$unique_variables', Ts0, Vss),
    '$list_append'(Vss, Vs),
    '$list_foldl'('$nice_count'(==(T)), Vs, 0, 1).
'$nice_helper1'(_, T, N, _, Ts, [N=T|Ts]).

'$nice_helper0'(N=T, Ts0, Ts1, Ts) :-
    '$variable'(T),
    '$list_map'(term_arg0(1), Ts0, Ts2),
    '$list_foldl'('$nice_count'(==(T)), Ts2, 0, I), !,
    '$nice_helper1'(I, T, N, Ts0, Ts1, Ts), !.
'$nice_helper0'(T, _, Ts, [T|Ts]).

'$nice'([], Ts, Ts).
'$nice'([T0|Ts0], Ts1, Ts) :-
    '$nice_helper0'(T0, Ts0, Ts1, Ts2),
    '$nice'(Ts0, Ts2, Ts).

% print
'$print_term'(Os, Prefix, T, Cs0, Cs) :-
    '$list_append'(Prefix, Cs1, Cs0),
    term_to_chars(T, Os, Cs1, Cs).

'$print_terms'(_, [], Cs, Cs).
'$print_terms'(Os, [T|Ts], Cs0, Cs) :-
    term_to_chars(T, Os, Cs0, Cs1),
    '$list_foldl'('$print_term'(Os, ", "), Ts, Cs1, Cs).

'$print_space'(Cs0, Cs1, Cs) :-
    '$list_skip_max'(S, _, Cs0, Cs1),
    '$integer_add'(1, S0, S), S0 @>= 0,
    '$list_skip_max'(S0, S0, Cs0, [C|Cs1]),
%     '$list_append'(_, [C|Cs1], Cs0),
%     '$variable'(Cs1), '$atom'(C), !,
    \+ \+ '$list_element'("#$&*+-./:<=>?@^~\\", C), !,
    Cs1 = [' '|Cs].
'$print_space'(_, Cs, Cs).

'$print_last'(true, Cs0, Cs1) :-
    '$print_space'(Cs0, Cs1, ".\n").
'$print_last'(false, _, []).

'$print_terms'(Se, Cs0, Last, VNs, CNs, Terms) :-
    '$list_append'(Cs0, Cs1, Cs), %@
    Os = [
        variable_names(VNs),
        cycle_names(CNs),
        ops(true),squote(true),dquote(true)
    ],
    '$print_terms'(Os, Terms, Cs1, Cs2),
    '$print_last'(Last, Cs, Cs2),
    '$list_map'('$stream_put'(char, Se), Cs),
    '$stream_flush'(Se).

% read_char
'$read_char'(Se, _, next) :-
    '$list_map'('$stream_put'(char, Se), ";\n"), %@
    '$stream_flush'(Se),
    false.
'$read_char'(Se, State, throw(E)) :-
    '$list_map'('$stream_put'(char, Se), ";\n"), %@
    '$terms_equations'(E, [], Terms, VNs, CNs),
    term_arg0(1, State, Cs0),
    '$print_terms'(Se, Cs0, true, VNs, CNs, Terms).

'$read_char'(Se, Si, State, false) :-
    catch('$decision'(Si, State, R), E, R = throw(E)),
    '$stream_put'(char, Se, '\n'),
    '$stream_flush'(Se),
    '$read_char'(Se, State, R).

% decision
'$decision'(_, S, C, R) :-
    '$list_element'([a], C), !,
    '$term_arg0'(put, 0, S, true),
    R = next.
'$decision'(_, _, C, R) :-
    '$list_element'([;], C), !,
    R = next.
'$decision'(_, _, C, R) :-
    '$list_element'([.], C), !,
    R = throw(interrupt).
'$decision'(Si, S, _, R) :-
    '$stream_get'(char, Si, C), !,
    '$decision'(Si, S, C, R).
'$decision'(_, _, _, next).

'$decision'(_, S, R) :-
    term_arg0(0, S, true), !,
    R = next.
'$decision'(Si, S, R) :-
    '$decision'(Si, S, ?-, R).

'$$query'(Se, Si, VNs0, G) :-
    State = s(false,"   ",_),
    execute_cleanup(
        '$execute'(G, Err, Succeed),
        '$post_execute'(Se, State, Err, Succeed, Last)
    ),
    '$last_execute'(Last),
    '$terms_equations'(Err, VNs0, Terms, VNs, CNs),
    % '$log_warn'(Se, VNs0+[Terms,VNs,CNs]),
    term_arg0(1, State, Cs0),
    '$print_terms'(Se, Cs0, Last, VNs, CNs, Terms),
    % term_arg0(1, State, Cs), '$term_arg0'(put, 0, Cs, ;), %@
    '$read_char'(Se, Si, State, Last),
    !.

'$query'(Se, Si, VNs, G0) :-
    catch('$goal_expand'(G0, G1), E, true),
    '$log_error'(Se, '$variable'(E), expansion_error(goal,?-(G0),E)),
    '$optimize_body'(G1, G),
    '$log_warn'(Se, countall('$$query'(Se, Si, VNs, G), _), query_error).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Directives.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% '$directive_include'(Se, Path0, _, _) :-
%     \+ ground(Path0),
%     '$log_error'(Se, directive_error(include(Path0))).
% '$directive_include'(Se, Path0, _, _) :-
%     \+ '$list_skip_max'(_, _, Path0, []),
%     '$log_error'(Se, directive_error(include(Path0))).
% '$directive_include'(Se, Path0, _, _) :-
%     \+ '$list_map'(atom, Path0),
%     '$log_error'(Se, directive_error(include(Path0))).
% '$directive_include'(Se, Path0, _, _) :-
%     '$list_element'(Path0, C),
%     \+ atom_length(C, 1),
%     '$log_error'(Se, directive_error(include(Path0))).
'$directive_include'(Se, Path0, Q0, Q) :-
    term_arg0(0, Q0, Sgmts0),
    catch('$path_handler'(Path0, Path, Sgmts0, Sgmts), error(E,_), true),
    '$log_error'(Se, variable(E), E),
    \+ '$paths_contains'(Path), !,
    '$paths_insert'(Path),
    '$term_rst0'(0, Q0, Q1),
    term_arg0(0, Q1, Sgmts),
    Options = [type(text),reposition(false),eof_action(eof_code)],
    stream_from_file(Path, [read], Options, Si),
    execute_cleanup('$mchn'(Se, Si, Q1, Q2), stream_close(Si, [])),
    '$term_rst0'(0, Q2, Q),
    term_arg0(0, Q, Sgmts0).
'$directive_include'(_, _, Q, Q).

'$directive'(Se, D, Q0, Q) :-
    \+ '$list_element'([flag(_,_),op(_,_,_),include(_),library(_)], D), !,
    '$log_warn'(Se, unknown_directive(D)),
    Q = Q0.
'$directive'(Se, flag(F,V), Q0, Q) :-
    '$log_error'(Se, '$prolog_flag'(put, F, V), directive_error(flag(F,V))),
    Q = Q0.
'$directive'(Se, op(P,S,N), Q0, Q) :-
    '$log_error'(Se, '$op'(P,S,N), directive_error(op(P,S,N))),
    Q = Q0.
'$directive'(Se, include(Path), Q0, Q) :-
    '$log_error'(Se, '$path'(Path), directive_error(include(Path))),
    '$directive_include'(Se, Path, Q0, Q).
'$directive'(Se, library(Path0), Q0, Q) :-
    '$log_error'(Se, '$path'(Path0), directive_error(library(Path0))),
    '$library'(library(Path0), Path1),
    '$list_append'([Path1,"/",Path0], Path),
    '$directive_include'(Se, Path, Q0, Q).


% path

?-
    \+ '$pdb_contains'('$paths_storage'/1),
    '$istorage_reserve'(Key),
    '$pdb_compile'([('$paths_storage'(Key) :- true)]).

'$path'(Cs) :-
    '$list_skip_max'(_, _, Cs, Tail),
    '$term_functor'(Tail, N, A),
    N/A \= []/0, !,
    false.
'$path'(Cs) :-
    '$list_element'(Cs, C),
    '$variable'(C),
    throw(error(instantiation_error,'$path'/1)).
'$path'(Cs) :-
    '$list_element'(Cs, C),
    \+ atom_length(C, 1), !,
    false.
'$path'(_).

'$paths_insert'(Path) :-
    '$paths_storage'(Key),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, Path).

'$paths_contains'(Path) :-
    \+ \+ '$$paths_contains'(Path).

'$$paths_contains'(Path) :-
    '$paths_storage'(Key),
    '$istorage_list'(fifo, Key, Paths, []),
    '$list_element'(Paths, Path), !.

'$segment'(Sgmt, Path0, Path) :-
    '$list_append'(Sgmt0, [/|Path1], Path0), !,
    Sgmt = Sgmt0,
    Path = Path1.
    % '$list_map'(dif(/), Sgmt).

'$join'(C, Segment, Path0, Path) :-
    '$list_append'(Path0, [C|Segment], Path).

'$file_extension'(File0, File) :-
    '$list_append'(_, ".pl", File0), !,
    File = File0.
'$file_extension'(File0, File) :-
    '$list_append'(File0, ".pl", File).

'$path_handler'(Path0, _, _, _) :-
    '$list_last'(Path0, /), !,
    throw(error(domain_error(path,Path0),path_handler/4)).
% Absolute path case.
'$path_handler'([/|Path0], Path, _, Segments) :-
    !,
    '$list_foldl'('$segment', Segments0, Path0, File0),
    \+ '$list_element'(File0, /), !,
    Segments = [""|Segments0],
    '$file_extension'(File0, File), !,
    '$list_append'(Segments, [File], [Segment1|Segments1]),
    '$list_foldl'('$join'(/), Segments1, Segment1, Path1),
    '$canonicalize'(Path1, Path).
% Relative path case.
'$path_handler'(Path0, Path, Segments0, Segments) :-
    '$list_foldl'('$segment', Segments1, Path0, File0),
    \+ '$list_element'(File0, /), !,
    '$file_extension'(File0, File), !,
    '$list_append'(Segments0, Segments1, Segments),
    '$list_append'(Segments, [File], [Segment2|Segments2]),
    '$list_foldl'('$join'(/), Segments2, Segment2, Path1),
    '$canonicalize'(Path1, Path).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Clause.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$clause_indicator'((H:-_), N/A) :-
    '$term_functor'(H, N, A),
    atom(N).

'$clause_insert'(C) :-
    '$clauses_storage'(Key),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, C).

'$clause$0'(Se, PI, C) :-
    PI = term_expansion/3, !,
    '$compile'(Se),
    '$te_load'(C).
'$clause$0'(Se, PI, C) :-
    PI = goal_expansion/2, !,
    '$compile'(Se),
    '$ge_load'(C).
'$clause$0'(_, _, C) :-
    '$clause_insert'(C).

'$clause'(Se, (H:-G0)) :-
    catch('$goal_expand'(G0, G1), E, true),
    '$log_error'(Se, '$variable'(E), expansion_error(goal,(H:-G0),E)),
    '$optimize_body'(G1, G),
    term_functor(H, PI),
    '$clause$0'(Se, PI, (H:-G)).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Conversion.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$conversion$0'(_, PI, T0, T) :-
    \+ \+ '$list_element'([(:-)/1,(?-)/1,(:-)/2], PI), !,
    T = T0.
'$conversion$0'(Se, _, T0, T) :-
    '$log_error'(Se, '$clause'((T0:-true)), term_error(T0)),
    T = (T0:-true).

'$conversion'(Se, T0, T) :-
    '$term_functor'(T0, N, A),
    '$log_error'(Se, atom(N), term_error(T0)),
    '$conversion$0'(Se, N/A, T0, T).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Process.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$process_directive'(Se, E, Q0, Q) :-
    \+ '$directive'(E), !,
    '$log_warn'(Se, directive_error(E)),
    '$compile'(Se).
'$process_directive'(Se, (:-D), Q0, Q) :-
    '$compile'(Se),
    '$directive'(Se, D, Q0, Q).

'$process_query'(Se, _, _, R) :-
    \+ '$query'(R), !,
    '$log_warn'(Se, query_error(R)),
    '$compile'(Se).
'$process_query'(Se, Si, VNs, ?-(G)) :-
    '$compile'(Se),
    '$query'(Se, Si, VNs, G).

'$process'(_, _, _, T, _, _) :-
    '$variable'(T),
    throw(error(instantiation_error,'$process'/3)).
'$process'(Se, _, _, (:-D), Q0, Q) :-
    '$process_directive'(Se, (:-D), Q0, Q).
% '$process'(Se, _, _, (:-D), Q0, Q) :-
%     E = (:-D),
%     '$log_error'(Se, '$directive'(E), directive_error(E)),
%     '$compile'(Se),
%     '$directive'(Se, D, Q0, Q).
'$process'(Se, Si, VNs, (?-G), Q0, Q) :-
    '$process_query'(Se, Si, VNs, (?-G)),
    Q = Q0.
% process(Se, Si, VNs, (?-G), Q0, Q) :-
%     R = (?-G),
%     '$log_error'(Se, query(R), query_error(R)),
%     compile(Se),
%     query(Se, Si, VNs, G, Q0, Q).
'$process'(Se, _, _, (H:-G), Q0, Q) :-
    C = (H:-G),
    '$log_error'(Se, '$clause'(C), clause_error(C)),
    '$clause'(Se, C),
    Q = Q0.


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Machine.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$read_error'(error(E0,_), E) :-
    '$nonvariable'(E0), !,
    E = E0.
'$read_error'(E, throw(E)).

'$read'(Se, Si, E0, _, _, _, T, VNs) :-
    '$nonvariable'(E0), !,
    '$read_error'(E0, E),
    '$log_warn'(Se, E),
    '$read'(Se, Si, T, VNs).
    % '$log_error'(Se, E),
'$read'(Se, Si, _, _, T0, _, T, VNs) :-
    '$variable'(T0), !,
    '$log_warn'(Se, term_error(T0)),
    '$read'(Se, Si, T, VNs).
    % '$log_error'(Se, E),
'$read'(Se, _, _, Ss, T, VNs, T, VNs) :-
    term_functor(T, F),
    '$single_variables'(Se, F, T, Ss).

% read_term
'$read'(Se, Si, T, VNs) :-
    catch('$stream_read'(Si, _, VNs0, Ss, T0), E, true),
    '$read'(Se, Si, E, Ss, T0, VNs0, T, VNs).

'$sv_filter'(N=_, S0, S) :-
    atom_chars(N, ['_'|_]), !,
    S = S0.
'$sv_filter'(N=V, [N=V|S], S).

'$sv_head'((H:-_), T) :-
    '$nonvariable'(H), !,
    T = H.
'$sv_head'(T, T).

'$sv_log'(_, _, []).
'$sv_log'(Se, F, [VN0|VNs0]) :-
    VNs = [VN0|VNs0],
    '$list_map'(term_arg0(1), VNs, Vs),
    Os = [variable_names(VNs),ops(true),dquote(true)],
    '$list_append'("% ", Cs0, Cs),
    term_to_chars(single_variables(F,Vs), Os, Cs0, ".\n"),
    '$list_map'('$stream_put'(char, Se), Cs),
    '$stream_flush'(Se), !.

'$single_variables'(_, F, _, _) :-
    \+ \+ '$list_element'([(:-)/1,(?-)/1], F), !.
'$single_variables'(Se, _, T, VNs0) :-
    '$list_foldl'('$sv_filter', VNs0, VNs, []),
    '$sv_head'(T, H),
    term_functor(H, F),
    '$sv_log'(Se, F, VNs).


% Machine
'$mchn'(Se, Si, Q0, Q) :-
    '$read'(Se, Si, T, VNs), !,
    catch('$term_expand'(T, Ts0), E, true),
    '$log_error'(Se, '$variable'(E), expansion_error(term,T,E)),
    '$list_map'('$conversion'(Se), Ts0, Ts),
    '$list_foldl'('$process'(Se, Si, VNs), Ts, Q0, Q1),
    '$mchn'(Se, Si, Q1, Q).
'$mchn'(Se, _, Q0, Q) :-
    % stream_close(Si, []),
    '$compile'(Se),
    Q = Q0.


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Start.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$argument_process'(_, T, ["-l",Cs|Css], Css) :-
    !, T = i(Cs).
'$argument_process'(_, T, ["-g",Cs|Css], Css) :-
    !, T = q(Cs).
'$argument_process'(_, T, ["-t",Cs|Css], Css) :-
    !, T = t(Cs).
'$argument_process'(Se, _, [Cs], _) :-
    '$log_error'(Se, single_argument(Cs)).
'$argument_process'(Se, _, [Cs|_], _) :-
    '$log_error'(Se, unknown_argument(Cs)).

'$argument_execute'(Se, G) :-
    '$execute'(G, E, _),
    '$log_error'(Se, variable(E), G+E),
    false.
'$argument_execute'(_, _).

'$argument_execute'(Se, i(Cs), s(Q0,Gs0), s(Q,Gs)) :-
    '$process_directive'(Se, (:-include(Cs)), Q0, Q1),
    Q = Q1,
    Gs = Gs0.
'$argument_execute'(Se, t(Cs0), s(Q0,Gs0), s(Q,Gs)) :-
    '$list_append'(Cs0, "\n.", Cs),
    catch(term_from_chars(G, [], Cs, _), error(E,_), true),
    '$log_error'(Se, variable(E), E+Cs0),
    Q = Q0,
    Gs = [G|Gs0].
'$argument_execute'(Se, q(Cs0), S0, S) :-
    '$list_append'(Cs0, "\n.", Cs),
    catch(term_from_chars(G, [], Cs, _), error(E,_), true),
    '$log_error'(Se, variable(E), E+Cs0),
    '$argument_execute'(Se, G),
    S = S0.

'$args'(Se, Q0, Q) :-
    '$args'([_|Css0]),
    '$list_append'(Css0, ["--"], Css1),
    once('$list_append'(Css2, ["--"|_], Css1)),
    once('$list_foldl'('$argument_process'(Se), Ts, Css2, [])),
    '$list_foldl'('$argument_execute'(Se), Ts, Q0, Q),
    '$gc'.

% '$start' :-
%     '$prolog_flag'(put, occurs_check, true),
%     Se = stream(2),
%     Si = stream(0),
%     Q0 = s(["."],_),
%     catch('$mchn'(Se, Si, Q, _), E, true),
%     '$log_error'(Se, variable(E), E).
'$start' :-
    '$prolog_flag'(put, occurs_check, true),
    Se = stream(2),
    Si = stream(0),
    Q0 = s(["."],_),
    catch('$args'(Se, s(Q0,['$mchn'(Se,Si,Q,_)]), s(Q,[G|_])), E, true),
    '$log_error'(Se, variable(E), E),
    catch(G, E, true),
    '$log_error'(Se, variable(E), system_error+E).

% initialize_term_expansion(Cs) :-
%     Cs = [
%         % (term_expansion((:-op(P,S,A)), Ts, Ts) :- '$op'(P, S, A)),
%         % (term_expansion((:-flag(F,V)), Ts, Ts) :- '$flag'(F, V)),
%         % (term_expansion((:-include(File)), Ts, Ts) :- '$include'(File)),
%         (   term_expansion(
%                 term_expansion(T0,T),
%                 [term_expansion(T0,[T|Ts0],Ts0)|S],
%                 S
%             ) :-
%                 true
%         ),
%         (   term_expansion((H:-G), S0, S) :-
%                 nonvar(H),
%                 term_expansion(T0,T) = H,
%                 [(term_expansion(T0,[T|Ts0],Ts0):-G)|S] = S0
%         )
%     ].

?- '$start'.
