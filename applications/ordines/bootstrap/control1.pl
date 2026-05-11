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
