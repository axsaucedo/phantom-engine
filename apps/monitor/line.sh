#!/bin/sh
# Stands in for the shell of make: runs one line of a recipe as the real shell would, and writes down for which target, when and how it ended.
# make calls it as "line.sh TARGET -c LINE", and without a target for $(shell ...), which is none of our business.
if [ "$1" = "-c" ]; then exec "$E2D_SHELL" "$@"; fi
target=$1; shift
id=$$
printf 'start\t%s\t%s\t%s\t%s\n' "$id" "$MAKELEVEL" "$PWD" "$target" >> "$E2D_STEPS/events"
"$E2D_SHELL" "$@" >> "$E2D_STEPS/$id.out" 2>&1
code=$?
printf 'end\t%s\t%s\n' "$id" "$code" >> "$E2D_STEPS/events"
exit $code
