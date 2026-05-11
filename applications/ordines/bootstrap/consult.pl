/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    consult/1.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

consult(Path) :-
    '$variable'(Path),
    throw(error(instantiation_error,consult/1)).
consult(Path0) :-
    atom_chars(Path0, Path),
    consult_from_file(Path).

consult_from_stream(Stream) :-
    '$load_from_stream'(Stream, Ts),
    '$pdb_delink',
    '$compile'(Ts).
    % catch(
    %     '$load_from_stream'(Stream),
    %     error(E,_),
    %     throw(error(E,consult_from_stream/1))
    % ).

consult_from_file(Path) :-
    '$load_from_file'(Path, Ts),
    '$pdb_delink',
    '$compile'(Ts).
    % catch(
    %     '$consult_from_file'(Path),
    %     error(E,_),
    %     throw(error(E,consult_from_file/1))
    % ).
