# Parse capture_log.txt, extract SET_FEATURE packets and test checksum hypotheses
import re, sys, pathlib
log = pathlib.Path(__file__).resolve().parents[2] / "capture" / "app" / "capture_log.txt"
pk = []
for line in open(log, encoding="utf-8", errors="replace"):
    m = re.search(r"SET_FEATURE \[.*?\] len=\d+ : (.*)", line)
    if m: pk.append(bytes(int(x, 16) for x in m.group(1).split()))
    m = re.search(r"GET_FEATURE \[.*?\] OUT len=128 : (.*)", line)
    if m: rd = bytes(int(x, 16) for x in m.group(1).split())
seen = {}
for p in pk: seen.setdefault((p[0], p.hex()), p)
for (rid, _), p in sorted(seen.items()):
    n = p[1]
    if rid == 0xa0: continue
    # the checksum byte is at index 2+n-? -> find the index that fits
    hits = []
    for end in range(3, 64):
        for start in range(0, 4):
            s = sum(p[start:end]) & 0xff
            c = p[end]
            for name, v in (("sum", s), ("neg", (-s) & 0xff), ("not", (~s) & 0xff)):
                for k in range(256):
                    if (v + k) & 0xff == c and k in (0,):
                        hits.append(f"{name}[{start}:{end}]->@{end}")
    print(f"{rid:02x} len={n:3d} {p[:2+n+2].hex(' ')}")
    print("    ", [h for h in hits if int(h.split('@')[1]) >= 2 + n - 2][:6])
print("READ128:", rd.hex(" "))
