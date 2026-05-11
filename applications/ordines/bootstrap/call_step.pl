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
