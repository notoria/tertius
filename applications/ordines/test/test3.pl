:- flag(occurs_check, false).
:- library("list").
%?- L = [[L],[L,[L]]|_], list_reversed(L, R)
%   L=[[L],[L,[L]]], R=[[[[L],[L,[L]]],[[[L],[L|[[L]]]]]],[[[L],[L|[[L]]]]]]
