#!/usr/bin/env python3
"""The program home from outside: home.test on made lists of agents, and open.sh with a stand-in for ph. Expected: our own rules."""
import os, subprocess, sys
from lib import E2D, ROOT
sys.exit(subprocess.run(["sh", ROOT / "apps/home/check.sh"], env=os.environ | {"E2D_BIN": str(E2D)}, timeout=200).returncode)
