/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Validation.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% valid(T) :-
%     '$variable'(T),
%     throw(error(instantiation_error,valid/1)).
% valid((H:-G)) :-
%     '$body'(H),
%     \+ construct(H),
%     '$body'(G).
% valid((?-G)) :-
%     '$body'(G).

'$directive'((:-D)) :-
    '$variable'(D),
    throw(error(instantiation_error,directive/1)).
'$directive'((:-_)).

'$construct'(G) :-
    '$term_functor'(G, call, A),
    A @> 0, !.
'$construct'(true).
'$construct'(false).
'$construct'(!).
'$construct'((_,_)).
'$construct'((_;_)).
'$construct'((_->_)).
'$construct'(throw(_)).
'$construct'(catch(_,_,_)).

'$clause'((H:-G)) :-
    '$body'(H),
    \+ '$list_element'([(:-_),(?-_),(_:-_)], H),
    \+ '$construct'(H),
    '$body'(G).

'$query'((?-G)) :-
    '$body'(G).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Compiler.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

?-
    \+ '$pdb_contains'('$clauses_storage'/1),
    '$istorage_reserve'(Key),
    '$pdb_compile'([('$clauses_storage'(Key) :- true)]).

'$compile_overwrite$0'(PI, [C|_]) :-
    '$clause_indicator'(C, PI).

'$compile_overwrite'(PI) :-
    '$pdb_contains'(PI),
    '$pdb_remove'([PI]).

'$compile_overwrite'(_, []).
'$compile_overwrite'(Se, [C0|Cs0]) :-
    Cs1 = [_|_],
    '$clause_indicator'(C0, PI),
    '$list_append'(Cs1, Cs, [C0|Cs0]),
    \+ '$compile_overwrite$0'(PI, Cs), !,
    '$log_warn'(Se, \+ '$compile_overwrite'(PI), overwrite(PI)),
    '$pdb_delink',
    '$pdb_compile'(Cs1),
    '$compile_overwrite'(Se, Cs).

'$compile'(Se) :-
    '$clauses_storage'(Key),
    '$istorage_list'(fifo, Key, Cs, []),
    '$log_error'(Se, '$compile_overwrite'(Se, Cs), system_error(compile)),
    '$istorage_clear'(Key),
    false.
'$compile'(_Se).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Query.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$execute'(G_0, E, Succeed) :-
    '$unique_variables'(G_0, Vs),
    C = (?-([S|Vs]) :- '$pdb_remove'([(?-)/1]), '$gc', G_0, S = true),
    '$pdb_compile'([C]),
    catch(?-([Succeed|Vs]), E0, '$execute_error'(Succeed, E0, E)).

'$execute_error'(false, E, E).

'$post_execute'(Se, State, Err, Succeed, true) :-
    Succeed = false,
    '$variable'(Err),
    term_arg0(1, State, Cs0),
    '$list_append'(Cs0, "false.\n", Cs),
    '$list_map'('$stream_put'(char, Se), Cs), %@
    '$stream_flush'(Se).
'$post_execute'(_, _, _, _, true).

'$last_execute'(false) :-
    !.
'$last_execute'( true).

% terms_equations
'$$terms_equations'([], [true]).
'$$terms_equations'([T|Ts], [T|Ts]).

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
    '$nice'(RevTerms, [], Terms4),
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

% nice
'$nice_count'(G_1, E, N0, N) :-
    call(G_1, E), !,
    '$integer_add'(1, N0, N).
'$nice_count'(_, _, N, N).

'$nice_helper1'(0, _, _, _, Ts, Ts).
'$nice_helper1'(1, T, N, Ts0, Ts, [T=N|Ts]) :-
    '$list_map'('$unique_variables', Ts0, Vss),
    '$list_append'(Vss, Vs),
    '$list_foldl'('$nice_count'(==(T)), Vs, 0, 1).
'$nice_helper1'(_, T, N, _, Ts, [N=T|Ts]).

'$nice_helper0'(N=T, Ts0, Ts1, Ts) :-
    '$variable'(T),
    '$list_map'(term_arg0(1), Ts0, Ts2),
    '$list_foldl'('$nice_count'(==(T)), Ts2, 0, I), !,
    '$nice_helper1'(I, T, N, Ts0, Ts1, Ts), !.
'$nice_helper0'(T, _, Ts, [T|Ts]).

'$nice'([], Ts, Ts).
'$nice'([T0|Ts0], Ts1, Ts) :-
    '$nice_helper0'(T0, Ts0, Ts1, Ts2),
    '$nice'(Ts0, Ts2, Ts).

% print
'$print_term'(Os, Prefix, T, Cs0, Cs) :-
    '$list_append'(Prefix, Cs1, Cs0),
    term_to_chars(T, Os, Cs1, Cs).

'$print_terms'(_, [], Cs, Cs).
'$print_terms'(Os, [T|Ts], Cs0, Cs) :-
    term_to_chars(T, Os, Cs0, Cs1),
    '$list_foldl'('$print_term'(Os, ", "), Ts, Cs1, Cs).

'$print_space'(Cs0, Cs1, Cs) :-
    '$list_skip_max'(S, _, Cs0, Cs1),
    '$integer_add'(1, S0, S), S0 @>= 0,
    '$list_skip_max'(S0, S0, Cs0, [C|Cs1]),
%     '$list_append'(_, [C|Cs1], Cs0),
%     '$variable'(Cs1), '$atom'(C), !,
    \+ \+ '$list_element'("#$&*+-./:<=>?@^~\\", C), !,
    Cs1 = [' '|Cs].
'$print_space'(_, Cs, Cs).

'$print_last'(true, Cs0, Cs1) :-
    '$print_space'(Cs0, Cs1, ".\n").
'$print_last'(false, _, []).

'$print_terms'(Se, Cs0, Last, VNs, CNs, Terms) :-
    '$list_append'(Cs0, Cs1, Cs), %@
    Os = [
        variable_names(VNs),
        cycle_names(CNs),
        ops(true),squote(true),dquote(true)
    ],
    '$print_terms'(Os, Terms, Cs1, Cs2),
    '$print_last'(Last, Cs, Cs2),
    '$list_map'('$stream_put'(char, Se), Cs),
    '$stream_flush'(Se).

% read_char
'$read_char'(Se, _, next) :-
    '$list_map'('$stream_put'(char, Se), ";\n"), %@
    '$stream_flush'(Se),
    false.
'$read_char'(Se, State, throw(E)) :-
    '$list_map'('$stream_put'(char, Se), ";\n"), %@
    '$terms_equations'(E, [], Terms, VNs, CNs),
    term_arg0(1, State, Cs0),
    '$print_terms'(Se, Cs0, true, VNs, CNs, Terms).

'$read_char'(Se, Si, State, false) :-
    catch('$decision'(Si, State, R), E, R = throw(E)),
    '$stream_put'(char, Se, '\n'),
    '$stream_flush'(Se),
    '$read_char'(Se, State, R).

% decision
'$decision'(_, S, C, R) :-
    '$list_element'([a], C), !,
    '$term_arg0'(put, 0, S, true),
    R = next.
'$decision'(_, _, C, R) :-
    '$list_element'([;], C), !,
    R = next.
'$decision'(_, _, C, R) :-
    '$list_element'([.], C), !,
    R = throw(interrupt).
'$decision'(Si, S, _, R) :-
    '$stream_get'(char, Si, C), !,
    '$decision'(Si, S, C, R).
'$decision'(_, _, _, next).

'$decision'(_, S, R) :-
    term_arg0(0, S, true), !,
    R = next.
'$decision'(Si, S, R) :-
    '$decision'(Si, S, ?-, R).

'$$query'(Se, Si, VNs0, G) :-
    State = s(false,"   ",_),
    execute_cleanup(
        '$execute'(G, Err, Succeed),
        '$post_execute'(Se, State, Err, Succeed, Last)
    ),
    '$last_execute'(Last),
    '$terms_equations'(Err, VNs0, Terms, VNs, CNs),
    % '$log_warn'(Se, VNs0+[Terms,VNs,CNs]),
    term_arg0(1, State, Cs0),
    '$print_terms'(Se, Cs0, Last, VNs, CNs, Terms),
    % term_arg0(1, State, Cs), '$term_arg0'(put, 0, Cs, ;), %@
    '$read_char'(Se, Si, State, Last),
    !.

'$query'(Se, Si, VNs, G0) :-
    catch('$goal_expand'(G0, G1), E, true),
    '$log_error'(Se, '$variable'(E), expansion_error(goal,?-(G0),E)),
    '$optimize_body'(G1, G),
    '$log_warn'(Se, countall('$$query'(Se, Si, VNs, G), _), query_error).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Directives.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% '$directive_include'(Se, Path0, _, _) :-
%     \+ ground(Path0),
%     '$log_error'(Se, directive_error(include(Path0))).
% '$directive_include'(Se, Path0, _, _) :-
%     \+ '$list_skip_max'(_, _, Path0, []),
%     '$log_error'(Se, directive_error(include(Path0))).
% '$directive_include'(Se, Path0, _, _) :-
%     \+ '$list_map'(atom, Path0),
%     '$log_error'(Se, directive_error(include(Path0))).
% '$directive_include'(Se, Path0, _, _) :-
%     '$list_element'(Path0, C),
%     \+ atom_length(C, 1),
%     '$log_error'(Se, directive_error(include(Path0))).
'$directive_include'(Se, Path0, Q0, Q) :-
    term_arg0(0, Q0, Sgmts0),
    catch('$path_handler'(Path0, Path, Sgmts0, Sgmts), error(E,_), true),
    '$log_error'(Se, variable(E), E),
    \+ '$paths_contains'(Path), !,
    '$paths_insert'(Path),
    '$term_rst0'(0, Q0, Q1),
    term_arg0(0, Q1, Sgmts),
    Options = [type(text),reposition(false),eof_action(eof_code)],
    stream_from_file(Path, [read], Options, Si),
    execute_cleanup('$mchn'(Se, Si, Q1, Q2), stream_close(Si, [])),
    '$term_rst0'(0, Q2, Q),
    term_arg0(0, Q, Sgmts0).
'$directive_include'(_, _, Q, Q).

'$directive'(Se, D, Q0, Q) :-
    \+ '$list_element'([flag(_,_),op(_,_,_),include(_),library(_)], D), !,
    '$log_warn'(Se, unknown_directive(D)),
    Q = Q0.
'$directive'(Se, flag(F,V), Q0, Q) :-
    '$log_error'(Se, '$prolog_flag'(put, F, V), directive_error(flag(F,V))),
    Q = Q0.
'$directive'(Se, op(P,S,N), Q0, Q) :-
    '$log_error'(Se, '$op'(P,S,N), directive_error(op(P,S,N))),
    Q = Q0.
'$directive'(Se, include(Path), Q0, Q) :-
    '$log_error'(Se, '$path'(Path), directive_error(include(Path))),
    '$directive_include'(Se, Path, Q0, Q).
'$directive'(Se, library(Path0), Q0, Q) :-
    '$log_error'(Se, '$path'(Path0), directive_error(library(Path0))),
    '$library'(library(Path0), Path1),
    '$list_append'([Path1,"/",Path0], Path),
    '$directive_include'(Se, Path, Q0, Q).


% path

?-
    \+ '$pdb_contains'('$paths_storage'/1),
    '$istorage_reserve'(Key),
    '$pdb_compile'([('$paths_storage'(Key) :- true)]).

'$path'(Cs) :-
    '$list_skip_max'(_, _, Cs, Tail),
    '$term_functor'(Tail, N, A),
    N/A \= []/0, !,
    false.
'$path'(Cs) :-
    '$list_element'(Cs, C),
    '$variable'(C),
    throw(error(instantiation_error,'$path'/1)).
'$path'(Cs) :-
    '$list_element'(Cs, C),
    \+ atom_length(C, 1), !,
    false.
'$path'(_).

'$paths_insert'(Path) :-
    '$paths_storage'(Key),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, Path).

'$paths_contains'(Path) :-
    \+ \+ '$$paths_contains'(Path).

'$$paths_contains'(Path) :-
    '$paths_storage'(Key),
    '$istorage_list'(fifo, Key, Paths, []),
    '$list_element'(Paths, Path), !.

'$segment'(Sgmt, Path0, Path) :-
    '$list_append'(Sgmt0, [/|Path1], Path0), !,
    Sgmt = Sgmt0,
    Path = Path1.
    % '$list_map'(dif(/), Sgmt).

'$join'(C, Segment, Path0, Path) :-
    '$list_append'(Path0, [C|Segment], Path).

'$file_extension'(File0, File) :-
    '$list_append'(_, ".pl", File0), !,
    File = File0.
'$file_extension'(File0, File) :-
    '$list_append'(File0, ".pl", File).

'$path_handler'(Path0, _, _, _) :-
    '$list_last'(Path0, /), !,
    throw(error(domain_error(path,Path0),path_handler/4)).
% Absolute path case.
'$path_handler'([/|Path0], Path, _, Segments) :-
    !,
    '$list_foldl'('$segment', Segments0, Path0, File0),
    \+ '$list_element'(File0, /), !,
    Segments = [""|Segments0],
    '$file_extension'(File0, File), !,
    '$list_append'(Segments, [File], [Segment1|Segments1]),
    '$list_foldl'('$join'(/), Segments1, Segment1, Path1),
    '$canonicalize'(Path1, Path).
% Relative path case.
'$path_handler'(Path0, Path, Segments0, Segments) :-
    '$list_foldl'('$segment', Segments1, Path0, File0),
    \+ '$list_element'(File0, /), !,
    '$file_extension'(File0, File), !,
    '$list_append'(Segments0, Segments1, Segments),
    '$list_append'(Segments, [File], [Segment2|Segments2]),
    '$list_foldl'('$join'(/), Segments2, Segment2, Path1),
    '$canonicalize'(Path1, Path).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Clause.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$clause_indicator'((H:-_), N/A) :-
    '$term_functor'(H, N, A),
    atom(N).

'$clause_insert'(C) :-
    '$clauses_storage'(Key),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, C).

'$clause$0'(Se, PI, C) :-
    PI = term_expansion/3, !,
    '$compile'(Se),
    '$te_load'(C).
'$clause$0'(Se, PI, C) :-
    PI = goal_expansion/2, !,
    '$compile'(Se),
    '$ge_load'(C).
'$clause$0'(_, _, C) :-
    '$clause_insert'(C).

'$clause'(Se, (H:-G0)) :-
    catch('$goal_expand'(G0, G1), E, true),
    '$log_error'(Se, '$variable'(E), expansion_error(goal,(H:-G0),E)),
    '$optimize_body'(G1, G),
    term_functor(H, PI),
    '$clause$0'(Se, PI, (H:-G)).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Conversion.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$conversion$0'(_, PI, T0, T) :-
    \+ \+ '$list_element'([(:-)/1,(?-)/1,(:-)/2], PI), !,
    T = T0.
'$conversion$0'(Se, _, T0, T) :-
    '$log_error'(Se, '$clause'((T0:-true)), term_error(T0)),
    T = (T0:-true).

'$conversion'(Se, T0, T) :-
    '$term_functor'(T0, N, A),
    '$log_error'(Se, atom(N), term_error(T0)),
    '$conversion$0'(Se, N/A, T0, T).


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Process.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$process_directive'(Se, E, Q0, Q) :-
    \+ '$directive'(E), !,
    '$log_warn'(Se, directive_error(E)),
    '$compile'(Se).
'$process_directive'(Se, (:-D), Q0, Q) :-
    '$compile'(Se),
    '$directive'(Se, D, Q0, Q).

'$process_query'(Se, _, _, R) :-
    \+ '$query'(R), !,
    '$log_warn'(Se, query_error(R)),
    '$compile'(Se).
'$process_query'(Se, Si, VNs, ?-(G)) :-
    '$compile'(Se),
    '$query'(Se, Si, VNs, G).

'$process'(_, _, _, T, _, _) :-
    '$variable'(T),
    throw(error(instantiation_error,'$process'/3)).
'$process'(Se, _, _, (:-D), Q0, Q) :-
    '$process_directive'(Se, (:-D), Q0, Q).
% '$process'(Se, _, _, (:-D), Q0, Q) :-
%     E = (:-D),
%     '$log_error'(Se, '$directive'(E), directive_error(E)),
%     '$compile'(Se),
%     '$directive'(Se, D, Q0, Q).
'$process'(Se, Si, VNs, (?-G), Q0, Q) :-
    '$process_query'(Se, Si, VNs, (?-G)),
    Q = Q0.
% process(Se, Si, VNs, (?-G), Q0, Q) :-
%     R = (?-G),
%     '$log_error'(Se, query(R), query_error(R)),
%     compile(Se),
%     query(Se, Si, VNs, G, Q0, Q).
'$process'(Se, _, _, (H:-G), Q0, Q) :-
    C = (H:-G),
    '$log_error'(Se, '$clause'(C), clause_error(C)),
    '$clause'(Se, C),
    Q = Q0.


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Machine.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$read_error'(error(E0,_), E) :-
    '$nonvariable'(E0), !,
    E = E0.
'$read_error'(E, throw(E)).

'$read'(Se, Si, E0, _, _, _, T, VNs) :-
    '$nonvariable'(E0), !,
    '$read_error'(E0, E),
    '$log_warn'(Se, E),
    '$read'(Se, Si, T, VNs).
    % '$log_error'(Se, E),
'$read'(Se, Si, _, _, T0, _, T, VNs) :-
    '$variable'(T0), !,
    '$log_warn'(Se, term_error(T0)),
    '$read'(Se, Si, T, VNs).
    % '$log_error'(Se, E),
'$read'(Se, _, _, Ss, T, VNs, T, VNs) :-
    term_functor(T, F),
    '$single_variables'(Se, F, T, Ss).

% read_term
'$read'(Se, Si, T, VNs) :-
    catch('$stream_read'(Si, _, VNs0, Ss, T0), E, true),
    '$read'(Se, Si, E, Ss, T0, VNs0, T, VNs).

'$sv_filter'(N=_, S0, S) :-
    atom_chars(N, ['_'|_]), !,
    S = S0.
'$sv_filter'(N=V, [N=V|S], S).

'$sv_head'((H:-_), T) :-
    '$nonvariable'(H), !,
    T = H.
'$sv_head'(T, T).

'$sv_log'(_, _, []).
'$sv_log'(Se, F, [VN0|VNs0]) :-
    VNs = [VN0|VNs0],
    '$list_map'(term_arg0(1), VNs, Vs),
    Os = [variable_names(VNs),ops(true),dquote(true)],
    '$list_append'("% ", Cs0, Cs),
    term_to_chars(single_variables(F,Vs), Os, Cs0, ".\n"),
    '$list_map'('$stream_put'(char, Se), Cs),
    '$stream_flush'(Se), !.

'$single_variables'(_, F, _, _) :-
    \+ \+ '$list_element'([(:-)/1,(?-)/1], F), !.
'$single_variables'(Se, _, T, VNs0) :-
    '$list_foldl'('$sv_filter', VNs0, VNs, []),
    '$sv_head'(T, H),
    term_functor(H, F),
    '$sv_log'(Se, F, VNs).


% Machine
'$mchn'(Se, Si, Q0, Q) :-
    '$read'(Se, Si, T, VNs), !,
    catch('$term_expand'(T, Ts0), E, true),
    '$log_error'(Se, '$variable'(E), expansion_error(term,T,E)),
    '$list_map'('$conversion'(Se), Ts0, Ts),
    '$list_foldl'('$process'(Se, Si, VNs), Ts, Q0, Q1),
    '$mchn'(Se, Si, Q1, Q).
'$mchn'(Se, _, Q0, Q) :-
    % stream_close(Si, []),
    '$compile'(Se),
    Q = Q0.


/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Start.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$argument_process'(_, T, ["-l",Cs|Css], Css) :-
    !, T = i(Cs).
'$argument_process'(_, T, ["-g",Cs|Css], Css) :-
    !, T = q(Cs).
'$argument_process'(_, T, ["-t",Cs|Css], Css) :-
    !, T = t(Cs).
'$argument_process'(Se, _, [Cs], _) :-
    '$log_error'(Se, single_argument(Cs)).
'$argument_process'(Se, _, [Cs|_], _) :-
    '$log_error'(Se, unknown_argument(Cs)).

'$argument_execute'(Se, G) :-
    '$execute'(G, E, _),
    '$log_error'(Se, variable(E), G+E),
    false.
'$argument_execute'(_, _).

'$argument_execute'(Se, i(Cs), s(Q0,Gs0), s(Q,Gs)) :-
    '$process_directive'(Se, (:-include(Cs)), Q0, Q1),
    Q = Q1,
    Gs = Gs0.
'$argument_execute'(Se, t(Cs0), s(Q0,Gs0), s(Q,Gs)) :-
    '$list_append'(Cs0, "\n.", Cs),
    catch(term_from_chars(G, [], Cs, _), error(E,_), true),
    '$log_error'(Se, variable(E), E+Cs0),
    Q = Q0,
    Gs = [G|Gs0].
'$argument_execute'(Se, q(Cs0), S0, S) :-
    '$list_append'(Cs0, "\n.", Cs),
    catch(term_from_chars(G, [], Cs, _), error(E,_), true),
    '$log_error'(Se, variable(E), E+Cs0),
    '$argument_execute'(Se, G),
    S = S0.

'$args'(Se, Q0, Q) :-
    '$args'([_|Css0]),
    '$list_append'(Css0, ["--"], Css1),
    once('$list_append'(Css2, ["--"|_], Css1)),
    once('$list_foldl'('$argument_process'(Se), Ts, Css2, [])),
    '$list_foldl'('$argument_execute'(Se), Ts, Q0, Q),
    '$gc'.

% '$start' :-
%     '$prolog_flag'(put, occurs_check, true),
%     Se = stream(2),
%     Si = stream(0),
%     Q0 = s(["."],_),
%     catch('$mchn'(Se, Si, Q, _), E, true),
%     '$log_error'(Se, variable(E), E).
'$start' :-
    '$prolog_flag'(put, occurs_check, true),
    Se = stream(2),
    Si = stream(0),
    Q0 = s(["."],_),
    catch('$args'(Se, s(Q0,['$mchn'(Se,Si,Q,_)]), s(Q,[G|_])), E, true),
    '$log_error'(Se, variable(E), E),
    catch(G, E, true),
    '$log_error'(Se, variable(E), system_error+E).

% initialize_term_expansion(Cs) :-
%     Cs = [
%         % (term_expansion((:-op(P,S,A)), Ts, Ts) :- '$op'(P, S, A)),
%         % (term_expansion((:-flag(F,V)), Ts, Ts) :- '$flag'(F, V)),
%         % (term_expansion((:-include(File)), Ts, Ts) :- '$include'(File)),
%         (   term_expansion(
%                 term_expansion(T0,T),
%                 [term_expansion(T0,[T|Ts0],Ts0)|S],
%                 S
%             ) :-
%                 true
%         ),
%         (   term_expansion((H:-G), S0, S) :-
%                 nonvar(H),
%                 term_expansion(T0,T) = H,
%                 [(term_expansion(T0,[T|Ts0],Ts0):-G)|S] = S0
%         )
%     ].

?- '$start'.
