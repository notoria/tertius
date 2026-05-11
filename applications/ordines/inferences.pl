
% /* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
%     inferences/2
% - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */
% 
% inferences(G_0, C) :-
%     '$inferences'(G_0, C).
% 
% compile :- Is = [
%         control(allocate(4)),
%         get(variable(y(0)),x(1)), % To unify later.
%         get(variable(y(1)),x(0)),
%         put(variable(y(2)),x(0)),
%         control(call('$inferences'/1),4),
%         put(value(y(1)),x(0)),
%         control(call(call/1),4),
%         put(variable(y(3)),x(0)),
%         control(call('$inferences'/1),4),
%         put(variable(y(2)),x(0)),
%         control(deallocate),
%         control(proceed)
%     ],
%     '$compiler_assemble'('$inferences'/2, Is).

inferences(G_0) :-
    S = s(_,_),
    '$b'(get, B),
    '$inferences'(S, G_0, B).

'$inferences'(S, G_0, B0) :-
    '$b'(get, B1),
    '$inferences'(H0),
    '$term_arg0'(put, 0, S, H0),
    call(G_0),
    0 = 0,
    '$inferences'(I),
    '$b'(get, B),
    S = s(I0,_),
    '$integer_add'(Count0, I0, I),
    '$integer_add'(Count, 3, Count0),
    '$write_atomic'(user_error, '   % Inferences: '),
    '$write_atomic'(user_error, Count),
    '$write_atomic'(user_error, '\n'),
    '$stream_flush'(user_error),
    '$inferences_reset'(S, B1, B, B0).
'$inferences'(S, _G_0, _B0) :-
    '$inferences'(I),
    S = s(I0,_),
    '$integer_add'(Count0, I0, I),
    '$integer_add'(Count, 3, Count0),
    '$write_atomic'(user_error, '   % Inferences: '),
    '$write_atomic'(user_error, Count),
    '$write_atomic'(user_error, '\n'),
    '$stream_flush'(user_error),
    false.

'$inferences_reset'(_, B, B, B0) :-
    '$b'(put, B0).
'$inferences_reset'(_, _, _, _).
'$inferences_reset'(S, _, _, _) :-
    '$inferences'(H),
    % '$integer_add'(1, H0, H),
    '$term_arg0'(put, 0, S, H),
    false.
