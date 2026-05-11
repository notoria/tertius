:- include("dcg.pl").

phrase_from_stream(NT, Stream0) :-
    '$phrase_stream'(Stream0, Stream),
    '$from_stream'(Stream, Es),
    phrase(NT, Es).

phrase_to_stream(NT, Stream0) :-
    '$phrase_stream'(Stream0, Stream),
    phrase(NT, Es),
    '$to_stream'(Stream, Es).

'$phrase_stream'(Stream, Stream) :-
    '$compound'(Stream), !.
'$phrase_stream'(Stream0, Stream) :-
    '$stream_alias'(Stream, Stream0).

'$from_stream'(Stream, Es) :-
    '$stream_type'(Stream, Type),
    '$from_stream'(Type, Stream, Es).

'$from_stream'(binary, Stream, Bs) :-
    '$get_bytes'(Stream, _, Bs, []).
'$from_stream'(text, Stream, Cs) :-
    '$get_chars'(Stream, _, Cs, []).

'$to_stream'(Stream, Es) :-
    '$stream_type'(Stream, Type),
    '$to_stream'(Type, Stream, Es).

'$to_stream'(binary, Stream, Bs) :-
    '$put_bytes'(Stream, Bs).
'$to_stream'(text, Stream, Cs) :-
    '$put_chars'(Stream, Cs).

phrase_from_file(NT, Options0, File) :-
    '$list_reversed'([type(text)|Options0], Options),
    '$list_element'(Options, type(T)), !,
    stream_from_file(File, [read], [type(T)], Stream),
    execute_cleanup(
        phrase_from_stream(NT, Stream),
        stream_close(Stream, [])
    ).

phrase_to_file(NT, Options0, File) :-
    '$list_reversed'([type(text)|Options0], Options),
    '$list_element'(Options, type(T)), !,
    stream_from_file(File, [truncate], [type(T)], Stream),
    execute_cleanup(
        phrase_to_stream(NT, Stream),
        stream_close(Stream, [])
    ).
