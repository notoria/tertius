wall_time(G_0) :-
    S = s(_,_),
    '$b'(get, B0),
    '$wall_time'(S, G_0, B0).

'$wall_time'(S, G_0, B0) :-
    '$b'(get, B1),
    '$wall_time'(H0),
    '$term_arg0'(put, 0, S, H0),
    call(G_0),
    '$wall_time'(I),
    '$b'(get, B),
    S = s(I0,_),
    '$float_add'(Dt, I0, I),
    '$write_atomic'(user_error, '   % Wall Time: '),
    '$write_atomic'(user_error, Dt),
    '$write_atomic'(user_error, '\n'),
    '$stream_flush'(user_error),
    '$reset_wall_time'(S, B1, B, B0).
'$wall_time'(S, _G_0, _B0) :-
    '$wall_time'(I),
    S = s(I0,_),
    '$float_add'(Dt, I0, I),
    '$write_atomic'(user_error, '   % Wall Time: '),
    '$write_atomic'(user_error, Dt),
    '$write_atomic'(user_error, '\n'),
    '$stream_flush'(user_error),
    false.

'$reset_wall_time'(_, B, B, B0) :-
    '$b'(put, B0).
'$reset_wall_time'(_, _, _, _).
'$reset_wall_time'(S, _, _, _) :-
    '$wall_time'(H0),
    '$term_arg0'(put, 0, S, H0),
    false.
