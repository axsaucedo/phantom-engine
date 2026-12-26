#!/bin/sh
# Stands in for the shell of make: runs one line of a recipe as the real shell would, and writes down for which target, when and how it ended.
# make calls it as "line.sh :TARGET -c LINE". What $(shell ...) asks comes the same way, but make reads the answer from a pipe, and gets it as it is.
target=${1#:}; shift
# Outside of a recipe there is no target, as in $(shell $(SHELL) script).
[ "$target" ] || exec "$E2D_SHELL" "$@"
# Whoever only asks for the rules wants no line to run.
[ "$E2D_STEPS" ] || exit 0
if [ -p /dev/fd/1 ]; then exec "$E2D_SHELL" "$@"; fi
id=$$ out=$E2D_STEPS/$$.out
# Not 3 and 4: by those a make -j lends its places to the makes that it calls.
exec 8>>"$out" 9>>"$out"
# The line that called this make may have sent what it says to a file, and there it goes.
if [ "$E2D_LINE" ]; then
  above=$(/usr/bin/stat -f %i "$E2D_STEPS/$E2D_LINE.out")
  [ "$(/usr/bin/stat -f %i <&1)" = "$above" ] || exec 8>&1
  [ "$(/usr/bin/stat -f %i <&2)" = "$above" ] || exec 9>&2
fi
printf 'start\t%s\t%s\t%s\t%s\t%s\n' "$id" "$MAKELEVEL" "$PWD" "$target" "$E2D_LINE" >> "$E2D_STEPS/events"
# A make that this line calls says so with its own lines.
export E2D_LINE=$id
# Of a line that is killed the shell would say so with our own name.
exec 2>/dev/null
"$E2D_SHELL" "$@" >&8 2>&9 8>&- 9>&-
code=$?
printf 'end\t%s\t%s\n' "$id" "$code" >> "$E2D_STEPS/events"
exit $code
