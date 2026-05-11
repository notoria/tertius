#!/bin/sh

# : > debugger.pl

echo '% Ordines:' $(date -R);
for file in \
    operators \
    control0 \
    exception \
    utils \
    state \
    control1 \
    check \
    extralogical \
    miscellaneous \
    not_logical \
    dif \
    integer \
    number \
    atom \
    call_nth \
    countall \
    findall \
    call_step \
    execute_cleanup \
    control2 \
    bindings \
    term \
    stream \
    log \
    term_expansion \
    goal_expansion \
    optimizer \
    start;
do
    echo
    cat ${file}.pl
done
