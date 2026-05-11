random_init(s(1,0,0,1)).

random_integer(s(P0,_,_,P3), N) :-
    '@random_constant'(B64),
    % N #= rotl64(23, P0 add64 P3) add64 P0
    '$integer_add'(P0, P3, N0),
    '$integer_and'(B64, N0, N1),
    '@random_rotl'(23, N1, N2),
    '$integer_add'(P0, N2, N3),
    '$integer_and'(B64, N3, N).

random_next(s(P0,P1,P2,P3), s(Q0,Q1,Q2,Q3)) :-
    '@random_constant'(B64),
    % T #= shl64(17, P1)
    '$integer_shl'(17, P1, T0),
    '$integer_and'(B64, T0, T),
    % Q0 #= P0 xor (P3 xor P1)
    % Q1 #= P1 xor (P2 xor P0)
    % Q2 #= (P2 xor P0) xor T
    % Q3 #= rotl64(45, P3 xor P1)
    '$integer_xor'(P2, P0, P4),
    '$integer_xor'(P3, P1, P5),
    '$integer_xor'(P1, P4, Q1),
    '$integer_xor'(P0, P5, Q0),

    '$integer_xor'(P4, T, Q2),

    '@random_rotl'(45, P5, Q3).

random_next(N, s(P0,P1,P2,P3), s(Q0,Q1,Q2,Q3)) :-
    '@random_constant'(B64),
    % N #= rotl64(23, P0 add64 P3) add64 P0
    '$integer_add'(P0, P3, N0),
    '$integer_and'(B64, N0, N1),
    '@random_rotl'(23, N1, N2),
    '$integer_add'(P0, N2, N3),
    '$integer_and'(B64, N3, N),
    % T #= shl64(17, P1)
    '$integer_shl'(17, P1, T0),
    '$integer_and'(B64, T0, T),
    % Q0 #= P0 xor (P3 xor P1)
    % Q1 #= P1 xor (P2 xor P0)
    % Q2 #= (P2 xor P0) xor T
    % Q3 #= rotl64(45, P3 xor P1)
    '$integer_xor'(P2, P0, P4),
    '$integer_xor'(P3, P1, P5),
    '$integer_xor'(P1, P4, Q1),
    '$integer_xor'(P0, P5, Q0),

    '$integer_xor'(P4, T, Q2),

    '@random_rotl'(45, P5, Q3).

'@random_rotl'(K, X0, X) :-
    % X #= (X0 << K) | (X0 >> (64 - K))
    '$integer_add'(K, L, 64),
    '$integer_shl'(K, X0, X1),
    '$integer_shr'(L, X0, X2),
    '$integer_or'(X1, X2, X3),
    '@random_constant'(B64),
    '$integer_and'(B64, X3, X).

% '@random_add64'(N, S0, S) :-
%     '$integer_add'(N, S0, S1),
%     '@random_constant'(B64),
%     '$integer_and'(B64, S1, S).

'@random_constant'(0xffffffffffffffff).
