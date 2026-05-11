% features=num,memory,interrupt
% ORDINES_MEMORY=4000

query :-
    functor(F, a, 1048576),
    repeat,
    false,
    F = _.
