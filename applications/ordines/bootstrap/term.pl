/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Term.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

term_compare(R, T, U) :-
    '$term_compare'(R, T, U, _, _).

=..(Term, [N|As]) :-
    '$term_univ'(Term, N, As).

term_arg0(N, T, A) :-
    '$term_arg0'(get, N, T, A).

term_rst0(N, T0, T) :-
    '$term_rst0'(N, T0, T).

term_functor(T, F/A) :-
    '$term_functor'(T, F, A).

% terms_statistics(Ts, tallies(UCs))
% terms_statistics(Ts, uniques(Us))
% terms_statistics(Ts, singles(Ss))
%
% terms_statistics(Ts, counts(UCs))
% terms_statistics(Ts, occurrences(UCs))
% terms_statistics(Ts, instances(UCs))
% terms_statistics(Ts, singulars(Us))
% terms_statistics(Ts, singletons(Ss))
% terms_statistics(Ts, S) :-
%     '$terms_statistics'(Ts, S).

% Extralogical.
term_child(T0, T) :-
    '$term_child'([], T0, T).

'$term_child'(Ts0, T0, _) :-
    '$list_element'(Ts0, T1), T1 == T0, !,
    false.
'$term_child'(_Ts0, T, T).
'$term_child'(Ts0, T0, T) :-
    '$nonvariable'(T0),
    '$term_univ'(T0, [_|Ts]),
    '$list_element'(Ts, T1),
    '$term_child'([T0|Ts0], T1, T).

% Extralogical.
% Proper descendants.
term_descendants(T, Ts) :-
    '$descendants'(T, Ts).
%     '$term_descendants'([], [T], [T|Ts], []).
% 
% '$term_descendants'(Us, [], S, S).
% '$term_descendants'(Us, [T0|Ts0], S0, S) :-
%     '$list_element'(Us, U), U == T0, !,
%     '$term_descendants'(Us, Ts0, S0, S).
% '$term_descendants'(Us, [T0|Ts0], S0, S) :-
%     '$variable'(T0), !,
%     S0 = [T0|S1],
%     '$term_descendants'([T0|Us], Ts0, S1, S).
% '$term_descendants'(Us, [T0|Ts0], [T0|S0], S) :-
%     '$term_univ'(T0, [_|Ts1]),
%     '$list_append'(Ts1, Ts0, Ts),
%     '$term_descendants'([T0|Us], Ts, S0, S).

% Extralogical.
'$term_cycles'(T, Cs) :-
    '$acyclic'(T), !,
    Cs = [].
'$term_cycles'(T, Cs) :-
    term_descendants(T, Ts),
    '$$term_cycles'(Ts, Cs).

'$$term_cycles'([], []).
'$$term_cycles'([T|Ts], Cs) :-
    '$acyclic'(T), !,
    '$$term_cycles'(Ts, Cs).
'$$term_cycles'([T|Ts], [T|Cs]) :-
    '$$term_cycles'(Ts, Cs).

term_from_chars(Term, Options0, Cs0, Cs) :-
    '$list_reversed'(
        [variables(_),variable_names(_),singletons(_)|Options0],
        Options
    ),
    '$list_element'(Options, variables(Vs)),
    '$list_element'(Options, variable_names(VNs)),
    '$list_element'(Options, singletons(Ss)), !,
    '$term_from_chars'(Term, Vs, VNs, Ss, Cs0, Cs).

term_to_chars(Term, Options0, Cs0, Cs) :-
    '$list_reversed'(
        [variable_names([]),cycle_names([]),squote(true),dquote(false),ops(false)|Options0],
        Options
    ),
    '$list_element'(Options, variable_names(VNs0)),
    '$list_element'(Options, cycle_names(CNs0)),
    '$list_element'(Options, squote(SQ)),
    '$list_element'(Options, dquote(DQ)),
    '$list_element'(Options, ops(I)), !,
        % TODO: in '$term_to_chars'/6? No.
    % Extract.
    '$list_map'('$term_arg0'(get, 0), VNs0, Ns0),
    '$list_map'('$term_arg0'(get, 0), CNs0, Ns1),
    '$list_append'(Ns0, Ns1, Ns),
    '$list_map'('$term_arg0'(get, 1), VNs0, Ts0),
    '$list_map'('$term_arg0'(get, 1), CNs0, Ts1),
    '$list_append'(Ts0, Ts1, Ts),
    % Variables.
    '$unique_variables'(Term, Vs),
    '$binding_names'(fabricated, Ts, Ns, Vs, VNs, VNs0),
    % Cycles.
    '$list_map'('$term_arg0'(get, 1), CNs0, Rs0),
    '$term_cycles'(Term, Rs1),
    '$list_foldl'('$bindings_simplify'(Rs0), Rs1, Rs, []),
    '$binding_names'(numericals, Ts, Ns, Rs, CNs, CNs0), !,
    % Write.
    '$term_to_chars'(Term, VNs, CNs, SQ, DQ, I, Cs0, Cs).
