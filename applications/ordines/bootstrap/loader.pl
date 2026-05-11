/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Loader.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$load_from_file'(Path, Terms) :-
    '$list_foldl'(
        '$loader_get', [paths([]),segments(["."]),terms(Ts,Ts)], Q0, Q0
    ),
    '$directive_handler'(include(Path), Q0, Q),
    '$loader_get'(terms(Terms,[]), Q, Q).

'$load_from_stream'(Stream, Terms) :-
    '$list_foldl'(
        '$loader_get', [paths([]),segments(["."]),terms(Ts,Ts)], Q0, Q0
    ),
    '$load_terms'(Stream, Q0, Q),
    '$loader_get'(terms(Terms,[]), Q, Q).

'$loader_get'(
    paths(Paths),
    s(Paths,Segments,Ts0,Ts),
    s(Paths,Segments,Ts0,Ts)
).
'$loader_get'(
    segments(Segments),
    s(Paths,Segments,Ts0,Ts),
    s(Paths,Segments,Ts0,Ts)
).
'$loader_get'(
    term(T),
    s(Paths,Segments,Ts0,Ts),
    s(Paths,Segments,Ts0,Ts)
).
'$loader_get'(
    terms(Ts0,Ts),
    s(Paths,Segments,Ts0,Ts),
    s(Paths,Segments,Ts0,Ts)
).

'$loader_put'(
    paths(Paths),
    s(_,Segments,Ts0,Ts),
    s(Paths,Segments,Ts0,Ts)
).
'$loader_put'(
    segments(Segments),
    s(Paths,_,Ts0,Ts),
    s(Paths,Segments,Ts0,Ts)
).
'$loader_put'(
    terms(Ts0,Ts),
    s(Paths,Segments,_,_),
    s(Paths,Segments,Ts0,Ts)
).

'$loader_push'(
    path(Path),
    s(Paths,Segments,Ts0,Ts),
    s([Path|Paths],Segments,Ts0,Ts)
).
'$loader_push'(
    term(T),
    s(Paths,Segments,Ts0,[T|Ts]),
    s(Paths,Segments,Ts0,Ts)
).

'$load_terms'(Stream, Q0, Q) :-
    '$stream_read'(Stream, _, _, _, Term), %read_from_stream(Stream, [], Term),
    Term \== end_of_file, !,
    '$process_term'(Term, Q0, Q1),
    '$load_terms'(Stream, Q1, Q).
'$load_terms'(Stream, Q, Q).

'$process_term'(T, Q0, Q) :-
    '$variable'(T), !,
    '$loader_push'(term(T), Q0, Q).
% '$process_term'(T, Q0, Q) :-
%     \+ '$valid_clause'(T), !,
%     throw(error(domain_error(clause,T),'$process_term'/3)).
'$process_term'((:-T), Q0, Q) :-
    !, '$directive_handler'(T, Q0, Q).
'$process_term'(T, Q0, Q) :-
    '$loader_push'(term(T), Q0, Q).

'$directive_handler'(D, _, _) :-
    \+ ground(D), !,
    throw(error(instantiation_error,'$directive_handler'/3)).
'$directive_handler'(D, _, _) :-
    \+ '$list_element'([include(_),op(_,_,_),flag(_,_),library(_)], D), !,
    throw(error(domain_error(directive,D),'$directive_handler'/3)).
'$directive_handler'(include(Path0), Q0, Q) :-
    '$loader_get'(segments(Segments0), Q0, Q0),
    '$path_handler'(Path0, Path, Segments0, Segments),
    '$loader_get'(paths(Paths), Q0, Q0),
    \+ '$list_element'(Paths, Path), !,
    '$list_foldl'(
        '$loader_put', [paths([Path|Paths]),segments(Segments)], Q0, Q1
    ),
    Options = [type(text),reposition(false),eof_action(reset)],
    stream_from_file(Path, [read], Options, Stream),
    execute_cleanup(
        '$load_terms'(Stream, Q1, Q2),
        stream_close(Stream, [])
    ),
    '$loader_put'(segments(Segments0), Q2, Q).
'$directive_handler'(include(_), Q, Q).
'$directive_handler'(library(Path0), Q0, Q) :-
    '$loader_get'(segments(Segments0), Q0, Q0),
    '$library'(library(Path0), Path1),
    '$list_append'([Path1,"/",Path0], Path2),
    '$path_handler'(Path2, Path, Segments0, Segments),
    '$loader_get'(paths(Paths), Q0, Q0),
    \+ '$list_element'(Paths, Path), !,
    '$list_foldl'(
        '$loader_put', [paths([Path|Paths]),segments(Segments)], Q0, Q1
    ),
    Options = [type(text),reposition(false),eof_action(reset)],
    stream_from_file(Path, [read], Options, Stream),
    execute_cleanup(
        '$load_terms'(Stream, Q1, Q2),
        stream_close(Stream, [])
    ),
    '$loader_put'(segments(Segments0), Q2, Q).
'$directive_handler'(library(_), Q, Q).
'$directive_handler'(flag(F, V), Q, Q) :-
    '$prolog_flag'(put, F, V).
'$directive_handler'(op(P,S,A), Q, Q) :-
    '$op'(P, S, A).

'$path_handler'(Path0, _, _, _) :-
    '$list_last'(Path0, /), !,
    throw(error(domain_error(invalid_path,Path0),'$path_handler'/4)).
% Absolute path case.
'$path_handler'([/|Path0], Path, _, Segments) :-
    !,
    '$list_foldl'('$segment', Segments0, Path0, File0),
    \+ '$list_element'(File0, /), !,
    Segments = [""|Segments0],
    '$file_extension'(File0, File),
    '$list_append'(Segments, [File], [Segment1|Segments1]),
    '$list_foldl'('$join'(/), Segments1, Segment1, Path1),
    '$canonicalize'(Path1, Path).
% Relative path case.
'$path_handler'(Path0, Path, Segments0, Segments) :-
    '$list_foldl'('$segment', Segments1, Path0, File0),
    \+ '$list_element'(File0, /), !,
    '$list_append'(Segments0, Segments1, Segments),
    '$file_extension'(File0, File),
    '$list_append'(Segments, [File], [Segment2|Segments2]),
    '$list_foldl'('$join'(/), Segments2, Segment2, Path1),
    '$canonicalize'(Path1, Path).

'$segment'(Segment, Path0, Path) :-
    '$list_append'(Segment, [/|Path], Path0).

'$file_extension'(File0, File) :-
    '$list_append'(_, ".pl", File0), !,
    File = File0.
'$file_extension'(File0, File) :-
    '$list_append'(File0, ".pl", File).

'$join'(C, Segment, Path0, Path) :-
    '$list_append'(Path0, [C|Segment], Path).
