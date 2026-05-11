phrase(A,B):-phrase(A,B,[]).
phrase(A,_,_):-variable(A),!,throw(error(instantiation_error,phrase/3)).
phrase(A,B,C):-catch(dcg_body(A,B,C,D),error(E,_),throw(error(E,phrase/3))),!,call(D).
dcg_rule(-->((A,B),C),(D:-E)):-dcg_non_terminal(A,F,G,D),dcg_body(C,F,H,I),dcg_terminals(B,G,H,J),E=(I,J).
dcg_rule(-->(A,B),(C:-D)):-A\=(_,_),dcg_non_terminal(A,E,F,C),dcg_body(B,E,F,D).
dcg_non_terminal(A,_,_,_):- \+'$body'(A),throw(error(type_error(callable,A),dcg_body/4)).
dcg_non_terminal(A,B,C,D):-A=..E,'$list_append'(E,[B,C],F),D=..F.
dcg_terminals(A,_,_,_):- \+'$term_univ'(_,[],A),throw(error(type_error(list,A),dcg_body/4)).
dcg_terminals(A,B,C,B=D):-'$list_append'(A,C,D).
dcg_body(A,_,_,_):-variable(A),throw(error(instantiation_error,dcg_body/4)).
dcg_body(A,B,C,D):-nonvariable(A),dcg_constr(A),dcg_cbody(A,B,C,D).
dcg_body(A,B,C,D):-nonvariable(A),\+dcg_constr(A),A\=(_->_),A\=(\+_),dcg_non_terminal(A,B,C,D).
dcg_constr([]).
dcg_constr([_|_]).
dcg_constr((_,_)).
dcg_constr((_;_)).
dcg_constr('|'(_,_)).
dcg_constr({_}).
dcg_constr(call(_)).
dcg_constr(phrase(_)).
dcg_constr(!).
dcg_constr(\+_).
dcg_constr((_->_)).
dcg_cbody([],A,B,A=B).
dcg_cbody([A|B],C,D,E):-dcg_terminals([A|B],C,D,E).
dcg_cbody((A,B),C,D,(E,F)):-dcg_body(A,C,G,E),dcg_body(B,G,D,F).
dcg_cbody((A;B),C,D,(E;F)):- \+subsumes((_->_),A),dcg_body(A,C,D,E),dcg_body(B,C,D,F).
dcg_cbody((A;B),C,D,(E;F)):-subsumes((_->_),A),(G->H)=A,dcg_body(G,C,I,J),dcg_body(H,I,D,K),E=(J->K),dcg_body(B,C,D,F).
dcg_cbody('|'(A,B),C,D,(E;F)):-dcg_body(A,C,D,E),dcg_body(B,C,D,F).
dcg_cbody({A},_,_,_):- \+'$body'(A),throw(error(type_error(callable,A),dcg_body/4)).
dcg_cbody({A},B,C,(A,B=C)).
dcg_cbody(call(A),B,C,call(A,B,C)).
dcg_cbody(phrase(A),B,C,phrase(A,B,C)).
dcg_cbody(!,A,B,(!,A=B)).
dcg_cbody(\+_,_,_,_):-throw(error(representation_error(dcg),_)).
dcg_cbody((_->_),_,_,_):-throw(error(representation_error(dcg),_)).
term_expansion(A,[B|C],C):-nonvariable(A),dcg_rule(A,B).
goal_expansion(phrase(A,B),phrase(A,B,[])).
goal_expansion(phrase(A,B,C),call(D)):-catch(dcg_body(A,B,C,D),error(instantiation_error,_),false).
foldl(_,A,A).
foldl(A,B,C):-call(A,B,D),foldl(A,D,C).
foldr(_,A,A).
foldr(A,B,C):-foldr(A,B,D),call(A,D,C).
avlt(A):-variable(A),!,throw(error(instantiation_error,avlt/1)).
avlt(t).
avlt(t(A,_,_,_,_)):- \+ground(A),throw(error(instantiation_error,avlt/1)).
avlt(t(A,_,B,C,D)):-integer(B),avlt(C),avlt(D),'@avlt_compare'(<,C,A),'@avlt_compare'(>,D,A),avlt_height(C,E),avlt_height(D,F),'$integer_add'(G,E,F),G@> -2,G@<2,'$integer_max'(E,F,H),succ(H,B).
'@avlt_compare'(_,t,_).
'@avlt_compare'(A,t(B,_,_,_,_),C):-'$term_compare'(A,B,C,_,_).
'@avlt_size'(A,B,C,D,E):-avlt_height(B,F),avlt_height(C,G),'$term_compare'(H,F,G,_,_),'@avlt_size'(H,A,B,C,D,E).
'@avlt_size'(<,<,A,B,A,B).
'@avlt_size'(=,A,B,C,D,E):-avlt_length(B,F),avlt_length(C,G),'$term_compare'(A,F-B,G-C,_-D,_-E).
'@avlt_size'(>,>,A,B,B,A).
avlt_validate(A):-execute_cleanup((avlt(A),B=true),(B==true->true;throw(error(invalid(A),avlt_validate/1)))).
avlt_length(A,B):-'@avlt_length'(A,0,B).
'@avlt_length'(t,A,A).
'@avlt_length'(t(_,_,_,A,B),C,D):-succ(C,E),'@avlt_length'(A,E,F),'@avlt_length'(B,F,D).
avlt_empty(t).
avlt_empty(t,true).
avlt_empty(t(_,_,_,_,_),false).
avlt_height(t,0).
avlt_height(t(_,_,A,_,_),A).
'@avlt_height'(t,0).
'@avlt_height'(t(_,_,_,A,B),C):-'@avlt_height'(A,D),'@avlt_height'(B,E),'$integer_max'(D,E,F),succ(F,C).
avlt_minimum(t(A,B,_,C,_),D,E):-'@avlt_minimum'(C,A,B,D,E).
'@avlt_minimum'(t,A,B,A,B).
'@avlt_minimum'(t(A,B,_,C,_),_,_,D,E):-'@avlt_minimum'(C,A,B,D,E).
avlt_left(t(_,_,_,A,_),A).
avlt_maximum(t(A,B,_,_,C),D,E):-'@avlt_maximum'(C,A,B,D,E).
'@avlt_maximum'(t,A,B,A,B).
'@avlt_maximum'(t(A,B,_,_,C),_,_,D,E):-'@avlt_maximum'(C,A,B,D,E).
avlt_right(t(_,_,_,_,A),A).
avlt_kvlr(t(A,B,_,C,D),A,B,C,D).
'@avlt_kv'(key,A,_,A).
'@avlt_kv'(value,_,A,A).
'@avlt_kv'(entry,A,B,A-B).
'@avlt_instr'(A,B,C):-'@avlt_instr_0'(A,B,C).
'@avlt_instr_0'(pre,A,[n|B]):-'@avlt_instr_1'(A,B).
'@avlt_instr_0'(in,A,[B,n,C]):-'@avlt_instr_1'(A,[B,C]).
'@avlt_instr_0'(post,A,[B,C,n]):-'@avlt_instr_1'(A,[B,C]).
'@avlt_instr_1'(lr,"lr").
'@avlt_instr_1'(rl,"rl").
avlt_list(A,B,C,D,E):-'@avlt_instr'(A,B,F),'@avlt_list'(F,C,D,E,[]).
'@avlt_list'(_,_,t,A,A).
'@avlt_list'(A,B,t(C,D,_,E,F),G,H):-[I,J,K]=A,'@avlt_list'(A,B,C,D,E,F,I,G,L),'@avlt_list'(A,B,C,D,E,F,J,L,M),'@avlt_list'(A,B,C,D,E,F,K,M,H).
'@avlt_list'(A,B,_,_,C,_,l,D,E):-'@avlt_list'(A,B,C,D,E).
'@avlt_list'(_,A,B,C,_,_,n,[D|E],E):-'@avlt_kv'(A,B,C,D).
'@avlt_list'(A,B,_,_,_,C,r,D,E):-'@avlt_list'(A,B,C,D,E).
avlt_fold(A,B,C,D,E,F):-'@avlt_instr'(A,B,G),'@avlt_fold'(G,C,D,E,F).
'@avlt_fold'(_,_,t,A,A).
'@avlt_fold'(A,B,t(C,D,_,E,F),G,H):-[I,J,K]=A,'@avlt_fold'(A,B,C,D,E,F,I,G,L),'@avlt_fold'(A,B,C,D,E,F,J,L,M),'@avlt_fold'(A,B,C,D,E,F,K,M,H).
'@avlt_fold'(A,B,_,_,C,_,l,D,E):-'@avlt_fold'(A,B,C,D,E).
'@avlt_fold'(_,A,B,C,_,_,n,D,E):-call(A,B,C,D,E).
'@avlt_fold'(A,B,_,_,_,C,r,D,E):-'@avlt_list'(A,B,C,D,E).
avlt_element(A,B,C,D,E):-'@avlt_instr'(A,B,F),'@avlt_element'(F,C,D,E).
'@avlt_element'(A,B,t(C,D,_,E,F),G):-'$list_element'(A,H),'@avlt_element'(A,B,C,D,E,F,H,G).
'@avlt_element'(A,B,_,_,C,_,l,D):-'@avlt_element'(A,B,C,D).
'@avlt_element'(_,A,B,C,_,_,n,D):-'@avlt_kv'(A,B,C,D).
'@avlt_element'(A,B,_,_,_,C,r,D):-'@avlt_element'(A,B,C,D).
avlt_member(t,_,false).
avlt_member(t(A,_,_,B,C),D,E):-'$term_compare'(F,D,A,_,_),'@avlt_member'(F,B,C,D,E).
'@avlt_member'(<,A,_,B,C):-avlt_member(A,B,C).
'@avlt_member'(=,_,_,_,true).
'@avlt_member'(>,_,A,B,C):-avlt_member(A,B,C).
avlt_search(t(A,B,C,D,E),F,G):-'$term_compare'(H,F,A,_,_),'@avlt_search'(H,t(A,B,C,D,E),F,G).
'@avlt_search'(<,t(_,_,_,A,_),B,C):-avlt_search(A,B,C).
'@avlt_search'(=,t(A,B,_,_,_),A,B).
'@avlt_search'(>,t(_,_,_,_,A),B,C):-avlt_search(A,B,C).
avlt_merge(A,B,C):-'@avlt_size'(_,B,A,D,E),avlt_list(in,lr,entry,D,F),'$list_foldl'('@avlt_merge',F,E,C).
'@avlt_merge'(A-B,C,D):-avlt_insert(A,B,C,D).
avlt_insert(A,B,t,t(A,B,1,t,t)).
avlt_insert(A,B,t(C,D,E,F,G),H):-'$term_compare'(I,A,C,_,_),'@avlt_insert'(I,A,B,t(C,D,E,F,G),H).
'@avlt_insert'(<,A,B,t(C,D,_,E,F),G):-avlt_insert(A,B,E,H),avlt_height(H,I),avlt_height(F,J),'$integer_add'(K,I,J),'$integer_max'(I,J,L),succ(L,M),avlt_balance_left(K,t(C,D,M,H,F),G).
'@avlt_insert'(=,A,B,t(A,_,C,D,E),t(A,B,C,D,E)).
'@avlt_insert'(>,A,B,t(C,D,_,E,F),G):-avlt_insert(A,B,F,H),avlt_height(E,I),avlt_height(H,J),'$integer_add'(K,I,J),'$integer_max'(I,J,L),succ(L,M),avlt_balance_right(K,t(C,D,M,E,H),G).
avlt_remove(A,B,t(C,D,E,F,G),H):-'$term_compare'(I,A,C,_,_),'@avlt_remove'(I,A,B,t(C,D,E,F,G),H).
'@avlt_remove'(<,A,B,t(C,D,_,E,F),G):-avlt_remove(A,B,E,H),avlt_height(H,I),avlt_height(F,J),'$integer_add'(K,I,J),'$integer_max'(I,J,L),succ(L,M),avlt_balance_right(K,t(C,D,M,H,F),G).
'@avlt_remove'(=,A,B,t(A,B,_,C,D),E):-once('@avlt_remove'(C,D,E)).
'@avlt_remove'(>,A,B,t(C,D,_,E,F),G):-avlt_remove(A,B,F,H),avlt_height(E,I),avlt_height(H,J),'$integer_add'(K,I,J),'$integer_max'(I,J,L),succ(L,M),avlt_balance_left(K,t(C,D,M,E,H),G).
'@avlt_remove'(t,A,A).
'@avlt_remove'(A,t,A).
'@avlt_remove'(A,B,C):-'@avlt_size'(D,A,B,_,_),'@avlt_remove'(D,A,B,C).
'@avlt_remove'(>,A,B,C):-avlt_remove_maximum(D,E,A,F),avlt_height(F,G),avlt_height(B,H),'$integer_add'(I,G,H),'$integer_max'(G,H,J),succ(J,K),avlt_balance_right(I,t(D,E,K,F,B),C).
'@avlt_remove'(=,A,B,C):-avlt_remove_minimum(D,E,B,F),avlt_height(A,G),avlt_height(F,H),'$integer_add'(I,G,H),'$integer_max'(G,H,J),succ(J,K),avlt_balance_left(I,t(D,E,K,A,F),C).
'@avlt_remove'(<,A,B,C):-avlt_remove_minimum(D,E,B,F),avlt_height(A,G),avlt_height(F,H),'$integer_add'(I,G,H),'$integer_max'(G,H,J),succ(J,K),avlt_balance_left(I,t(D,E,K,A,F),C).
avlt_remove_minimum(A,B,C,D):-'@avlt_remove_minimum'(A,B,C,D),!.
'@avlt_remove_minimum'(A,B,t(A,B,_,t,C),C).
'@avlt_remove_minimum'(A,B,t(C,D,_,E,F),G):-'@avlt_remove_minimum'(A,B,E,H),avlt_height(H,I),avlt_height(F,J),'$integer_add'(K,I,J),'$integer_max'(I,J,L),succ(L,M),avlt_balance_right(K,t(C,D,M,H,F),G).
avlt_remove_maximum(A,B,C,D):-'@avlt_remove_maximum'(A,B,C,D),!.
'@avlt_remove_maximum'(A,B,t(A,B,_,C,t),C).
'@avlt_remove_maximum'(A,B,t(C,D,_,E,F),G):-'@avlt_remove_maximum'(A,B,F,H),avlt_height(E,I),avlt_height(H,J),'$integer_add'(K,I,J),'$integer_max'(I,J,L),succ(L,M),avlt_balance_left(K,t(C,D,M,E,H),G).
avlt_balance(t,t).
avlt_balance(t(A,B,_,C,D),E):-avlt_balance(C,F),avlt_balance(D,G),avlt_height(F,H),avlt_height(G,I),'$integer_add'(J,H,I),'$integer_max'(H,I,K),succ(K,L),avlt_balance(J,t(A,B,L,F,G),E).
avlt_balance(-2,A,B):-!,avlt_balance_left(-2,A,B).
avlt_balance(2,A,B):-!,avlt_balance_right(2,A,B).
avlt_balance(A,B,B):-A@> -2,A@<2.
avlt_balance_left(-2,t(A,B,C,t(D,E,F,G,H),I),J):-avlt_height(G,K),avlt_height(H,L),K@>=L,!,avlt_rotate_right(t(A,B,C,t(D,E,F,G,H),I),J).
avlt_balance_left(-2,t(A,B,_,C,D),E):-!,avlt_rotate_left(C,F),avlt_rotate_right(t(A,B,_,F,D),E).
avlt_balance_left(A,B,B):-A@> -2.
avlt_balance_right(2,t(A,B,C,D,t(E,F,G,H,I)),J):-avlt_height(H,K),avlt_height(I,L),K@=<L,!,avlt_rotate_left(t(A,B,C,D,t(E,F,G,H,I)),J).
avlt_balance_right(2,t(A,B,_,C,D),E):-!,avlt_rotate_right(D,F),avlt_rotate_left(t(A,B,_,C,F),E).
avlt_balance_right(A,B,B):-A@<2.
avlt_rotate_left(t(A,B,_,C,t(D,E,_,F,G)),t(D,E,H,t(A,B,I,C,F),G)):-avlt_height(C,J),avlt_height(F,K),'$integer_max'(J,K,L),succ(L,I),avlt_height(G,M),'$integer_max'(I,M,N),succ(N,H).
avlt_rotate_right(t(A,B,_,t(C,D,_,E,F),G),t(C,D,H,E,t(A,B,I,F,G))):-avlt_height(G,J),avlt_height(F,K),'$integer_max'(J,K,L),succ(L,I),avlt_height(E,M),'$integer_max'(M,I,N),succ(N,H).
list_any(A,[B|_]):-call(A,B).
list_any(A,[_|B]):-list_any(A,B).
list_append([],[]).
list_append([A|B],C):-list_append(A,D,C),list_append(B,D).
list_append([],A,A).
list_append([A|B],C,[A|D]):-list_append(B,C,D).
list_foldl(_,[],A,A).
list_foldl(A,[B|C],D,E):-call(A,B,D,F),list_foldl(A,C,F,E).
list_foldr(_,[],A,A).
list_foldr(A,[B|C],D,E):-list_foldr(A,C,D,F),call(A,B,F,E).
'@list_link'(A,B,C,D):-call(A,C,B),D=B.
list_chain(_,[]).
list_chain(A,[B|C]):-list_foldl('@list_link'(A),C,B,_).
list_element(A,B):-'$list_element'(A,B).
list_last([A|B],C):-list_last(B,A,C).
list_last([],A,A).
list_last([A|B],_,C):-list_last(B,A,C).
list_length(A,B):-variable(B),!,'@list_length'(A,0,B).
list_length(A,B):-integer(B),!,B@>=0,'@list_length'(A,0,B).
'@list_length'(A,B,C):-B==C,!,A=[].
'@list_length'([],A,A).
'@list_length'([_|A],B,C):-'$integer_add'(1,B,D),'@list_length'(A,D,C).
list_nth0(A,B,C):-list_nth0(A,B,C,_).
list_nth0(A,B,C,D):-variable(A),!,'@list_ntake'(0,A,C,B,D).
list_nth0(A,B,C,D):-integer(A),!,A@>=0,'$list_skip_max'(E,A,B,F),'@list_ntake'(E,A,G,F,H),!,C=G,D=H.
list_reversed(A,B):-'@list_reversed'(A,B,[],B).
'@list_reversed'([],[],A,A).
'@list_reversed'([A|B],[_|C],D,E):-'@list_reversed'(B,C,[A|D],E).
list_equisized([],[]).
list_equisized([_|A],[_|B]):-list_equisized(A,B).
list_select(A,[A|B],B).
list_select(A,[B|C],[B|D]):-list_select(A,C,D).
list_nselect(A,B,C,D):-variable(A),!,'@list_nselect'(0,A,B,C,D).
list_nselect(A,B,C,D):-integer(A),!,'@list_nselect'(0,A,E,C,F),!,B=E,D=F.
'@list_nselect'(A,A,B,[B|C],C).
'@list_nselect'(A,B,C,[D|E],[D|F]):-'$integer_add'(A,1,G),'@list_nselect'(G,B,C,E,F).
list_take(A,[A|B],B).
list_take(A,[_|B],C):-list_take(A,B,C).
list_ntake(A,B,C,D):-variable(A),!,'@list_ntake'(0,A,B,C,D).
list_ntake(A,B,C,D):-integer(A),'$list_skip_max'(E,A,C,F),'@list_ntake'(E,A,G,F,H),!,B=G,D=H.
'@list_ntake'(A,B,C,D,E):-A==B,!,D=[C|E].
'@list_ntake'(A,A,B,[B|C],C).
'@list_ntake'(A,B,C,[_|D],E):-'$integer_add'(A,1,F),'@list_ntake'(F,B,C,D,E).
list_split([],[],[]).
list_split([A|B],C,[A|D]):-list_split(B,C,D).
list_split([A|B],[A|C],D):-list_split(B,C,D).
list_sorted(A,B,C):-'$sort'(A,B,D),list_chain(A,D),C=D.
list_uniques(A,B):-'$uniques'(A,C),'@list_uniques'(C),B=C.
'@list_uniques'([]).
'@list_uniques'([A|B]):-list_map(@\=(A),B),'@list_uniques'(B).
list_singles(A,B):-list_uniques(A,_),'$singles'(A,B).
list_transpose([A|B],C):-A=[_|_],'@list_transpose'(A,[A|B],C).
'@list_transpose'([],A,[]):-'@list_column'(A).
'@list_transpose'([_|A],B,[C|D]):-'@list_column'(B,C,E),'@list_transpose'(A,E,D).
'@list_column'([]).
'@list_column'([[]|A]):-'@list_column'(A).
'@list_column'([],[],[]).
'@list_column'([[A|B]|C],[A|D],[B|E]):-'@list_column'(C,D,E).
list_map(_,[]).
list_map(A,[B|C]):-call(A,B),list_map(A,C).
list_map(_,[],[]).
list_map(A,[B|C],[D|E]):-call(A,B,D),list_map(A,C,E).
list_map(_,[],[],[]).
list_map(A,[B|C],[D|E],[F|G]):-call(A,B,D,F),list_map(A,C,E,G).
list_insert(A,B,[A|B]).
list_remove(A,[A|B],B).
if_(A,B,C):-call(A,D),'@if'(D,B,C).
'@if'(A,_,_):-variable(A),!,throw(error(instantiation_error,if_/2)).
'@if'(true,A,_):-!,call(A).
'@if'(false,_,A):-!,call(A).
'@if'(A,_,_):-throw(error(type_error(boolean,A),if_/2)).
=(A,B,C):-A==B,!,C=true.
=(A,B,C):-A\=B,!,C=false.
=(A,A,true).
=(A,B,false):-dif(A,B).
dif(A,B,C):-A\=B,!,C=true.
dif(A,B,C):-A==B,!,C=false.
dif(A,B,true):-dif(A,B).
dif(A,A,false).
','(A,B,C):-if_(A,call(B,C),C=false).
;(A,B,C):-if_(A,C=true,call(B,C)).
portray_clause(A,B):-'@portray_clause'(B,C,[]),'$list_map'(put_char(A),C),'$stream_flush'(A).
'@portray_clause'(A,B,C):-'@format_vnames'(A,D),E=[variable_names(D),ops(true),squote(true),dquote(true)],term_to_chars(A,E,B,F),'@format_space'(B,F,C).
'@format_vnames'(A,B):-'$single_variables'(A,C),'$unique_variables'(C+A,D),'$list_append'(C,E,D),'$list_map'('@format_single',C,F),'$binding_names'(numbervars,[],[],E,G,[]),'$list_append'(F,G,B).
'@format_single'(A,'_'=A).
'@format_space'(A,B,C):-'$list_skip_max'(D,_,A,_),succ(E,D),'$list_skip_max'(E,E,A,[F|_]),atom(F),'$list_element'("#$&*+-./:<=>?@^~\\",F),!,'$list_append'(" .\n",C,B).
'@format_space'(_,A,B):-'$list_append'(".\n",B,A).
_ is A:- \+ground(A),!,throw(error(instantiation_error,(is)/2)).
A is B:-'$integer'(B),!,A=B.
A is B+C:-!,D is B,E is C,'$integer_add'(D,E,A).
A is B-C:-!,D is B,E is C,'$integer_add'(A,E,D).
A is B*C:-!,D is B,E is C,'$integer_mul'(D,E,A).
A is B/C:-!,D is B,E is C,'$integer_mul'(A,E,D).
A is B div C:-!,D is B,E is C,'$integer_ddqr'(floor,D,E,A,_).
A is B mod C:-!,D is B,E is C,'$integer_ddqr'(floor,D,E,_,A).
A is B//C:-!,D is B,E is C,'$integer_ddqr'(trunc,D,E,A,_).
A is B rem C:-!,D is B,E is C,'$integer_ddqr'(trunc,D,E,_,A).
A is B^C:-!,D is B,E is C,'$integer_exp'(D,E,A).
A is gcd(B,C):-!,D is B,E is C,'$integer_gcd'(D,E,A).
A is lcm(B,C):-!,D is B,E is C,'$integer_lcm'(D,E,A).
A is min(B,C):-!,D is B,E is C,'$integer_min'(D,E,A).
A is max(B,C):-!,D is B,E is C,'$integer_max'(D,E,A).
A is B<<C:-!,D is B,E is C,'$integer_shl'(E,D,A).
A is B>>C:-!,D is B,E is C,'$integer_shr'(E,D,A).
A is xor(B,C):-!,D is B,E is C,'$integer_xor'(D,E,A).
A is B/\C:-!,D is B,E is C,'$integer_and'(D,E,A).
A is B\/C:-!,D is B,E is C,'$integer_and'(D,E,A).
A is-B:-!,C is B,'$integer_add'(A,C,0).
A is abs(B):-!,C is B,'$integer_abs'(C,A).
A is sign(B):-!,C is B,'$integer_sgn'(C,A).
A is msb(B):-!,C is B,'$integer_msb'(C,A).
A is lsb(B):-!,C is B,'$integer_lsb'(C,A).
A is popcount(B):-!,C is B,'$integer_ct1'(C,A).
_ is A:-throw(error(evaluation_error(A),(is)/2)).
A<B:-C is A,D is B,C@<D.
A=<B:-C is A,D is B,C@=<D.
A=:=B:-C is A,D is B,C=D.
A>=B:-C is A,D is B,C@>=D.
A>B:-C is A,D is B,C@>D.
A=\=B:-C is A,D is B,C\=D.
'@is_mk'(A,B,C):-C=..[A,B].
*(_).
goal_expansion(*(_),true).
zero(0).
zero(A,B):-term_compare(C,0,A),'@zero'(C,B).
'@zero'(<,false).
'@zero'(=,true).
'@zero'(>,false).
-->(identity(A),[A]).
-->(foldl(_,[],A,A),[]).
-->(foldl(A,[B|C],D,E),(call(A,B,D,F),foldl(A,C,F,E))).
-->(map(_,[]),[]).
-->(map(A,[B|C]),(call(A,B),map(A,C))).
-->(map(_,[],[]),[]).
-->(map(A,[B|C],[D|E]),(call(A,B,D),map(A,C,E))).
log_warn(A,B):-'@portray_clause'(B,C,[]),list_map(put_char(A),"% "),list_map(put_char(A),C),'$stream_flush'(A).
log_warn(A,B,C):-catch(\+B,_,true),log_warn(A,C),false.
log_warn(_,_,_).
log_error(A,B):-log_warn(A,B),halt(1).
log_error(A,B,C):-catch(\+B,_,true),log_warn(A,C),halt(1).
log_error(_,_,_).
start:-initialize(A),engine(stream(2),stream(0),B-B,A,C),finalize(C),halt.
initialize(A):-avlt_empty(B),initialize_builtin(C),initialize_goal_expansion(D),initialize_term_expansion(E),list_foldl(call,[avlt_insert(goal_expansion/2,D),avlt_insert(term_expansion/3,E)],B,F),list_foldl(call,[avlt_insert('$paths',B),avlt_insert('$segments',["."]),avlt_insert('$attributes',[]),avlt_insert('$verifiers',[]),avlt_insert('$reifiers',[]),avlt_insert('$builtins',C),avlt_insert('$predicates',F)],B,A).
initialize_builtin(A):-avlt_empty(B),list_foldl(call,[avlt_insert(var/1,var(C)-variable(C)),avlt_insert(nonvar/1,nonvar(C)-nonvariable(C)),avlt_insert(ground/1,ground(C)-ground(C)),avlt_insert(acyclic_term/1,acyclic_term(C)-acyclic(C)),avlt_insert(integer/1,integer(C)-integer(C)),avlt_insert((=)/2,(C=D)-(C=D)),avlt_insert((@<)/2,(C@<D)-(C@<D)),avlt_insert((@=<)/2,(C@=<D)-(C@=<D)),avlt_insert((@>=)/2,(C@>=D)-(C@>=D)),avlt_insert((@>)/2,(C@>D)-(C@>D)),avlt_insert((==)/2,(C==D)-(C==D)),avlt_insert((\==)/2,(C\==D)-(C\==D)),avlt_insert(sort/2,sort(C,D)-'$sort'(@<,C,D)),avlt_insert(samsort/2,samsort(C,D)-'$sort'(@=<,C,D)),avlt_insert(keysort/2,keysort(C,D)-'@keysort'(C,D)),avlt_insert(subsumes_term/2,subsumes_term(C,D)-subsumes(C,D)),avlt_insert(copy_term/2,copy_term(C,D)-term_copy(C,D)),avlt_insert(term_variables/2,term_variables(C,D)-'$unique_variables'(C,D)),avlt_insert(functor/3,functor(C,D,E)-term_functor(C,D/E)),avlt_insert(arg/3,arg(C,D,E)-'@arg'(C,D,E)),avlt_insert(compare/3,compare(C,D,E)-'$compare'(C,D,E,_,_)),avlt_insert(term_compare/3,term_compare(C,D,E)-term_compare(C,D,E)),avlt_insert((=..)/2,(C=..D)-(C=..D)),avlt_insert((<)/2,(C<D)-(C<D)),avlt_insert((=<)/2,(C=<D)-(C=<D)),avlt_insert((>=)/2,(C>=D)-(C>=D)),avlt_insert((>)/2,(C>D)-(C>D)),avlt_insert((=:=)/2,(C=:=D)-(C=:=D)),avlt_insert((=\=)/2,(C=\=D)-(C=\=D)),avlt_insert((is)/2,(C is D)-(C is D)),avlt_insert(succ/2,succ(C,D)-succ(C,D)),avlt_insert('$skip_max_list'/4,'$skip_max_list'(C,D,E,F)-'$skip_max_list'(C,D,E,F)),avlt_insert('$uniques'/2,'$uniques'(C,D)-'$uniques'(C,D)),avlt_insert(portray_clause/2,portray_clause(C,D)-portray_clause(C,D))],B,A).
'@key'(A-B,s(A,_,B)).
'@keysort'([],[]).
'@keysort'([A|B],C):-D=[A|B],list_equisized(D,C),list_map(term_functor,D,E),list_map(=((-)/2),E),list_map('@key',D,F),list_map(term_arg0(1),F,G),[0|_]=G,list_chain(succ,G),'$sort'(@=<,F,H),list_map('@key',C,H).
'@integer'(A):-nonvariable(A),integer(A).
'@arg'(A,B,C):-succ(D,A),term_arg0(D,B,C).
initialize_goal_expansion(A):-A=[].
initialize_term_expansion(A):-A=[(term_expansion(term_expansion(B,C),[(term_expansion(B,[C|D],D):-true)|E],E):-true),(term_expansion((term_expansion(B,C):-F),[(term_expansion(B,[C|D],D):-F)|E],E):-true)].
finalize(_).
read(A,B,C,D):-repeat,catch('$read_term'(B,E,_,F,_),G,log_error(A,G)),variable(G),!,log_error(A,nonvariable(E),invalid_term(E)),C=E,D=F.
'@read'(A,B,C,D):-repeat,'$read_term'(B,C,_,D,E),log_error(A,nonvariable(C),invalid_term(C)),term_functor(C,F),if_((F=(?-)/1;F=(:-)/1),true,single_variables(A,F,C,E)).
single_variables(_,_,_,[]).
single_variables(A,B,C,[D|E]):-phrase(map(skip_variables,[D|E]),F),if_(B=(:-)/2,(G:-_)=C,G=C),log_error(A,nonvariable(G),invalid_term(C)),term_functor(G,H),'@single_variables'(A,H,F).
'@single_variables'(_,_,[]).
'@single_variables'(A,B,[C|D]):-E=[C|D],list_map(term_arg0(1),E,F),G=[variable_names(E),ops(true),dquote(true)],term_to_chars(single_variables(B,F),G,H,".\n"),list_map(put_char(A),"% "),list_map(put_char(A),H),'$stream_flush'(A),!.
-->(skip_variables(A=_),({atom_chars(A,['_'|_])},!)).
-->(skip_variables(A=B),[A=B]).
engine(A,B,C,D,E):-catch('$read_term'(B,F,_,G,H),I,log_error(A,I)),!,log_error(A,nonvariable(F),invalid_term(F)),term_functor(F,J),if_((J=(?-)/1;J=(:-)/1),true,single_variables(A,J,F,H)),term(A,D,[F],K),*(portray_clause(user_error,F-K)),list_foldl(process(A,B,G),K,s(D,C),s(L,M)),engine(A,B,M,L,E).
engine(A,_,B,C,D):-compile(A,s(C,B),s(D,_)).
read(mesh,A,B):-catch('$read_term'(_,_,_,C,D),E,'@read_error'(mesh,A,E)),!,list_foldl(call,[avlt_insert('$vns',C),avlt_insert('$ss',D)],A,B).
read(load,A,B):-catch('$read_term'(_,_,_,C,D),E,'@read_error'(load,A,E)),!,list_foldl(call,[avlt_insert('$vns',C),avlt_insert('$ss',D)],A,B).
'@read_error'(mesh,_,_):-false.
'@read_error'(load,_,_):-false.
goal_expand(_,A,_):-variable(A),!,throw(error(instantiation_error,goal_expand/3)).
goal_expand(A,B,C):-call_step(solve(goal_expansion(B,_),A,_),2,D,[]),list_map(term_arg0(0),D,E),'$valid_goal_expansion'(B,E),!,[solve(goal_expansion(B,F),A,_)|_]=D,*(portray_clause(user_error,goal_expansion(B,F))),goal_expand(A,F,C).
goal_expand(A,(B,C),D):-!,goal_expand(A,B,E),goal_expand(A,C,F),D=(E,F).
goal_expand(A,(B;C),D):-!,goal_expand(A,B,E),goal_expand(A,C,F),D=(E;F).
goal_expand(A,(B->C),D):-!,goal_expand(A,B,E),goal_expand(A,C,F),D=(E->F).
goal_expand(_,A,A).
term(A,B,C,D):-phrase(map('@term'(A,B),C),D).
-->('@term'(_,_,A),{variable(A),!,throw(error(instantiation_error,term/4))}).
-->('@term'(A,B,C),({call_step(solve(term_expansion(C,_,_),B,_),2,D,[]),D=[_|_],list_map(term_arg0(0),D,E),'$valid_term_expansion'(C,E),!,[solve(term_expansion(C,F,[]),B,_)|_]=D,*(portray_clause(user_error,term_expansion(C,F)))},map('@term'(A,B),F))).
-->('@term'(A,_,B),({conversion(A,B,C)},[C])).
conversion(A,B,C):-term_functor(B,D/E),log_error(A,atom(D),invalid_clause(B)),F=D/E,if_((F=(?-)/1;F=(:-)/1;F=(:-)/2),C=B,C=(B:-true)).
process(_,_,_,A,_,_):-variable(A),throw(error(instantiation_error,process/3)).
process(A,B,C,(?-D),E,F):-log_error(A,query((?-D)),invalid_query((?-D))),compile(A,E,G),query(A,B,C,D,G,F).
process(A,_,_,(:-B),C,D):-log_error(A,directive((:-B)),invalid_directive((:-B))),compile(A,C,E),directive(A,B,E,D).
process(A,_,_,(B:-C),D,E):-F=(B:-C),log_error(A,clause(F),invalid_clause(F)),clause(A,F,D,E).
query(A,B,C,D,s(E,F),s(G,F)):-findall(0,'@query'(A,B,C,D,E,_),_),G=E.
'@query'(A,B,C,D,E,_):-goal_expand(E,D,F),'$optimize_body'(F,G),H=s(false,_),execute_cleanup('@execute'(G,I,J,K,E,_),'@post_execute'(A,J,K,L)),'@last_execute'(L),terms_equations(J,C,I,M,N,O),print_terms(A,L,N,O,M),\+read_key(A,B,H,L),!.
'@execute'(A,B,C,D,E,F):-catch('@@execute'(A,B,D,E,F),C,'@@execute_error'(D,E,F)).
'@@execute'(A,B,C,D,E):-solve(A,D,E),once(goals(E,B)),C=true.
'@@execute_error'(false,A,A).
'@post_execute'(A,B,C,true):-C=false,variable(B),list_map(put_char(A),"%@    false.\n"),'$stream_flush'(A).
'@post_execute'(_,_,_,true).
'@last_execute'(false):-!.
'@last_execute'(true).
terms_equations(A,B,C,D,E,F):-variable(A),!,list_map(term_arg0(0),B,G),list_map(term_arg0(1),B,H),bindings_extract(B,I,J,_),'$unique_variables'(B+C,K),binding_names(fabricated,H,G,K,L,[]),list_map(term_arg0(1),J,M),'$term_cycles'(B,N),list_foldl(bindings_simplify(M),N,O,[]),binding_names(numericals,H,G,O,P,[]),list_map(binding_equation,L,Q,R),list_map(binding_equation,P,S,T),list_map(binding_equation,B,U,V),list_append([I,L,R,T,V],E),list_append([J,P],F),list_append([U,Q,S],W),list_reversed(W,X),nice(X,[],Y),list_append(Y,C,Z),'@@terms_equations'(Z,D).
terms_equations(A,_,_,B,C,D):-'$unique_variables'(A,E),'$term_cycles'(A,F),binding_names(fabricated,[],[],E,G,[]),binding_names(numericals,[],[],F,D,[]),list_map(binding_equation,D,H,I),list_append([G,I],C),list_append(H,[throw(A)],B).
'@@terms_equations'([],[true]).
'@@terms_equations'([A|B],[A|B]).
nice([],A,A).
nice([A|B],C,D):-nice_helper0(A,B,C,E),nice(B,E,D).
nice_helper0(A=B,C,D,E):-variable(B),list_map(term_arg0(1),C,F),list_foldl(nice_count(==(B)),F,0,G),!,nice_helper1(G,B,A,C,D,E),!.
nice_helper0(A,_,B,[A|B]).
nice_helper1(0,_,_,_,A,A).
nice_helper1(1,A,B,C,D,[A=B|D]):-list_map('$unique_variables',C,E),list_append(E,F),list_foldl(nice_count(==(A)),F,0,1).
nice_helper1(_,A,B,_,C,[B=A|C]).
nice_count(A,B,C,D):-call(A,B),!,succ(C,D).
nice_count(_,_,A,A).
print_terms(A,B,C,D,E):-list_append("%@    ",F,G),'@print_terms'(C,D,E,F,H),'@print_last'(B,G,H),list_map(put_char(A),G),'$stream_flush'(A).
'@print_terms'(_,_,[],A,A).
'@print_terms'(A,B,[C|D],E,F):-G=[variable_names(A),cycle_names(B),ops(true),squote(true),dquote(true)],term_to_chars(C,G,E,H),list_foldl('@print_term'(A,B,", "),D,H,F).
'@print_term'(A,B,C,D,E,F):-list_append(C,G,E),H=[variable_names(A),cycle_names(B),ops(true),squote(true),dquote(true)],term_to_chars(D,H,G,F).
'@print_last'(true,A,B):-'@print_space'(A,B,".\n").
'@print_last'(false,_,[]).
'@print_space'(A,B,C):-'$list_skip_max'(D,_,A,B),succ(E,D),'$list_skip_max'(E,E,A,[F|B]),list_element("#$&*+-./:<=>?@^~\\",F),!,B=[' '|C].
'@print_space'(_,A,A).
read_key(_,_,_,true).
read_key(A,_,B,false):-term_arg0(0,B,true),!,list_map(put_char(A),"\n%@ ;\n"),'$stream_flush'(A).
read_key(A,B,C,false):-D=!,decision(A,B,C,D).
nl_throw(A,B):-put_char(A,'\n'),'$stream_flush'(A),throw(B).
decision(A,_,B,a):-'$term_arg0'(put,0,B,true),!,list_map(put_char(A),"\n%@ ;\n"),'$stream_flush'(A).
decision(A,_,_,B):-list_element("; n",B),!,list_map(put_char(A),"\n%@ ;\n"),'$stream_flush'(A).
decision(A,_,_,B):-list_element(".",B),!,list_map(put_char(A),"\n%@ ;  ... .\n"),'$stream_flush'(A),false.
decision(A,B,C,_):-catch(get_char(B,D),E,nl_throw(A,E)),!,decision(A,B,C,D).
decision(A,_,_,_):-list_map(put_char(A),"\n%@ ;\n").
binding_equation(A=B,C=B,A=C).
bindings_extract([],[],[],[]).
bindings_extract([A=B|C],D,E,F):-variable(B),!,D=[A=B|G],bindings_extract(C,G,E,F).
bindings_extract([A=B|C],D,E,F):- \+acyclic(B),!,E=[A=B|G],bindings_extract(C,D,G,F).
bindings_extract([A=B|C],D,E,[A=B|F]):-bindings_extract(C,D,E,F).
binding_names(A,B,C,D,E,F):-list_foldl('@binding_names'(A,B,C),D,s(E,0),s(F,_)).
'@binding_names'(_,A,_,B,s(C,D),s(E,F)):-list_element(A,G),G==B,!,F=D,E=C.
'@binding_names'(A,_,B,C,s([D=C|E],F),s(E,G)):-binding_name(A,B,D,F,G).
binding_name(A,B,C,D,E):-binding_tin(A,D,C),list_map(dif(C),B),!,succ(D,E).
binding_name(A,B,C,D,E):-succ(D,F),binding_name(A,B,C,F,E).
binding_tin(fabricated,A,B):-C is A div 26,D is A mod 26,E is 65+D,char_code(F,E),if_(C=0,G=[],number_chars(C,G)),atom_chars(B,['_',F|G]).
binding_tin(numbervars,A,B):-C is A div 26,D is A mod 26,E is 65+D,char_code(F,E),if_(C=0,G=[],number_chars(C,G)),atom_chars(B,[F|G]).
binding_tin(numericals,A,B):-number_chars(A,C),atom_chars(B,['_'|C]).
bindings_simplify(A,B,C,D):-'$descendants'(B,E),list_element(A,F),list_element(E,G),F==G,!,D=C.
bindings_simplify(_,A,[A|B],B).
directive(A,B,s(C,D),s(E,D)):-'@directive'(A,B,C,E).
'@directive'(A,B,C,D):- \+list_element([include(_),op(_,_,_),set_prolog_flag(_,_),flag(_,_),debug(_),dump],B),!,log_warn(A,unknown_directive(B)),D=C.
'@directive'(A,include(B),C,D):-directive_include(A,B,C,D).
'@directive'(A,op(B,C,D),E,F):-directive_operator(A,B,C,D,E,F).
'@directive'(A,set_prolog_flag(B,C),D,E):-directive_spf(A,B,C,D,E).
'@directive'(A,flag(B,C),D,E):-directive_flag(A,B,C,D,E).
'@directive'(_,debug(A),B,C):-avlt_insert('$debug',A,B,C).
'@directive'(A,dump,B,C):-avlt_search(B,'$predicates',D),avlt_list(in,lr,value,D,E),list_map(list_map(portray_clause(A)),E),C=B.
directive_include(A,B,_,_):- \+ground(B),log_error(A,invalid_directive(include(B))).
directive_include(A,B,_,_):- \+'$list_skip_max'(_,_,B,[]),log_error(A,invalid_directive(include(B))).
directive_include(A,B,_,_):- \+list_map(atom,B),log_error(A,invalid_directive(include(B))).
directive_include(A,B,_,_):-list_element(B,C),\+atom_length(C,1),log_error(A,invalid_directive(include(B))).
directive_include(A,B,C,D):-avlt_search(C,'$segments',E),avlt_search(C,'$paths',F),path_handler(B,G,E,H),\+avlt_search(F,G,[]),!,avlt_insert(G,[],F,I),J=[type(text),reposition(false),eof_action(reset)],open_stream_from_file(G,[read],J,K),list_foldl(call,[avlt_insert('$paths',I),avlt_insert('$segments',H)],C,L),execute_cleanup(engine(A,K,M-M,L,N),close_stream(K,[])),avlt_insert('$segments',E,N,D).
directive_include(_,_,A,A).
path_handler(A,_,_,_):-list_last(A,/),!,throw(error(domain_error(invalid_path,A),path_handler/4)).
path_handler([/|A],B,_,C):-!,list_foldl(segment,D,A,E),\+list_element(E,/),!,C=[[]|D],file_extension(E,F),!,list_append(C,[F],[G|H]),list_foldl(join(/),H,G,B).
path_handler(A,B,C,D):-list_foldl(segment,E,A,F),\+list_element(F,/),!,file_extension(F,G),!,list_append(C,E,D),list_append(D,[G],[H|I]),list_foldl(join(/),I,H,B).
segment(A,B,C):-list_append(A,[/|C],B).
join(A,B,C,D):-list_append(C,[A|B],D).
file_extension(A,B):-list_append(_,".pl",A),!,B=A.
file_extension(A,B):-list_append(A,".pl",B).
directive_operator(A,B,C,D,_,_):- \+ground(B+C+D),log_error(A,invalid_directive(op(B,C,D))).
directive_operator(A,B,C,D,_,_):- \+integer(B),log_error(A,invalid_directive(op(B,C,D))).
directive_operator(A,B,C,D,_,_):-B@<0,log_error(A,invalid_directive(op(B,C,D))).
directive_operator(A,B,C,D,_,_):-B@>1200,log_error(A,invalid_directive(op(B,C,D))).
directive_operator(A,B,C,D,_,_):- \+list_element([fx,fy,xfx,xfy,yfx,xf,yf],C),log_error(A,invalid_directive(op(B,C,D))).
directive_operator(A,B,C,D,_,_):- \+atom(D),log_error(A,invalid_directive(op(B,C,D))).
directive_operator(A,B,C,D,_,_):-list_element([[],{}],D),log_error(A,invalid_directive(op(B,C,D))).
directive_operator(_,A,B,C,D,E):-'$put_operator'(A,B,C),E=D.
directive_spf(A,B,C,_,_):-variable(B),log_error(A,invalid_directive(set_prolog_flag(B,C))).
directive_spf(A,B,C,_,_):- \+atom(B),log_error(A,invalid_directive(set_prolog_flag(B,C))).
directive_spf(A,B,C,D,E):-log_error(A,'$prolog_flag'(put,B,C),invalid_directive(set_prolog_flag(B,C))),E=D.
directive_flag(A,B,C,_,_):-variable(B),log_error(A,invalid_directive(flag(B,C))).
directive_flag(A,B,C,_,_):- \+atom(B),log_error(A,invalid_directive(flag(B,C))).
directive_flag(A,B,C,D,E):-log_error(A,'$prolog_flag'(put,B,C),invalid_directive(flag(B,C))),E=D.
clause(A,(B:-C),s(D,E-F),G):-goal_expand(D,C,H),'$optimize_body'(H,I),J=(B:-I),[J|K]=F,L=s(D,E-K),clause_indicator(J,M),if_((M=goal_expansion/2;M=term_expansion/3),compile(A,L,G),G=L).
clause_indicator((A:-_),B/C):-term_functor(A,B/C),atom(B).
compile(A,s(B,C-[]),s(D,E-E)):-avlt_search(B,'$predicates',F),list_foldl('@compile'(A,B),C,s(F,(?-)/0),s(G,_)),avlt_insert('$predicates',G,B,D).
'@compile'(A,_,B,s(C,D),s(E,F)):-clause_indicator(B,F),if_(D=F,G=C,overwrite(A,F,C,G)),avlt_search(G,F,H),list_append(H,[B],I),avlt_insert(F,I,G,E).
overwrite(A,B,C,D):-if_((B=term_expansion/3;B=goal_expansion/2),D=C,'@overwrite'(A,B,C,D)).
'@overwrite'(A,B,C,D):-log_warn(A,\+avlt_search(C,B,_),overwrite(B)),avlt_insert(B,[],C,D).
valid(A):-variable(A),throw(error(instantiation_error,valid/1)).
valid((A:-B)):-'$body'(A),\+construct(A),'$body'(B).
valid((?-A)):-'$body'(A).
directive((:-A)):-ground(A).
clause((A:-B)):-'$body'(A),\+construct(A),'$body'(B).
query((?-A)):-'$body'(A).
solve(A,_,_):-variable(A),!,throw(error(instantiation_error,solve/3)).
solve(A,B,C):-construct(A),!,solve_construct(A,B,C).
solve(A,B,_):-avlt_search(B,'$debug',true),portray_clause(user_error,step-A),false.
solve(A,B,C):-special(A),!,solve_special(A,B,C),invariants(C).
solve(A,B,C):-term_functor(A,D/E),term_copy(A,F),solve_predicate(D/E,B,F,G),unify(A,F,B,H),solve(G,H,C).
solve_construct(A,B,C):-term_functor(A,D),D=call/E,E@>0,!,A=..[call|F],term_from_call(D,F,G),term_body(D,G,H),'$optimize_body'(H,I),solve(I,B,C).
solve_construct(true,A,A):-true.
solve_construct(false,A,A):-false.
solve_construct(!,A,B):-log_warn(user_error,unimplemented(!)),B=A.
solve_construct((A,B),C,D):-solve(A,C,E),solve(B,E,D).
solve_construct((A->B;C),D,E):-!,solve_if_then_else(A,B,C,D,E).
solve_construct((A;B),C,D):-solve_disjunction(A,B,C,D).
solve_construct((A->B),C,D):-solve_if_then(A,B,C,D).
solve_construct(once(A),B,C):-solve(A,B,C),!.
solve_construct(throw(A),_,_):-throw(A).
solve_construct(catch(A,B,C),D,E):-catch(solve(call(A),D,E),B,solve(C,D,E)).
term_body(A,B,C):-catch('$body'(B),error(D,_),throw(error(D,A))),!,C=B.
term_body(A,B,_):-throw(error(type_error(callable,B),A)).
term_from_call(A,[B|_],_):-variable(B),throw(error(instantiation_error,A)).
term_from_call(A,[B|_],_):-term_functor(B,C/_),\+atom(C),throw(error(type_error(callable,B),A)).
term_from_call(_,[A|B],C):-A=..D,list_append(D,B,E),C=..E.
solve_disjunction(A,_,B,C):-solve(A,B,C).
solve_disjunction(_,A,B,C):-solve(A,B,C).
solve_if_then_else(A,B,_,C,D):-solve(A,C,E),!,solve(B,E,D).
solve_if_then_else(_,_,A,B,C):-solve(A,B,C).
solve_if_then(A,B,C,D):-solve(A,C,E),!,solve(B,E,D).
solve_special(put_attribute(A,B,C),D,E):-put_attribute(A,B,C,D,E).
solve_special(put_verifier(A,B,C),D,E):-put_verifier(A,B,C,D,E).
solve_special(put_reifier(A,B,C),D,E):-put_reifier(A,B,C,D,E).
solve_special(get_attribute(A,B,C),D,E):-get_attribute(A,B,C,D,E).
solve_special(get_verifier(A,B,_),C,D):-get_verifier(A,B,_,C,D).
solve_special(get_reifier(A,B,_),C,D):-get_reifier(A,B,_,C,D).
solve_special(findall(A,B,C),D,E):-findall(A,solve(B,D,_),F),solve(C=F,D,E).
solve_special(countall(A,B),C,D):-countall(solve(A,C,_),E),solve(B=E,C,D).
put_attribute(A,_,_,_,_):-variable(A),!,throw(error(instantiation_error,put_attribute/3)).
put_attribute(_,A,_,_,_):-nonvariable(A),!,throw(error(uninstantiation_error,put_attribute/3)).
put_attribute(+,A,B,C,D):-avlt_search(C,'$attributes',E),list_select(F-G,E,H),A==F,!,term_functor(B,I),avlt_insert(I,B,G,J),avlt_insert('$attributes',[A-J|H],C,D).
put_attribute(+,A,B,C,D):-avlt_search(C,'$attributes',E),avlt_empty(F),term_functor(B,G),avlt_insert(G,B,F,H),avlt_insert('$attributes',[A-H|E],C,D).
put_attribute(-,A,B,C,D):-avlt_search(C,'$attributes',E),list_select(F-G,E,H),A==F,term_functor(B,I),avlt_remove(I,B,G,J),!,if_(avlt_empty(J),K=H,K=[A-J|H]),avlt_insert('$attributes',K,C,D).
put_attribute(-,_,_,A,A).
put_verifier(A,_,_,_,_):-variable(A),!,throw(error(instantiation_error,put_verifier/3)).
put_verifier(_,A,_,_,_):-nonvariable(A),!,throw(error(uninstantiation_error,put_verifier/3)).
put_verifier(+,A,B,C,D):-avlt_search(C,'$verifiers',E),list_select(F-G,E,H),A==F,!,avlt_insert(B,[],G,I),avlt_insert('$verifiers',[A-I|H],C,D).
put_verifier(+,A,B,C,D):-avlt_search(C,'$verifiers',E),avlt_empty(F),avlt_insert(B,[],F,G),avlt_insert('$verifiers',[A-G|E],C,D).
put_verifier(-,A,B,C,D):-avlt_search(C,'$verifiers',E),list_select(F-G,E,H),A==F,avlt_remove(B,[],G,I),!,if_(avlt_empty(I),J=H,J=[A-I|H]),avlt_insert('$verifiers',J,C,D).
put_verifier(-,_,_,A,A).
put_reifier(A,_,_,_,_):-variable(A),!,throw(error(instantiation_error,put_reifier/3)).
put_reifier(_,A,_,_,_):-nonvariable(A),!,throw(error(uninstantiation_error,put_reifier/3)).
put_reifier(+,A,B,C,D):-avlt_search(C,'$reifiers',E),list_select(F-G,E,H),A==F,!,avlt_insert(B,[],G,I),avlt_insert('$reifiers',[A-I|H],C,D).
put_reifier(+,A,B,C,D):-avlt_search(C,'$reifiers',E),avlt_empty(F),avlt_insert(B,[],F,G),avlt_insert('$reifiers',[A-G|E],C,D).
put_reifier(-,A,B,C,D):-avlt_search(C,'$reifiers',E),list_select(F-G,E,H),A==F,avlt_remove(B,[],G,I),!,if_(avlt_empty(I),J=H,J=[A-I|H]),avlt_insert('$reifiers',J,C,D).
put_reifier(-,_,_,A,A).
get_attribute(A,_,_,_,_):-variable(A),!,throw(error(instantiation_error,get_attribute/3)).
get_attribute(_,A,_,_,_):-nonvariable(A),!,throw(error(uninstantiation_error,get_attribute/3)).
get_attribute(+,A,B,C,D):-avlt_search(C,'$attributes',E),list_element(E,F-G),A==F,!,term_functor(B,H),avlt_search(G,H,I),solve(B=I,C,D).
get_attribute(-,A,B,C,_):-avlt_search(C,'$attributes',D),list_element(D,E-F),A==E,term_functor(B,G),avlt_search(F,G,_),!,false.
get_attribute(-,_,_,A,A).
get_verifier(A,_,_,_,_):-variable(A),!,throw(error(instantiation_error,get_verifier/3)).
get_verifier(_,A,_,_,_):-nonvariable(A),!,throw(error(uninstantiation_error,get_verifier/3)).
get_verifier(+,A,B,C,D):-avlt_search(C,'$verifiers',E),list_element(E,F-G),A==F,!,avlt_search(G,B,[]),D=C.
get_verifier(-,A,B,C,_):-avlt_search(C,'$verifiers',D),list_element(D,E-F),A==E,avlt_search(F,B,[]),!,false.
get_verifier(-,_,_,A,A).
get_reifier(A,_,_,_,_):-variable(A),!,throw(error(instantiation_error,get_reifier/3)).
get_reifier(_,A,_,_,_):-nonvariable(A),!,throw(error(uninstantiation_error,get_reifier/3)).
get_reifier(+,A,B,C,D):-avlt_search(C,'$reifiers',E),list_element(E,F-G),A==F,!,avlt_search(G,B,[]),D=C.
get_reifier(-,A,B,C,_):-avlt_search(C,'$reifiers',D),list_element(D,E-F),A==E,avlt_search(F,B,[]),!,false.
get_reifier(-,_,_,A,A).
solve_predicate(A,B,C,D):-avlt_search(B,'$builtins',E),avlt_search(E,A,F),!,term_copy(F,C-G),call(G),D=true.
solve_predicate(A,B,C,D):-avlt_search(B,'$predicates',E),avlt_search(E,A,F),!,G=(C:-_),findall(G,list_element(F,G),H),list_element(H,(C:-D)).
solve_predicate(A,_,_,_):-throw(error(existence_error(procedure,A),solve/3)).
construct(A):-term_functor(A,call/B),B@>0,!.
construct(true).
construct(false).
construct(!).
construct((_,_)).
construct((_;_)).
construct((_->_)).
construct(once(_)).
construct(throw(_)).
construct(catch(_,_,_)).
special(put_attribute(_,_,_)).
special(put_verifier(_,_,_)).
special(put_reifier(_,_,_)).
special(get_attribute(_,_,_)).
special(get_verifier(_,_,_)).
special(get_reifier(_,_,_)).
special(findall(_,_,_)).
special(countall(_,_)).
unify(A,B,C,D):-avlt_search(C,'$verifiers',E),list_map(term_arg0(0),E,F),unify(F,A,B,C,D).
unify(A,B,B,C,D):-list_map(variable,A),'$uniques'(A,A),!,invariants(C),D=C.
unify(A,B,C,D,E):-phrase(equations(B,C),F),phrase(map(unsafe_goal(A),F),G),portray_clause(user_error,unify(A,B-C,G)),phrase(foldl(unifier,G,D,H),I),list_foldl(solve,I,H,E).
-->(equations(A,B),call('@equations'(A,B))).
'@equations'(A,B,C,D):-phrase('@equations'(C,A,B),C,D).
-->('@equations'(_,A,B),({A==B},!)).
-->('@equations'(A,B,C),({nonvariable(B),nonvariable(C)},!,{term_functor(B,D),term_functor(C,D),B=..[E|F],C=..[E|G]},map('@equations'(A),F,G))).
-->('@equations'(A,B,C),({list_element([B=C,C=B],D),\+list_map(\==(D),A)},!)).
-->('@equations'(_,A,B),[A=B]).
-->(unsafe_goal(A,B),({call(B),list_map(variable,A),'$unique_variables'(A,A)},!)).
-->(unsafe_goal(_,A),[A]).
-->(unifier(A=B,C,D),({variable(A),variable(B),avlt_search(C,'$verifiers',E),once((list_element(E,F-G),A==F)),once((list_element(E,H-I),B==H)),avlt_list(in,lr,key,G,J),avlt_list(in,lr,key,I,K),list_append(J,K,L),'$uniques'(L,L)},!,{A=B,merge(C,D),invariants(D)})).
-->(unifier(A=B,C,D),({swap(A,B,E,F),avlt_search(C,'$verifiers',G),list_element(G,H-I),E==H,!,avlt_list(in,lr,key,I,J)},foldl(caller(E,F),J,C,K),{clean(E,K,D),E=F,invariants(D)})).
swap(A,B,C,D):-variable(A),!,C=A,D=B.
swap(A,B,C,D):-variable(B),!,C=B,D=A.
swap(_,_,_,_):-throw(error(uninstantiation_error,swap/4)).
caller(A,B,C,D,E,F,G):-solve(call(C,A,B,F,G),D,E).
merge(A,B):-list_foldl('@merge',['$attributes','$verifiers','$reifiers'],A,B).
'@merge'(A,B,C):-avlt_search(B,A,D),'@merge'(D,E),avlt_insert(A,E,B,C).
'@merge'(A,B):-list_split(A,C,[D-E,F-G]),D==F,!,avlt_merge(E,G,H),'@merge'([D-H|C],B).
'@merge'(A,A).
clean(A,_,_):-nonvariable(A),!,throw(error(uninstantiation_error,clean/3)).
clean(A,B,C):-list_foldl('@clean'(A),['$attributes','$verifiers','$reifiers'],B,C).
'@clean'(A,B,C,D):-avlt_search(C,B,E),list_select(F-_,E,G),A==F,!,avlt_insert(B,G,C,D).
'@clean'(_,_,_,_).
invariants(A):-list_element(['$attributes','$verifiers','$reifiers'],B),\+'@invariant'(A,B),list_map(avlt_search(A),['$attributes','$verifiers','$reifiers'],C),throw(error(invariant_error(C),invariants/1)).
invariants(_).
'@invariant'(A,B):-avlt_search(A,B,C),list_map(term_arg0(0),C,D),list_map(variable,D),'$uniques'(D,D).
goals(A,B):-avlt_search(A,'$reifiers',C),phrase(foldl(goal,C,A,_),B).
-->(goal(A-B,C,D),({avlt_list(in,lr,key,B,E)},foldl('@goal'(A),E,C,D))).
-->('@goal'(A,B,C,D),({solve(call(B,A,E,[]),C,D)},map(identity,E))).
-->('@goal'(_,_,A,A),[]).
term_clause(A,_):-variable(A),throw(error(instantiation_error,term_clause/2)).
term_clause(A,_):-term_functor(A,(?-)/1),throw(error(domain_error(clause,A),term_clause/2)).
term_clause(A,_):-term_functor(A,(:-)/1),throw(error(domain_error(clause,A),term_clause/2)).
term_clause(A,B):-term_functor(A,C/D),atom(C),if_(C/D=(:-)/2,B=A,B=(A:-true)).
mk_builtin(A,B):-avlt_empty(C),list_foldl(mk_builtin,A,C,B).
mk_builtin(A/B,C,D):-atom(A),term_functor(E,A/B),avlt_insert(A/B,E-E,C,D).
test:-initialize(A),solve(foldl(succ,0,B),A,_),portray_clause(user_error,B),false.
