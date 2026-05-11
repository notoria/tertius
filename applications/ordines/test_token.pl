:- library("dcg").
:- library("pio").
:- library("list").
:- library("format").
:- flag(occurs_check, false).


identity(E) --> [E].

map(_G__1, []) --> [].
map(G__1, [E|Es]) --> call(G__1, E), map(G__1, Es).

foldl(_G__3, [], S, S) --> [].
foldl(G__3, [E|Es], S0, S) --> call(G__3, E, S0, S1), foldl(G__3, Es, S1, S).


test :-
    % phrase_from_file(map(identity, Cs), [type(text)], "test_token.pl"), !,
    phrase_from_file(map(identity, Cs), [type(text)], "bootstrap.pl"), !,
    % list_map(put_char(user_output), Cs),
    phrase(foldl(token, Ts, Cs, Cs0), VNs),
    token_from_chars(text, T, [], Cs0, []),
    list_element([layout(_),comment(_)], T), !,
    list_map(portray_clause(user_output), Ts),
    list_length(VNs, N),
    portray_clause(user_output, N),
    false.

% portray_clause(So, T) :-
%     term_to_chars(T, [ops(true),dquote(true)], Cs, ".\n"),
%     list_map(put_char(So), Cs).

token(T, Cs0, Cs) -->
    {   Cs0 = [_|_],
        % token_from_chars(text, T, [], Cs0, Cs).
        token_from_chars(term, T, [variable_names(VNs)], Cs0, Cs)
    },
    % { portray_clause(user_error, T) },
    map(identity, VNs).

token_from_chars(Type, Token, Options0, Cs0, Cs) :-
    '$list_reversed'(
        [variable_names(_)|Options0],
        Options
    ),
    '$list_element'(Options, variable_names(VNs)), !,
    '$token_from_chars'(Type, Token, VNs, Cs0, Cs).
