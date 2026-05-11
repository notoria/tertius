:- op(9, yf, yf).
:- op(9, xfy, xfy).

test :-
    writeq(yf(xfy(1,2))), nl, % (1 xfy 2)yf
    false.
test :-
    writeq(xfy(1,yf(2))), nl, % 1 xfy 2 yf
    false.
