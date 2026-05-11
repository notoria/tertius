:- include("format.pl").

log(So, L, N, T) :-
    '$integer_shr'(L, N, N0),
    '$integer_shl'(L, N0, N),
    portray_clause(So, T),
    '$stream_flush'(So),
    false.
log(_, _, _, _).
