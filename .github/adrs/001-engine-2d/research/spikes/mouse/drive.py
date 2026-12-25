"""What ph passes on to a program in a pane, and what it asks of the terminal: python3 drive.py PATH_OF_THE_MOUSE_SPIKE

A ph daemon of its own and a pseudo-terminal that says it is Ghostty, as in ../shared/measure.py. Nothing of the owner's is touched.
"""
import os, pathlib, re, subprocess, sys, time

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "shared"))
import measure

ASK = r"""stty raw -echo; for q in '16t' '14t' '18t' '5n' '?1003$p' '?1016$p' '>q'; do printf '\033['"$q"; sleep 0.2; done; printf '\033]11;?\033\\'; cat -v"""

with measure.ph_window() as (ph, term, daemon):
    pane = ph("new", "--", "/bin/sh", "-c", ASK)
    ph("focus", pane)
    time.sleep(3)
    print("answers to 16t 14t 18t 5n 1003? 1016? name, ground:\n ", ph("read", pane).strip()[:600])
    ph("close", pane)
    before = len(term.all)
    pane = ph("new", "--", sys.argv[1])
    ph("focus", pane)
    time.sleep(2)
    out = b"".join(b for _, b in term.all[before:])
    print("modes that ph sets in the terminal once the program asked for 1002 1003 1006 1016:", re.findall(rb"\x1b\[\?(?:100[0236]|1016)[hl]", out))
    say = lambda s: (os.write(term.fd, s.encode()), time.sleep(0.15))
    say("\x1b[<0;500;400M")
    say("\x1b[<32;501;400M")
    say("\x1b[<32;502;401M")
    say("\x1b[<0;502;401m")
    say("\x1b[<35;600;500M")  # a move with no button, if the terminal sent one
    say("\x1b[<64;600;500M")
    say("\x1b[<80;600;500M")  # with ctrl
    say("\x1b[<66;600;500M")  # sideways
    say("\x1b[<0;500;400M")
    say("\x1b[<32;2384;8M")  # a drag that ends outside of the pane, at the corner of the window
    say("\x1b[<0;2384;8m")
    print(ph("read", pane))
