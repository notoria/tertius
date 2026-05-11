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
