#!/bin/sh


ulimit -c 0;
cargo build --profile release --quiet --no-default-features --features=freestanding,num,cell64,linear 2> /dev/null;
cp ../../target/x86_64-unknown-linux-musl/release/ordines /tmp/ordines_linear
cargo build --profile release --quiet --no-default-features --features=freestanding,num,cell64,native 2> /dev/null;
cp ../../target/x86_64-unknown-linux-musl/release/ordines /tmp/ordines_native
counter=0;
skip=0;
size=2000;
ordines -t halt -l test/compiler -g gen | xargs -d'\n' -L $size | while read line; do
    echo $line > /tmp/test0.pl;
    counter=$(echo 1+$counter | bc);
    echo $counter;
    cat /tmp/header.pl /tmp/test0.pl > /tmp/test1.pl;
    (   cat /tmp/test1.pl | RUST_BACKTRACE=1 RUST_LOG=prolog_machine::insn=trace /tmp/ordines_linear 2> /tmp/log0.txt;
        sed -e "s/linear/unknown/g" /tmp/log0.txt -i;
    )&
    (   cat /tmp/test1.pl | RUST_BACKTRACE=1 RUST_LOG=prolog_machine::insn=trace /tmp/ordines_native 2> /tmp/log1.txt;
        sed -e "s/native/unknown/g" /tmp/log1.txt -i;
    )&
    wait;
    diff -q /tmp/log0.txt /tmp/log1.txt;
    if [ $? -ne 0 ]; then
        echo 'Issue found'
        break
    fi
done

# mkdir -p /tmp/bad
# ordines -t halt -l test/compiler -g gen | xargs -P $(nproc) -L $size | sh -c '
#     read line;
#     # while read line; do
#         test=$(mktemp);
#         log0=$(mktemp);
#         log1=$(mktemp);
#         echo $line > $test;
#         (   cat /tmp/header.pl $test | RUST_BACKTRACE=1 RUST_LOG=prolog_machine::insn=trace /tmp/ordines_linear 2> $log0;
#             sed -e "s/linear/unknown/g" $log0 -i;
#         )&
#         (   cat /tmp/header.pl $test | RUST_BACKTRACE=1 RUST_LOG=prolog_machine::insn=trace /tmp/ordines_native 2> $log1;
#             sed -e "s/native/unknown/g" $log1 -i;
#         )&
#         wait;
#         diff -q $log0 $log1;
#         if [ $? -ne 0 ]; then
#             mv $test $log0 $log1 /tmp/bad
#         else
#             rm $test $log0 $log1
#         fi
#     # done
#'
