portray_clause(Stream0, Term) :-
    '@format_stream'(Stream0, Stream),
    '@portray_clause'(Term, Cs, []),
    '$list_map'('$stream_put'(char, Stream), Cs),
    '$stream_flush'(Stream).

'@format_stream'(S0, S) :-
    atom(S0), !,
    '$stream_alias'(S, S0).
'@format_stream'(S, S) :-
    compound(S).

'@portray_clause'(Term, Cs0, Cs) :-
    % '$single_variables'(Term, Vs0),
    % '$unique_variables'(Vs0+Term, Vs),
    % '$list_append'(Vs0, Vs1, Vs),
    % '$list_map'('@format_single', Vs0, VNs0),
    % '$binding_names'(numbervars, [], [], Vs1, VNs1, []),
    % '$list_append'(VNs0, VNs1, VNs),
    '@format_vnames'(Term, VNs),
    Os = [variable_names(VNs),ops(true),squote(true),dquote(true)],
    term_to_chars(Term, Os, Cs0, Cs1),
    '@format_space'(Cs0, Cs1, Cs).

'@format_vnames'(Term, VNs) :-
    '$single_variables'(Term, Vs0),
    '$unique_variables'(Vs0+Term, Vs),
    '$list_append'(Vs0, Vs1, Vs),
    '$list_map'('@format_single', Vs0, VNs0),
    '$binding_names'(numbervars, [], [], Vs1, VNs1, []),
    '$list_append'(VNs0, VNs1, VNs).

'@format_single'(A, '_'=A).

'@format_space'(Cs0, Cs1, Cs) :-
    '$list_skip_max'(S, _, Cs0, _),
    succ(S0, S),
    '$list_skip_max'(S0, S0, Cs0, [C|_]),
    atom(C),
    '$list_element'("#$&*+-./:<=>?@\\^~", C), !,
    '$list_append'(" .\n", Cs, Cs1).
'@format_space'(_, Cs1, Cs) :-
    '$list_append'(".\n", Cs, Cs1).
