#!/bin/sh

RUST_BACKTRACE=1 RUSTFLAGS="-C debug_assertions" cargo build --features=num,cell32 --release
for f in atom_chars.pl occurs_check.pl pg_instr.pl term_arg0.pl term_functor.pl term_rst0.pl term_univ.pl; do
    RUST_BACKTRACE=1 RUSTFLAGS="-C debug_assertions" cargo run --features=num,cell32 --release -- -t halt test/$f -g test
done
