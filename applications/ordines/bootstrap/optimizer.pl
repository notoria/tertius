/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    "Optimizer".
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

% '$optimize_query'(Q, _) :-
%     '$term_functor'(Q, N, A),
%     (N/A) \= ((?-)/1), !,
%     throw(error(domain_error(query,Q),'$optimize_query'/2)).
% '$optimize_query'((?-G), _) :-
%     \+ catch('$body'(G), _, false),
%     !,
%     throw(error(domain_error(query,(?-G)),'$optimize_query'/2)).
% '$optimize_query'((?-G0), Q) :-
%     % false,
%     '$optimize_body'(G0, G),
%     G0 \= G,
%     !,
%     '$optimize_query'((?-G), Q).
% '$optimize_query'(C, C).

'$optimize_clause'(C, _) :-
    '$term_functor'(C, N, A),
    N/A \= (:-)/2, !,
    throw(error(domain_error(clause,C),'$optimize_clause'/2)).
'$optimize_clause'((H:-_), _) :-
    '$variable'(H), !,
    throw(error(instantiation_error,'$optimize_clause'/2)).
'$optimize_clause'((H:-G), _) :-
    \+ catch('$body'((H,G)), _, false),
    !,
    throw(error(domain_error(clause,(H:-G)),'$optimize_clause'/2)).
'$optimize_clause'((H:-G), _) :-
    '$list_element'([(_,_),(_;_),(_->_)], H),
    !,
    throw(error(domain_error(clause,(H:-G)),'$optimize_clause'/2)).
'$optimize_clause'((H:-G0), C) :-
    % false,
    '$optimize_body'(G0, G),
    G0 \= G,
    !,
    '$optimize_clause'((H:-G), C).
'$optimize_clause'(C, C).

'$optimize_body'(G0, G) :-
    '$$optimize_body'(G0, G1),
    G0 \= G1, !,
    '$optimize_body'(G1, G).
'$optimize_body'(G, G).

% Depth-first search transformations.
% '$optimize_body'(G, _) :-
%     '$body'(G),
%     false.
'$$optimize_body'((true,G0), G) :-
    % \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((G0,true), G) :-
    % \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((false,_G0), G) :-
    % \+ '$$optimize_body'(_G0, _),
    G = false.
'$$optimize_body'(((G0,false),_G1), G) :-
    % \+ '$$optimize_body'(G0, _),
    % \+ '$$optimize_body'(_G1, _),
    G = (G0,false).
'$$optimize_body'((!,(!,G0)), G) :- % cut.
    % \+ '$$optimize_body'(G0, _),
    G = (!,G0).
'$$optimize_body'(((G0,!),!), G) :- % cut.
    % \+ '$$optimize_body'(G0, _),
    G = (G0,!).
'$$optimize_body'((!,!), !). % cut.
'$$optimize_body'((G0,H), (G,H)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((H,G0), (H,G)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((G0;_G1), G) :- % cut.
    % \+ '$$optimize_body'(G0, _),
    % \+ '$$optimize_body'(_G1, _),
    '$body_first_cut'(G0),
    G = G0.
% '$$optimize_body'((!;_), !). % cut.
'$$optimize_body'((false;G0), G) :-
    % \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((G0;false), G) :-
    % \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((true->G0;G1), G) :- % if-then-else.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    G = G0.
'$$optimize_body'((false->G0;G1), G) :- % if-then-else.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    G = G1.
'$$optimize_body'((!->G0;G1), G) :- % if-then-else.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    G = (true->G0;G1).
'$$optimize_body'((G0->G1;false), G) :- % if-then-else.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    % dif(G1, true),
    % G = ((G0->true),G1).
    '$list_map'(dif(G0), [true,false,!]),
    G = (once(G0),G1).
'$$optimize_body'((G0->H0;H), (G->H0;H)) :- % if-then-else. % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((H0->G0;H), (H0->G;H)) :- % if-then-else. % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((G0;H), (G;H)) :- % walk.
    '$term_functor'(G0, N0, A0),
    dif(N0/A0, (->)/2),
    '$$optimize_body'(G0, G),
    '$term_functor'(G, N, A),
    dif(N/A, (->)/2).
'$$optimize_body'((H;G0), (H;G)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((true->G0), G) :- % if-then.
    % false,
    \+ '$$optimize_body'(G0, _),
    G = G0.
'$$optimize_body'((false->G0), G) :- % if-then.
    % false,
    \+ '$$optimize_body'(G0, _),
    G = false.
'$$optimize_body'((!->G0), G) :- % if-then.
    % false,
    \+ '$$optimize_body'(G0, _),
    G = (true->G0).
'$$optimize_body'((G0->G1), G) :- % if-then.
    % false,
    \+ '$$optimize_body'(G0, _),
    \+ '$$optimize_body'(G1, _),
    % dif(G1, true),
    % G = ((G0->true),G1).
    '$list_map'(dif(G0), [true,false,!]),
    G = (once(G0),G1).
'$$optimize_body'((G0->H), (G->H)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'((H->G0), (H->G)) :- % walk.
    '$$optimize_body'(G0, G).
'$$optimize_body'(G0, G) :-
    G0 =.. [call|[F|As0]],
    '$nonvariable'(F),
    '$term_functor'(F, N, _),
    '$atom'(N),
    F =.. [N|As1],
    '$list_append'(As1, As0, As),
    G1 =.. [N|As],
    catch('$body'(G1), _, false),
    \+ '$body_has_cut'(G1),
    G = G1.
'$$optimize_body'(G0, G) :-
    G0 =.. [call|[F|As0]],
    '$nonvariable'(F),
    '$compound'(F),
    F =.. [N|As1],
    '$list_append'([N|As1], As0, As),
    G =.. [call|As].
'$$optimize_body'(G0, G) :-
    false,
    G0 =.. [call|[N0|As0]],
    '$nonvariable'(N0),
    '$atom'(N0),
    G1 =.. [N0|As0],
    catch('$body'(G1), _, false),
    '$$optimize_body'(G1, G2),
    G2 =.. [N|As],
    G =.. [call|[N|As]].

'$body_first_cut'(!).
'$body_first_cut'((G,_)) :-
    '$body_first_cut'(G).
'$body_first_cut'((G;_)) :-
    '$body_first_cut'(G).
% '$body_first_cut'((true->G)) :-
%     '$body_first_cut'(G).

'$body_has_if_then'((_->_)).
'$body_has_if_then'((G,_)) :-
    '$body_has_if_then'(G).
'$body_has_if_then'((_,G)) :-
    '$body_has_if_then'(G).
'$body_has_if_then'((G;_)) :-
    '$body_has_if_then'(G).
'$body_has_if_then'((_;G)) :-
    '$body_has_if_then'(G).

% '$body'(G_0) :-
%     '$variable'(G_0), !,
%     throw(error(instantiation_error,'$body'/1)).
% '$body'((G0_0,G_0)) :-
%     !,
%     '$body'(G0_0),
%     '$body'(G_0).
% '$body'((G0_0;G_0)) :-
%     !,
%     '$body'(G0_0),
%     '$body'(G_0).
% '$body'((G0_0->G_0)) :-
%     !,
%     '$body'(G0_0),
%     '$body'(G_0).
% '$body'(G_0) :-
%     '$callable'(G_0).

'$is_body'(G_0) :-
    '$variable'(G_0), !,
    false.
'$is_body'((G0_0,G_0)) :-
    !,
    '$is_body'(G0_0),
    '$is_body'(G_0).
'$is_body'((G0_0;G_0)) :-
    !,
    '$is_body'(G0_0),
    '$is_body'(G_0).
'$is_body'((G0_0->G_0)) :-
    !,
    '$is_body'(G0_0),
    '$is_body'(G_0).
'$is_body'(G_0) :-
    '$callable'(G_0).

'$callable'(T) :-
    '$atom'(T), !.
'$callable'(T) :-
    '$compound'(T), !.

'$body_has_cut'(T) :-
    '$variable'(T), !,
    throw(error(instantiation_error,'$body_has_cut'/1)).
'$body_has_cut'(!).
'$body_has_cut'((G,_)) :-
    '$body_has_cut'(G).
'$body_has_cut'((_,G)) :-
    '$body_has_cut'(G).
'$body_has_cut'((G;_)) :-
    '$body_has_cut'(G).
'$body_has_cut'((_;G)) :-
    '$body_has_cut'(G).
'$body_has_cut'((_->G)) :-
    '$body_has_cut'(G).
