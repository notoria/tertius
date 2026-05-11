/* - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -
    Stream.
- - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - */

open_stream_with_chars(Cs, Modes, Options0, Stream) :-
    % Mode: [read,write,create,append,truncate]
    '$list_reversed'(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    '$list_element'(Options, type(T)),
    '$list_element'(Options, reposition(R)),
    '$list_element'(Options, eof_action(EoS)),
    '$list_element'(Options, alias(A)), !,
    % '$stream_open'(chars(Cs,Modes,Type,Reposition,EoS,Alias), Stream).
    % '$stream_open'(chars, Cs, M, T, R, EoS, A, Stream).
    '$open_with_chars'(Cs, Modes, T, R, EoS, A, Stream).

stream_from_file(Path, Modes, Options0, Stream) :-
    % Mode: [read,write,create,append,truncate]
    '$list_reversed'(
        [type(text),reposition(false),eof_action(eof_code),alias(_)|Options0],
        Options
    ),
    '$list_element'(Options, type(T)),
    '$list_element'(Options, reposition(R)),
    '$list_element'(Options, eof_action(EoS)),
    '$list_element'(Options, alias(A)), !,
    % '$stream_open'(file(Path,Modes,Type,Reposition,EoS,Alias), Stream).
    % '$stream_open'(file, Path, M, T, R, EoS, A, Stream).
    '$stream_from_file'(Path, Modes, T, R, EoS, A, Stream).

stream_close(Stream, Options0) :-
    '$list_reversed'([force(false)|Options0], Options),
    '$list_element'(Options, force(Force)), !,
    '$stream_close'(Stream, Force).

write_to_stream(Stream, Options0, Term) :-
    '$list_reversed'(
        [variable_names([]),cycle_names([]),squote(true),dquote(false),ops(false)|Options0],
        Options
    ),
    '$list_element'(Options, variable_names(VNs0)),
    '$list_element'(Options, cycle_names(CNs0)),
    '$list_element'(Options, squote(SQ)),
    '$list_element'(Options, dquote(DQ)),
    '$list_element'(Options, ops(I)), !,
        % TODO: in '$write_term'/6?
    % Extract.
    '$list_map'('$term_arg0'(get, 0), VNs0, Ns0),
    '$list_map'('$term_arg0'(get, 0), CNs0, Ns1),
    '$list_append'(Ns0, Ns1, Ns),
    '$list_map'('$term_arg0'(get, 1), VNs0, Ts0),
    '$list_map'('$term_arg0'(get, 1), CNs0, Ts1),
    '$list_append'(Ts0, Ts1, Ts),
    % Variables.
    '$unique_variables'(Term, Vs),
    '$binding_names'(fabricated, Ts, Ns, Vs, VNs, VNs0),
    % Cycles.
    '$list_map'('$term_arg0'(get, 1), CNs0, Cs0),
    '$term_cycles'(Term, Cs1),
    '$list_foldl'('$bindings_simplify'(Cs0), Cs1, Cs, []),
    '$binding_names'(numericals, Ts, Ns, Cs, CNs, CNs0), !,
    % Write.
    % '$stream_write'(term(VNs,CNs,SQ,DQ,I), Stream, Term).
    '$stream_write'(Stream, VNs, CNs, SQ, DQ, I, Term).

put_byte(_Stream, Byte) :-
    '$variable'(Byte),
    throw(error(instantiation_error,put_byte/2)).
put_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ '$integer'(Byte),
    throw(error(type_error(byte,Byte),put_byte/2)).
put_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0),
    throw(error(type_error(byte,Byte),put_byte/2)).
put_byte(Stream, Byte) :-
    % '$stream_put'(byte, Stream, Byte).
    '$put_byte'(Stream, Byte).

put_char(_Stream, Char) :-
    '$variable'(Char),
    throw(error(instantiation_error,put_char/2)).
put_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ '$atom'(Char), !,
    throw(error(type_error(character,Char),put_char/2)).
put_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),put_char/2)).
put_char(Stream, Char) :-
    % '$stream_put'(char, Stream, Char).
    '$put_char'(Stream, Char).

write(A) :-
    '$write_atomic'(user_output, A).

writeq(A) :-
    write_to_stream(user_output, [ops(true)], A).

nl :-
    '$put_char'(user_output, '\n').

nl(Stream) :-
    '$put_char'(Stream, '\n').

flush_stream(Stream) :-
    '$stream_flush'(Stream).

peek_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ '$integer'(Byte), !,
    throw(error(type_error(integer,Byte),peek_byte/2)).
peek_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0), !,
    throw(error(type_error(byte,Byte),peek_byte/2)).
peek_byte(Stream, Byte) :-
    % '$stream_peek'(byte, Stream, Byte).
    '$peek_byte'(Stream, Byte).

peek_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ '$atom'(Char, 1), !,
    throw(error(type_error(character,Char),peek_char/2)).
peek_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),peek_char/2)).
peek_char(Stream, Char) :-
    % '$stream_peek'(char, Stream, Char).
    '$peek_char'(Stream, Char).

get_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    \+ '$integer'(Byte), !,
    throw(error(type_error(integer,Byte),get_byte/2)).
get_byte(_Stream, Byte) :-
    '$nonvariable'(Byte),
    '$list_element'([Byte@<0,Byte@>=256], G_0),
    call(G_0), !,
    throw(error(type_error(byte,Byte),get_byte/2)).
get_byte(Stream, Byte) :-
    % '$stream_get'(byte, Stream, Byte).
    '$get_byte'(Stream, Byte).

get_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ '$atom'(Char), !,
    throw(error(type_error(atom,Char),get_char/2)).
get_char(_Stream, Char) :-
    '$nonvariable'(Char),
    \+ atom_length(Char, 1), !,
    throw(error(type_error(character,Char),get_char/2)).
get_char(Stream, Char) :-
    % How to handle instantiation error?
    % can_be(char, Char, get_char/2),
    % can_be(stream(text), Stream, get_char/2),
    % '$stream_get'(char, Stream, Char).
    '$get_char'(Stream, Char).

stream_read(Stream, Options0, Term) :-
    '$list_reversed'(
        [variables(_),variable_names(_),singletons(_)|Options0],
        Options
    ),
    '$list_element'(Options, variables(Vs)),
    '$list_element'(Options, variable_names(VNs)),
    '$list_element'(Options, singletons(Ss)), !,
    % '$stream_read'(term(Vs,VNs,Ss), Stream, Term).
    '$stream_read'(Stream, Vs, VNs, Ss, Term).

stream_property(Stream, file_name(F)) :-
    % '$stream_get'(file_name, Stream, Name).
    '$stream_file_name'(Stream, F).
stream_property(Stream, modes(Modes)) :-
    % '$stream_get'(modes, Stream, Modes).
    '$stream_modes'(Stream, Modes).
stream_property(Stream, alias(Alias)) :-
    % '$stream_get'(alias, Stream, Alias).
    '$stream_alias'(Stream, Alias).
stream_property(Stream, end_of_stream(Eos)) :-
    % '$stream_get'(eos(true), Stream, Eos).
    '$stream_eos'(Stream, true, Eos).
stream_property(Stream, eof_action(EofA)) :-
    % '$stream_get'(eofa, Stream, EofA).
    '$stream_eof_action'(Stream, EofA).
stream_property(Stream, reposition(Bool)) :-
    % '$stream_get'(reposition, Stream, Bool).
    '$stream_reposition'(Stream, Bool).
stream_property(Stream, type(Type)) :-
    % '$stream_get'(type, Stream, Type).
    '$stream_type'(Stream, Type).
