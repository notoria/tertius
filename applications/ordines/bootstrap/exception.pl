/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Exception.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% Source: http://citeseerx.ist.psu.edu/viewdoc/summary?doi=10.1.1.57.4354

catch(G, C, R) :-
    '$block'(get, Block),
    '$catch'(G, C, R, Block).

'$catch'(G, _, _, Block) :-
    % Install new block.
    '$b'(get, NewBlock),
    '$block'(put, NewBlock),
    call(G),
    '$end_block'(Block, NewBlock).
'$catch'(_, C, R, Block) :-
    % Reset.
    '$block'(put, Block),
    % Recorded ball.
    '$ball'(get, Ball),
    '$found_ball'(Ball, C, R).

'$found_ball'(Ball, Ball, R) :-
    !,
    '$ball'(erase, _),
    call(R).
'$found_ball'(_, _, _) :-
    '$unwind_stack'.

'$end_block'(Block, NewBlock) :-
    % Reset block.
    '$block'(put, Block),
    '$block'(clean, NewBlock).
'$end_block'(_Block, NewBlock) :-
    % Reset block.
    '$block'(put, NewBlock),
    false.

'$unwind_stack' :-
    '$block'(get, Block),
    '$b'(put, Block),
    false.

% It must be considered undefined behaviour if the error isn't caught.
% In this implementation, only failure happens.
throw(Ball) :-
    '$variable'(Ball),
    throw(error(instantiation_error,/(throw,1))).
throw(Ball) :-
    '$ball'(put, Ball),
    '$unwind_stack'.
