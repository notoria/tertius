#!/bin/sh

[ ! -d $(pwd)/target/x86_64-unknown-linux-musl/$1 ] && exit 1
ln -sf $(pwd)/target/x86_64-unknown-linux-musl/$1/ordines /tmp
