:- prolog_flag(occurs_check, false).

:- include("puts.pl").

:- include("gets.pl").


test(_, _) :-
    '$prolog_flag'(put, occurs_check, true),
    false.
test(2, 0) :-
    call_nth(put(Xp, Yp), M),
    call_nth(get(Xg, Yg), N),
    Xp = Xg,
    Yp = Yg,
    % term_to_chars(M-N, [ops(true)], Cs, "\n"),
    term_to_chars(M-N, [ops(true)], Cs, [' '|Cs0]),
    term_to_chars(Xp-Yp, [ops(false)], Cs0, "\n"),
    '$list_map'(put_char(user_output), Cs),
    false.
test(2, 1) :-
    call_nth(put(X, Y), M),
    get(X, Y),
    term_to_chars(M, [ops(true)], Cs, "\n"),
    '$list_map'(put_char(user_output), Cs),
    false.
test(2, 2) :-
    call_nth(get(X, Y), M),
    get(X, Y),
    term_to_chars(M, [ops(true)], Cs, "\n"),
    '$list_map'(put_char(user_output), Cs),
    false.

test(3, 0) :-
    call_nth(put(Xp, Yp, Zp), M),
    call_nth(get(Xg, Yg, Zg), N),
    Xp = Xg,
    Yp = Yg,
    Zp = Zg,
    term_to_chars(M-N, [ops(true)], Cs, "\n"),
    '$list_map'(put_char(user_output), Cs),
    false.
test(3, 1) :-
    call_nth(put(X, Y, Z), M),
    get(X, Y, Z),
    term_to_chars(M, [ops(true)], Cs, "\n"),
    '$list_map'(put_char(user_output), Cs),
    false.
test(3, 2) :-
    call_nth(get(X, Y), M),
    get(X, Y),
    term_to_chars(M, [ops(true)], Cs, "\n"),
    '$list_map'(put_char(user_output), Cs),
    false.

