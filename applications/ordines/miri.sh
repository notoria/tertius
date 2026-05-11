#!/bin/sh

echo "true. nat(N, N). :-(nat(N0, N), ('\$integer_add'(N0, 1, N1), nat(N1, N))). ?-(true). ?-((nat(100000000000000000000000000000000000000000, _), '\$gc', !)). ?-((nat(100000000000000000000000000000000000000000, _), '\$gc', !))." | RUST_LOG=trace MIRIFLAGS=-Zmiri-disable-isolation cargo miri run --no-default-features --features=num,terminal
