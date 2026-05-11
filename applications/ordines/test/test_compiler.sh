#!/bin/sh

sh -c 'ulimit -c 0; ulimit -s 16384; /tmp/ordines -t halt charon.pl'
