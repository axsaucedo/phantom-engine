#!/usr/bin/env python3
"""Which commands of the test an agent used, from its transcript: used.py TRANSCRIPT... Only counts are printed."""
import collections, json, re, sys
WORDS = "js boxes back to why fork mark rule hunt shot look sheet texts tree find changes expect click key wheel drag move set size".split()
for f in sys.argv[1:]:
    c, calls, saw, off = collections.Counter(), 0, 0, 0
    for line in open(f):
        try: m = json.loads(line).get("message") or {}
        except ValueError: continue
        for b in m.get("content") or [] if isinstance(m.get("content"), list) else []:
            if b.get("type") != "tool_use": continue
            s = json.dumps(b.get("input", {})); calls += 1
            saw += s.count("file_path"); off += "agentic/engine-2d/apps" in s or "git " in s
            for w in re.findall(r"""(?:['"\x60]|\\n|\\")\s*([a-z]+)(?=[ '"\\\x60])""", s):
                if w in WORDS: c[w] += 1
    print(f"{f[-24:-7]} calls {calls}, looked outside {off}: " + ", ".join(f"{k} {v}" for k, v in c.most_common()))
