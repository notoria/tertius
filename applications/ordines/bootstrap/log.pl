/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Log.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

'$log_single'(A, '_'=A).

'$log_names'(Term, VNs) :-
    '$single_variables'(Term, Vs0),
    '$unique_variables'(Vs0+Term, Vs),
    '$list_append'(Vs0, Vs1, Vs),
    '$list_map'('$log_single', Vs0, VNs0),
    '$binding_names'(numbervars, [], [], Vs1, VNs1, []),
    '$list_append'(VNs0, VNs1, VNs).

'$log_space'(Cs0, Cs1, Cs) :-
    '$list_skip_max'(S, _, Cs0, _),
    '$integer_add'(1, S0, S),
    '$list_skip_max'(S0, S0, Cs0, [C|_]),
    '$atom'(C),
    '$list_element'("#$&*+-./:<=>?@\\^~", C), !,
    '$list_append'(" .\n", Cs, Cs1).
'$log_space'(_, Cs1, Cs) :-
    '$list_append'(".\n", Cs, Cs1).

'$log_term'(Term, Cs0, Cs) :-
    '$log_names'(Term, VNs),
    Os = [variable_names(VNs),ops(true),squote(true),dquote(true)],
    term_to_chars(Term, Os, Cs0, Cs1),
    '$log_space'(Cs0, Cs1, Cs).

'$log_warn'(Se, T) :-
    '$list_append'("% ", Cs0, Cs),
    '$log_term'(T, Cs0, []),
    '$list_map'('$stream_put'(char, Se), Cs),
    '$stream_flush'(Se).

'$log_warn'(Se, G, T) :-
    catch(\+ G, _, true),
    '$log_warn'(Se, T),
    false.
'$log_warn'(_, _, _).

'$log_error'(Se, T) :-
    '$log_warn'(Se, T),
    '$halt'(1).

'$log_error'(Se, G, T) :-
    catch(\+ G, _, true),
    '$log_warn'(Se, T),
    '$halt'(1).
'$log_error'(_, _, _).
