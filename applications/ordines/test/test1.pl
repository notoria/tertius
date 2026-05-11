:- op(9, fy, fy).
:- op(9, yf, yf).

test :-
    writeq(fy(yf(1))), nl, % fy 1 yf
    false.
test :-
    writeq(yf(fy(1))), nl, % (fy 1)yf
    false.
test :-
    writeq(yf(fy(yf(fy(1))))), nl, % (fy (fy 1)yf)yf
    false.
