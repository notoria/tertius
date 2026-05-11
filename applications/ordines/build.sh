#!/bin/sh

# : > debugger.pl

(   echo '% Ordines:' $(date -R); echo
    cat operators.pl; echo;
    cat exception.pl; echo;
    cat utils.pl; echo;
    cat control.pl; echo;
    cat dif.pl; echo;
    cat not_logical.pl; echo;
    cat misc.pl; echo;
    cat term.pl; echo;
    cat integer.pl; echo;
    cat atom.pl; echo;
    # cat charsio.pl; echo;
    cat call_nth.pl; echo;
    cat findall.pl; echo;
    cat execute_cleanup.pl; echo;
    cat bindings.pl; echo;
    cat stream.pl; echo;
    cat loader.pl; echo;
    cat minimal.pl;
)
