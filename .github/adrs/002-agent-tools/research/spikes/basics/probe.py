import os, sys, termios, tty, select, time
# In a pane: asks for all that e2d could ask for, and writes down what comes.
old = termios.tcgetattr(0); tty.setraw(0)
os.write(1, b"\x1b[>11u\x1b[?1003h\x1b[?1006h\x1b[?1016h\x1b[?1004h\x1b[?2004h\x1b[?u")
end = time.time() + 60
with open(sys.argv[1], "ab", 0) as f:
    while time.time() < end:
        if select.select([0], [], [], 0.2)[0]: f.write(repr(os.read(0, 4096)).encode() + b"\n")
