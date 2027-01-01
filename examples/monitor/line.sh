#!/bin/sh
# Stands in for the shell of make: runs one line of a recipe as the real shell would, and writes down for which target, when and how it ended.
# make calls it as "line.sh :TARGET -c LINE". What $(shell ...) asks comes the same way, but make reads the answer from a pipe, and gets it as it is.
target=${1#:}; shift
# Outside of a recipe there is no target, as in $(shell $(SHELL) script).
[ "$target" ] || exec "$E2D_SHELL" "$@"
# Whoever only asks for the rules wants no line to run.
[ "$E2D_STEPS" ] || exit 0
shell=$E2D_SHELL
# A target of the make that we have started can have a shell of its own.
if [ ! "$E2D_LINE" ] && [ -s "$E2D_STEPS/shells" ]; then
  while IFS='	' read -r one name; do [ "$name" != "$target" ] || shell=$one; done < "$E2D_STEPS/shells"
fi
# The answer to $(shell ...) goes into a pipe. So does what a make says that a line has put before one, and only its lines are one level deeper than it is.
if [ -p /dev/fd/1 ] && { [ ! "$E2D_LINE" ] || [ "${MAKELEVEL:-0}" -le "${E2D_LEVEL:-0}" ]; }; then exec "$shell" "$@"; fi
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
export E2D_LINE=$id E2D_LEVEL="${MAKELEVEL:-0}"
# Of a line that is killed the shell would say so with our own name.
exec 2>/dev/null
"$shell" "$@" >&8 2>&9 8>&- 9>&-
code=$?
printf 'end\t%s\t%s\n' "$id" "$code" >> "$E2D_STEPS/events"
exit $code
