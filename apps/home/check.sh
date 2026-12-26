#!/bin/sh
# All checks of home: home.test on the made lists, then what needs ph, with a stand-in that writes down what it is asked.
# E2D_BIN is the engine. The ph of the owner is never asked.
here=$(cd "$(dirname "$0")" && pwd)
E2D_BIN=${E2D_BIN:-$here/../../tmp/target/release/e2d}
tmp=$here/../../tmp/home-check
mkdir -p "$tmp" && rm -f "$tmp"/* "$here/live.json"
export E2D_BIN PH_BIN="$tmp/ph" LIST="$tmp/list.json" ASKED="$tmp/asked"
unset HOME_COMMAND HOME_AGENT HOME_DATA
bad=0

cat > "$PH_BIN" <<'END'
#!/bin/sh
[ "$1" = ls ] && exec cat "$LIST"
echo "$*" >> "$ASKED"
[ "$2" != ledger ]
END
chmod +x "$PH_BIN"
# asked NAME WANTED: what ph was asked since the last time
asked() {
  if [ "$(cat "$ASKED" 2>/dev/null)" = "$2" ]; then echo "ok: $1"; else echo "wrong: $1: ph was asked: $(cat "$ASKED" 2>/dev/null)"; bad=1; fi
  rm -f "$ASKED"
}

# Without PH_BIN, as a list from a file has no panes to go to.
env -u PH_BIN "$E2D_BIN" --in "$here" test home.js --data live.json < "$here/home.test" > "$tmp/out" || bad=1
grep -E '^wrong' "$tmp/out"; echo "home.test: $(grep -c '^ok' "$tmp/out") are as they should be"
rm -f "$here/live.json"

cp "$here/agents/12.json" "$LIST"
"$E2D_BIN" test "$here/home.js" > "$tmp/out" <<'END' || bad=1
wait 500
key Enter
wait 300
key Tab
wait 400
key Enter
wait 300
click card-kite
wait 300
click card-kite
wait 300
click wait-ledger
wait 300
click go
wait 500
expect text "ph cannot go to ledger"
END
grep -E '^wrong' "$tmp/out"
asked "Enter, a second click and the button go to the pane" "focus home
focus parser
focus kite
focus ledger"

HOME_AGENT=docs "$E2D_BIN" test "$here/home.js" > "$tmp/out" <<'END' || bad=1
wait 500
expect name text "docs"
END
grep -E '^wrong' "$tmp/out"

new="new -n home-view --right home -- $E2D_BIN $here/home.js"
cp "$here/agents/0.json" "$LIST"
sh "$here/open.sh"; asked "open.sh opens an agent and home" "new -n home
$new
focus home"
HOME_COMMAND="claude -c" sh "$here/open.sh"; asked "open.sh starts HOME_COMMAND" "new -n home -- sh -c claude -c
$new
focus home"
echo '[{"pane":"home","state":"idle"},{"pane":"home-view","state":"none"}]' > "$LIST"
sh "$here/open.sh"; asked "open.sh goes to what is there" "focus home"
# ph puts a new pane at the right of the one that is there, so the two change places and the agent is at the left again.
echo '[{"pane":"home-view","state":"none"}]' > "$LIST"
sh "$here/open.sh"; asked "open.sh puts a new agent at the left of home" "new -n home --right home-view
swap-pane home --back
focus home"
[ $bad = 0 ] && echo "home: all is well"
exit $bad
