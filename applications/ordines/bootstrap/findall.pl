/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    findall/[3,4].
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

findall(Template, Goal, Instances) :-
    findall(Template, Goal, Instances, []).

% findall(Template, Goal, Instances, Tail) :-
%     '$skip_max_list'(_, _, Instances, Zs),
%     '$nonvariable'(Zs),
%     Zs \= [], !,
%     throw(error(type_error(list,Instances),findall/4)).
% findall(Template, Goal, Instances, Tail) :-
%     '$skip_max_list'(_, _, Tail, Zs),
%     '$nonvariable'(Zs),
%     Zs \= [], !,
%     throw(error(type_error(list,Tail),findall/4)).
findall(Template, Goal, Instances, Tail) :-
    '$istorage_reserve'(Key),
    catch(
        '$findall'(Key, Template, Goal, Instances, Tail),
        E,
        '$find_all_exit'(Key, E)
    ).

'$findall'(Key, Template, Goal, _Instances, _Tail) :-
    % catch(Goal, E, ('$find_all_remove'(Key), throw(a))),
    % catch(Goal, E, '$find_all_exit'(Key, E)),
    call(Goal),
    '$istorage_length'(Key, Idx),
    '$istorage_insert'(Key, Idx, Template),
    false.
'$findall'(Key, _Template, _Goal, Instances, Tail) :-
    '$istorage_list'(fifo, Key, Instances, Tail),
    '$istorage_release'(Key).

'$find_all_exit'(Key, E) :-
    '$istorage_release'(Key),
    throw(E).
