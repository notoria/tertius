:- op(9, fy, fy).
:- op(9, yfx, yfx).

test :-
    % fy 1 yfx 2
    term_to_chars(fy(yfx(1,2)), [ops(true)], Cs, "\n"),
    '$list_map'(put_char(user_output), Cs),
    false.
test :-
    % (fy 1)yfx 2
    term_to_chars(yfx(fy(1),2), [ops(true)], Cs, "\n"),
    '$list_map'(put_char(user_output), Cs),
    false.
