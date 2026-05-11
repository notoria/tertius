phrase(NT, S0) :-
    phrase(NT, S0, []).

phrase(NT, _, _) :-
    variable(NT), !,
    throw(error(instantiation_error,phrase/3)).
phrase(NT, S0, S) :-
    catch(dcg_body(NT, S0, S, G), error(E,_), throw(error(E,phrase/3))), !,
    call(G).

:- op(1200,xfx,-->).

% dcg_rule/2 expands a DCG rule into a Prolog rule, when no error
% condition is satisfied.

:- op(1105,xfy,'|').

dcg_rule(( NonTerminal, Terminals --> GRBody ), ( Head :- Body )) :-
   dcg_non_terminal(NonTerminal, S0,S, Head),
   dcg_body(GRBody, S0,S1, Goal1),
   dcg_terminals(Terminals, S, S1, Goal2),
   Body = ( Goal1, Goal2 ).
dcg_rule(( NonTerminal --> GRBody ), ( Head :- Body )) :-
   NonTerminal \= ( _, _ ),
   dcg_non_terminal(NonTerminal, S0,S, Head),
   dcg_body(GRBody, S0,S, Body).

dcg_non_terminal(NonTerminal, _,_, _) :-
    \+ '$body'(NonTerminal),
    throw(error(type_error(callable,NonTerminal),dcg_body/4)).
dcg_non_terminal(NonTerminal, S0,S, Goal) :-
   NonTerminal =.. NonTerminalU,
   '$list_append'(NonTerminalU,[S0,S], GoalU), % as defined in the Prolog prologue
   Goal =.. GoalU.

dcg_terminals(Terminals, _,_, _) :-
   '$list_skip_max'(_, _, Terminals, Tail),
   '$term_functor'(Tail, N, A),
   N/A \= []/0,
   throw(error(type_error(list,Terminals),dcg_body/4)).
dcg_terminals(Terminals, S0,S, S0 = List) :-
   '$list_append'(Terminals, S, List).

dcg_body(Var, _,_, _) :-
   variable(Var),
   throw(error(instantiation_error,dcg_body/4)).
dcg_body(GRBody, S0,S, Body) :-
   nonvariable(GRBody),
   dcg_constr(GRBody),
   dcg_cbody(GRBody, S0,S, Body).
dcg_body(NonTerminal, S0,S, Goal) :-
   nonvariable(NonTerminal),
   \+ dcg_constr(NonTerminal),
   NonTerminal \= ( _ -> _ ),
   NonTerminal \= ( \+ _ ),
   dcg_non_terminal(NonTerminal, S0,S, Goal).

dcg_constr([]).        % 7.14.1
dcg_constr([_|_]).     % 7.14.2 - terminal sequence
dcg_constr(( _, _ )).  % 7.14.3 - concatenation
dcg_constr(( _ ; _ )). % 7.14.4 - alternative
                       % 7.14.5 - if-then-else
dcg_constr(( _'|'_ )). % 7.14.6 - alternative
dcg_constr({_}).       % 7.14.7
dcg_constr(call(_)).   % 7.14.8
dcg_constr(phrase(_)). % 7.14.9
dcg_constr(!).         % 7.14.10
dcg_constr(\+ _).    % 7.14.11 - not (existence impl. defined)
dcg_constr((_->_)).  % 7.14.12 - if-then (existence impl. defined)

dcg_cbody(Var, _,_, _) :-
   variable(Var),
   throw(error(instantiation_error,dcg_body/4)).
dcg_cbody([], S0,S, S0 = S ).
dcg_cbody([T|Ts], S0,S, Goal) :-
   dcg_terminals([T|Ts], S0,S, Goal).
dcg_cbody(( GRFirst, GRSecond ), S0,S, ( First, Second )) :-
   dcg_body(GRFirst, S0,S1, First),
   dcg_body(GRSecond, S1,S, Second).
dcg_cbody(( GREither ; GROr ), S0,S, ( Either ; Or )) :-
   \+ subsumes(( _ -> _ ),GREither),
   dcg_body(GREither, S0,S, Either),
   dcg_body(GROr, S0,S, Or).
dcg_cbody(( GRCond ; GRElse ), S0,S, ( Cond ; Else )) :-
   subsumes(( _ -> _ ), GRCond),
   ( GRIf -> GRThen ) = GRCond,
   dcg_body(GRIf, S0,S1, If),
   dcg_body(GRThen, S1,S, Then),
   Cond = ( If -> Then ),
   dcg_body(GRElse, S0,S, Else).
dcg_cbody(( GREither '|' GROr ), S0,S, ( Either ; Or )) :-
   dcg_body(GREither, S0,S, Either),
   dcg_body(GROr, S0,S, Or).
dcg_cbody({Goal}, _,_, _) :-
    \+ '$body'(Goal),
    throw(error(type_error(callable,Goal),dcg_body/4)).
dcg_cbody({Goal}, S0,S, ( Goal, S0 = S )).
dcg_cbody(call(Cont), S0,S, call(Cont, S0,S)).
dcg_cbody(phrase(Body), S0,S, phrase(Body, S0,S)).
dcg_cbody(!, S0,S, ( !, S0 = S )).
% dcg_cbody(\+ GRBody, S0,S, ( \+ phrase(GRBody,S0,_), S0 = S )).
dcg_cbody(\+ _, _,_, _) :-
   throw(error(representation_error(dcg),_)).
% dcg_cbody(( GRIf -> GRThen ), S0,S, ( If -> Then )) :-
%    dcg_body(GRIf, S0,S1, If),
%    dcg_body(GRThen, S1,S, Then).
dcg_cbody(( _ -> _ ), _,_, _) :-
   throw(error(representation_error(dcg),_)).


term_expansion(T0, [T|Ts], Ts) :-
    nonvariable(T0),
    dcg_rule(T0, T).

goal_expansion(phrase(G__0, S0), phrase(G__0, S0, [])).
goal_expansion(phrase(G__0, S0, S), call(G_0)) :-
    % catch(dcg_body(G__0, S0, S, G_0), error(instantiation_error,_), false).
    catch(dcg_body(G__0, S0, S, G_0), error(_,_), false).
