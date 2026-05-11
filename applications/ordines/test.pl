/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Operators.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

?-('$put_operator'(1200, xfx, :-)).
?-('$put_operator'(1200,  fx, ?-)).
?- '$put_operator'(1200,  fx, :-).
% ?- '$put_operator'(1100, xfy, ;).
% ?- '$put_operator'(1050, xfy, ->).
%?- '$put_operator'(1000, xfy, ',').

% ?- '$put_operator'(900,  fy, \+).
% 
% ?- '$put_operator'(700, xfx, =).
% ?- '$put_operator'(700, xfx, \=).
% ?- '$put_operator'(700, xfx, =..).
% 
% ?- '$put_operator'(700, xfx, ==).
% ?- '$put_operator'(700, xfx, \==).
% ?- '$put_operator'(700, xfx, @=).
% ?- '$put_operator'(700, xfx, @\=).
% ?- '$put_operator'(700, xfx, @<).
% ?- '$put_operator'(700, xfx, @>).
% ?- '$put_operator'(700, xfx, @=<).
% ?- '$put_operator'(700, xfx, @>=).
% 
% ?- '$put_operator'(700, xfx, is).
% ?- '$put_operator'(700, xfx, =:=).
% ?- '$put_operator'(700, xfx, =\=).
% ?- '$put_operator'(700, xfx, <).
% ?- '$put_operator'(700, xfx, >).
% ?- '$put_operator'(700, xfx, =<).
% ?- '$put_operator'(700, xfx, >=).
% 
% ?- '$put_operator'(500, yfx, +).
% ?- '$put_operator'(500, yfx, -).
% ?- '$put_operator'(500, yfx, /\).
% ?- '$put_operator'(500, yfx, \/).
% 
% ?- '$put_operator'(400, yfx, *).
?- '$put_operator'(400, yfx, /).
% ?- '$put_operator'(400, yfx, //).
% ?- '$put_operator'(400, yfx, div).
% ?- '$put_operator'(400, yfx, mod).
% ?- '$put_operator'(400, yfx, rem).
% ?- '$put_operator'(400, yfx, <<).
% ?- '$put_operator'(400, yfx, >>).
% 
% ?- '$put_operator'(200, xfx, **).
% 
% ?- '$put_operator'(200, xfy, ^).
% 
% ?- '$put_operator'(200, fy, -).
% ?- '$put_operator'(200, fy, \).

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Exception.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Source: http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.57.4354

catch(G, C, R) :-
    '$get_block'(Block),
    '$catch'(G, C, R, Block).

'$catch'(G, C, R, Block) :-
    % Install new block.
    '$get_b'(NewBlock),
    '$put_block'(NewBlock),
    call(G),
    '$end_block'(Block, NewBlock).
'$catch'(G, C, R, Block) :-
    % Reset.
    '$put_block'(Block),
    % Recorded ball.
    '$get_ball'(Ball),
    '$found_ball'(Ball, C, R).

'$found_ball'(Ball, Ball, R) :-
    !,
    '$erase_ball',
    call(R).
'$found_ball'(_, _, _) :-
    '$unwind_stack'.

'$end_block'(Block, NewBlock) :-
    % Reset block.
    '$put_block'(Block),
    '$clean_block'(NewBlock).
'$end_block'(Block, NewBlock) :-
    % Reset block.
    '$put_block'(NewBlock),
    false.

'$unwind_stack' :-
    '$get_block'(Block),
    '$put_b'(Block),
    false.

% It must be considered undefined behaviour if the error isn't caught.
% In this implementation, only failure happens.
throw(Ball) :-
    '$term_variable'(Ball),
    throw(error(instantiation_error,throw/1)).
throw(Ball) :-
    '$put_ball'(Ball),
    '$unwind_stack'.

/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Utils.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% '$list_append'([], []).
% '$list_append'([Es0|Ess], Es) :-
%     '$list_append'(Es0, Es1, Es),
%     '$list_append'(Ess, Es1).
% 
% '$list_append'([], Es, Es).
% '$list_append'([E|Es0], Es1, [E|Es]) :-
%     '$list_append'(Es0, Es1, Es).
% 
% '$list_element'([E|_], E).
% '$list_element'([_|Es], E) :-
%     '$list_element'(Es, E).
% 
% '$list_foldl'(_, [], S, S).
% '$list_foldl'(G_3, [E|Es], S0, S) :-
%     call(G_3, E, S0, S1),
%     '$list_foldl'(G_3, Es, S1, S).
% 
% '$list_last'([E0|Es], E) :-
%     '$list_last'(Es, E0, E).
% 
% '$list_last'([], E, E).
% '$list_last'([E0|Es], _, E) :-
%     '$list_last'(Es, E0, E).
% 
% '$list_map'(G_1, []).
% '$list_map'(G_1, [E|Es]) :-
%     call(G_1, E),
%     '$list_map'(G_1, Es).
% 
% '$list_map'(G_2, [], []).
% '$list_map'(G_2, [E0|Es0], [E|Es]) :-
%     call(G_2, E0, E),
%     '$list_map'(G_2, Es0, Es).
% 
% '$list_map'(G_3, [], [], []).
% '$list_map'(G_3, [E0|Es0], [E1|Es1], [E|Es]) :-
%     call(G_3, E0, E1, E),
%     '$list_map'(G_3, Es0, Es1, Es).
% 
% '$list_reversed'(Es0, Es) :-
%     '$list_equisized'(Es0, Es),
%     '$list_reversed'(Es0, [], Es).
% 
% '$list_reversed'([], Es, Es).
% '$list_reversed'([E|Es0], Es1, Es) :-
%     '$list_reversed'(Es0, [E|Es1], Es).
% 
% % list_congruent([], []).
% '$list_equisized'([], []).
% '$list_equisized'([_|As], [_|Bs]) :-
%     '$list_equisized'(As, Bs).
% 
/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Test.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

?- throw(err).
?- '$write_atomic'(stream(1), 'hello world!\n').
