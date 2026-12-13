#!/bin/sh
# Process supervision controls only. Never evaluate source or caller text.
set -eu
test "$#" -eq 3
test "$1" = env
test "$2" = lean
test -f "$3"
case "${3##*/}" in
    timeout.lean) sleep 30 & wait ;;
    late.lean) sleep 0.05; exit 0 ;;
    retained-pipes.lean) sleep 30 & exit 0 ;;
    signal.lean) kill -TERM "$$" ;;
    overflow.lean) printf '%0256d' 0 ;;
    *) exit 64 ;;
esac
