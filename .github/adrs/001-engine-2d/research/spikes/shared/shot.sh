#!/bin/sh
# A picture of a spike to look at: shot.sh RAW OUT.png, for shots of 2352 by 1518
python3 "$(dirname "$0")/png.py" "$1" 2352 1518 "$2" && sips -Z 1400 "$2" >/dev/null
