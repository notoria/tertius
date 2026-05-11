#!/bin/sh

RUST_LOG=prolog_machine::instr::desc/"Ctl.*(Call|Execute)" \
cargo run --features=num,cell32 --release -- $@ 3>&1 1>&2 2>&3 3>&- \
    | cut -d' ' -f4 \
    | grep -E -o '".*"/[0-9]+'
