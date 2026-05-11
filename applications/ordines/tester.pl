true(T, G_0) :-
    call(G_0),
    term_variant(G_0, T), !.
true(T, G_0) :-
    writeq(true(T)-G_0), nl.

false(G_0) :-
    \+ G_0, !.
false(G_0) :-
    writeq(false-G_0), nl.

error(E, G_0) :-
    catch(G_0, F, true),
    '@error'(E, G_0, F).

'@error'(E, G_0, F) :-
    term_specific(E, F), !.
'@error'(E, G_0, F) :-
    writeq(E-G_0), nl.
