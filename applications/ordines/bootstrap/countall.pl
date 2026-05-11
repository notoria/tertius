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
