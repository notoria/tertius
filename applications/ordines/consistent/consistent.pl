:- library("dcg").
:- library("list").

:- op(1, xf, a).
:- op(1, yf, b).

:- op(2, xf, c).
:- op(2, yf, d).
% :- op(1, xfy, e).

% one11([a/1,b/1,c/2,d/2,e/2]).

:- op(1, fx, f).
:- op(1, xfx, f).

:- op(1, fx, g).
:- op(1, yfx, g).

:- op(1, fx, h).
:- op(1, xfy, h).

:- op(1, fy, i).
:- op(1, xfx, i).

:- op(1, fy, j).
:- op(1, yfx, j).

:- op(1, fy, k).
:- op(1, xfy, k).

two11([(f)/1,(f)/2,(g)/1,(g)/2,(h)/1,(h)/2,(i)/1,(i)/2,(j)/1,(j)/2,(k)/1,(k)/2,(a)/1,(b)/1,(c)/1,(d)/1]).

:- op(1, fx, l).
:- op(2, xfx, l).

:- op(1, fx, m).
:- op(2, yfx, m).

:- op(1, fx, n).
:- op(2, xfy, n).

:- op(1, fy, o).
:- op(2, xfx, o).

:- op(1, fy, p).
:- op(2, yfx, p).

:- op(1, fy, q).
:- op(2, xfy, q).

two12([(l)/1,(l)/2,(m)/1,(m)/2,(n)/1,(n)/2,(o)/1,(o)/2,(p)/1,(p)/2,(q)/1,(q)/2,(a)/1,(b)/1,(c)/1,(d)/1]).

:- op(2, fx, r).
:- op(1, xfx, r).

:- op(2, fx, s).
:- op(1, yfx, s).

:- op(2, fx, t).
:- op(1, xfy, t).

:- op(2, fy, u).
:- op(1, xfx, u).

:- op(2, fy, v).
:- op(1, yfx, v).

:- op(2, fy, w).
:- op(1, xfy, w).

two21([(r)/1,(r)/2,(s)/1,(s)/2,(t)/1,(t)/2,(u)/1,(u)/2,(v)/1,(v)/2,(w)/1,(w)/2,(a)/1,(b)/1,(c)/1,(d)/1]).

consistent :-
    list_element([two11,two12,two21], G_1),
    call(G_1, Fs),
    consistent(Fs, Ts),
    list_map(portray_term(user_output), Ts),% false,
    list_element(Ts, T0),
    %%
        term_to_chars(T0, [ops(true),dquote(true)], Cs0, "."),
        catch(term_from_chars(T, [], Cs0, []), error(syntax_error(_),_), T= ?(T0)),
        \+ term_variant(T0, T),
        portray_term(user_error, T0-T),
        term_to_chars(T0-T, [dquote(true)], Cs, ".\n"),
        list_map(put_char(user_error), Cs),
        halt(1).
    %%
        % term_to_chars(T0, [ops(true),dquote(true)], Cs0, "."),
        % brackets(Cs0, Cs),
        % catch(term_from_chars(T, [], Cs, _), error(syntax_error(_),_), false),
        % term_variant(T0, T),
        % list_map(list_map(put_char(user_output)), [Cs0," ",Cs,"\n"]),
        % false.

brackets(Cs0, Cs) :-
    phrase(brackets(Cs1), Cs0),
    '@brackets'(Cs1, Cs).

'@brackets'(Cs, Cs).
'@brackets'(Cs0, Cs) :-
    brackets(Cs0, Cs).

id(E) --> [E].

map(_G__1, []) --> [].
map(G__1, [E|Es]) --> call(G__1, E), map(G__1, Es).

% brackets(Cs) -->
%     map(id, Cs0), " ", map(id, Cs1),
%     { list_append(Cs0, Cs1, Cs) }.
brackets(Cs) -->
    map(id, Cs0), "(", map(id, Cs1), ")", map(id, Cs2),
    { list_append([Cs0,Cs1,Cs2], Cs) }.

consistent(Fs0, Ts) :-
    list_map(fterm, Fs0, Ts0),
    % portray_term(user_error, fterm),
    list_length(Tss, 3),
    term_copy(Ts0, Es),
    list_chain(tlevel(Es), [[_]|Tss]),
    % portray_term(user_error, tlevel),
    list_append(Tss, Ts),
    term_variables(Ts, Vs),
    list_map(=(!), Vs).

portray_term(S, T) :-
    term_to_chars(T, [ops(true),dquote(true)], Cs, ".\n"),
    list_map(put_char(S), Cs),
    '$stream_flush'(S).

fterm(N/A, T) :-
    term_functor(T, N, A).

tlevel(Es, Ts0, Ts) :-
    findall(T, '@tlevel'(Es, Ts0, T), Ts),
    list_length(Ts0, N0),
    list_length(Ts, N),
    term_variables(Ts0, Vs0),
    list_length(Vs0, Vn0),
    term_variables(Ts, Vs),
    list_length(Vs, Vn),
    term_to_chars(ss(N0,Vn0)-ss(N,Vn), [ops(true),dquote(true)], Cs, "\n"),
    list_map(put_char(user_error), Cs),
    '$stream_flush'(user_error).

'@tlevel'(Es, Ts, T) :-
    list_element(Ts, T0),
    term_copy(T0, T),
    term_variables(T, Vs),
    list_element(Vs, V),
    list_element(Es, V).
