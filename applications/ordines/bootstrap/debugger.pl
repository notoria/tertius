/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Debugger.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$reset_input'(S) :-
    '$stream_eos'(S, false, at),
    '$get_char'(S, _),
    false.
'$reset_input'(_).

'$output_newline'(Si, So) :-
    \+ '$stream_eos'(Si, true, not),
    '$put_char'(So, '\n'),
    '$stream_flush'(So),
    false.
'$output_newline'(_, _).

'$read_execute_print'(Si, So) :-
    '$list_map'('$put_char'(So), "?- "),
    '$stream_flush'(So),
    '$reset_input'(Si),
    % stream_read_term(Si, [variables(Vs),variable_names(VNs)], Term),
    '$stream_read'(Si, Vs, VNs, _, Term), !,
    '$output_newline'(Si, So),
    '$execute_print'(Si, So, Term, Vs, VNs).
'$read_execute_print'(_, _) :-
    halt.

'$execute_print'(Si, So, Term, Vs, VNs) :-
    '$variable'(Term), !,
    % '$execute_print'(Si, So, call(Term), Vs, VNs).
    throw(error(domain_error(query,(?-Term)),_)).
'$execute_print'(Si, So, end_of_file, _, _) :-
    halt.
'$execute_print'(Si, So, [User], _, _) :-
    User == user, !,
    consult_from_stream(Si),
    nl(So).
'$execute_print'(Si, So, [Path], _, _) :-
    !,
    % '$execute_print'('$list_map'(consult, Paths), [], []).
    '$execute_print'(Si, So, consult(Path), [], []).
'$execute_print'(Si, So, G0, Vs0, VNs0) :-
    '$error'('$body'(G0), error(domain_error(query,(?-G0)),_)),
    '$goal_expand'(G0, G1),
    '$optimize_body'(G1, G),
    State = s(false,_),
    execute_cleanup(
        '$execute'(G, Err, Succeed),
        '$post_execute'(So, Err, Succeed, Last)
    ),
    '$last_execute'(Last),
    '$terms_equations'(Err, VNs0, Terms, VNs, CNs),
    '$print_terms'(So, Last, VNs, CNs, Terms),
    \+ '$read_key'(Si, So, State, Last),
    !.

'$execute'(Goal, E, true) :-
    catch('$call'(Goal), E, true).

'$call'(Goal) :-
    '$gc',
    call(Goal).

'$post_execute'(So, Error, Succeed, true) :-
    '$variable'(Error),
    '$variable'(Succeed),
    '$list_map'('$put_char'(So), "   false.\n"),
    '$stream_flush'(So).
'$post_execute'(_, _, _, true).

'$last_execute'(false) :- !.
'$last_execute'(true).

'$terms_equations'(Err, TNs0, Terms, VNs, CNs) :-
    '$variable'(Err), !,
    % Extract.
    '$list_map'('$term_arg0'(get, 0), TNs0, Ns0),
    '$list_map'('$term_arg0'(get, 1), TNs0, Ts0),
    '$bindings_extract'(TNs0, VNs0, CNs0, _),
    % Variables.
    '$unique_variables'(TNs0, Vs),
    '$binding_names'(fabricated, Ts0, Ns0, Vs, VNs1, []),
    % Cycles.
    '$list_map'('$term_arg0'(get, 1), CNs0, Cs0),
    '$term_cycles'(TNs0, Cs1),
    '$list_foldl'('$bindings_simplify'(Cs0), Cs1, Cs, []),
    '$binding_names'(numericals, Ts0, Ns0, Cs, CNs1, []),
    % Equations.
    '$list_map'('$binding_equation', VNs1, Terms1, VNs2),
    '$list_map'('$binding_equation', CNs1, Terms2, VNs3),
    '$list_map'('$binding_equation', TNs0, Terms0, VNs4),
    '$list_append'([VNs0,VNs1,VNs2,VNs3,VNs4], VNs),
    '$list_append'([CNs0,CNs1], CNs),
    % Remove duplicated and uninteresting variables.
    '$list_append'([Terms0,Terms1,Terms2], Terms3),
    '$list_reversed'(Terms3, RevTerms),
    seen(RevTerms, [], Terms4),
    '$$terms_equations'(Terms4, Terms).
'$terms_equations'(Err, _, Terms, VNs, CNs) :-
    '$unique_variables'(Err, Vs),
    '$term_cycles'(Err, Cs),
    % Bindings.
    '$binding_names'(fabricated, [], [], Vs, VNs0, []),
    '$binding_names'(numericals, [], [], Cs, CNs, []),
    % Equations.
    '$list_map'('$binding_equation', CNs, Terms0, VNs1),
    '$list_append'([VNs0,VNs1], VNs),
    '$list_append'(Terms0, [throw(Err)], Terms).

'$$terms_equations'([], [true]).
'$$terms_equations'([T|Ts], [T|Ts]).

'$read_key'(Si, So, State, Last) :-
    Last == true, !.
'$read_key'(Si, So, State, _) :-
    '$term_arg0'(get, 0, State, true), !,
    '$list_map'('$put_char'(So), "\n;\n"),
    '$stream_flush'(So).
'$read_key'(Si, So, State, _) :-
    catch('$get_char'(Si, C), E, '$nl_throw'(So, E)),
    '$decision'(Si, So, State, C).

'$nl_throw'(So, E) :-
    nl(So),
    '$stream_flush'(So),
    throw(E).

'$decision'(Si, So, State, a) :-
    '$term_arg0'(put, 0, State, true), !,
    '$list_map'('$put_char'(So), "\n;\n"),
    '$stream_flush'(So).
'$decision'(Si, So, _, C) :-
    '$list_element'([;,' ',n], C), !,
    '$list_map'('$put_char'(So), "\n;\n"),
    '$stream_flush'(So).
'$decision'(Si, So, _, C) :-
    '$list_element'([.], C), !,
    '$list_map'('$put_char'(So), "\n;  ... .\n"),
    '$stream_flush'(So),
    false.
'$decision'(Si, So, State, _) :-
    catch('$get_char'(Si, C), E, '$nl_throw'(So, E)),
    '$decision'(Si, So, State, C).

/*
 * This predicate removes the first equations like `'A'=A` and permutes the
 * second equation if it's the second occurrence of the variable `A`.
 */
% FIXME: Find a better name.
seen([], Eqs, Eqs).
seen([Eq0|Eqs0], Eqs1, Eqs) :-
    seen_helper(Eq0, Eqs0, Eqs1, Eqs2),
    seen(Eqs0, Eqs2, Eqs).

seen_helper(N=T, Eqs0, Eqs1, Eqs) :-
    '$variable'(T),
    '$list_foldl'('$count'(is_eq(T)), Eqs0, 0, I), !,
    seen_helper2(I, T, N, Eqs0, Eqs1, Eqs), !.
seen_helper(Eq0, _Eqs0, Eqs1, [Eq0|Eqs1]).

seen_helper2(0, _, _, _, Eqs, Eqs).
seen_helper2(1, V, A, Eqs0, Eqs1, [V=A|Eqs1]) :-
    '$list_map'('$unique_variables', Eqs0, Vss),
    '$list_append'(Vss, Vs),
    '$list_foldl'('$count'(==(V)), Vs, 0, 1).
seen_helper2(_, V, A, _, Eqs1, [A=V|Eqs1]).

is_eq(V0, _=V) :-
    V0 == V.

'$count'(G_1, E, N0, N) :-
    call(G_1, E), !,
    '$integer_add'(1, N0, N).
'$count'(_, _, N, N).


'$repl_error'(Se, E) :-
    '$unique_variables'(E, Vs),
    '$term_cycles'(E, Cs),
    % Bindings.
    '$binding_names'(fabricated, [], [], Vs, VNs, []),
    '$binding_names'(numericals, [], [], Cs, CNs, []),
    % Output.
    '$list_map'('$put_char'(Se), "caught: "),
    '$stream_write'(Se, VNs, CNs, true, true, true, E), nl(Se),
    '$stream_flush'(Se).

'$repl' :-
    '$stream_alias'(Si, user_input),
    '$stream_alias'(So, user_output),
    '$stream_alias'(Se, user_error),
    repeat,
    catch('$read_execute_print'(Si, So), E, '$repl_error'(Se, E)),
    false.
