#!/bin/sh
# Stands in for the shell of make: runs one line of a recipe as the real shell would, and writes down for which target, when and how it ended.
# make calls it as "line.sh TARGET -c LINE". What $(shell ...) asks comes the same way, but make reads the answer from a pipe, and gets it as it is.
if [ "$1" = "-c" ]; then exec "$E2D_SHELL" "$@"; fi
# Whoever only asks for the rules wants no line to run.
[ "$E2D_STEPS" ] || exit 0
target=$1; shift
if [ -p /dev/fd/1 ]; then exec "$E2D_SHELL" "$@"; fi
id=$$
printf 'start\t%s\t%s\t%s\t%s\t%s\n' "$id" "$MAKELEVEL" "$PWD" "$target" "$E2D_LINE" >> "$E2D_STEPS/events"
# A make that this line calls says so with its own lines.
export E2D_LINE=$id
"$E2D_SHELL" "$@" >> "$E2D_STEPS/$id.out" 2>&1
code=$?
printf 'end\t%s\t%s\n' "$id" "$code" >> "$E2D_STEPS/events"
exit $code
