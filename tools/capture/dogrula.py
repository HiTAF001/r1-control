# Check the formulas in PROTOKOL.md against every captured packet
import re, pathlib, math
log = pathlib.Path(__file__).resolve().parents[2] / "capture" / "app" / "capture_log.txt"
pk = [bytes(int(x, 16) for x in m.group(1).split())
      for l in open(log, encoding="utf-8", errors="replace")
      if (m := re.search(r"SET_FEATURE \[.*?\] len=\d+ : (.*)", l))]
ok = bad = 0
def chk(c, msg):
    global ok, bad
    ok += c; bad += (not c)
    if not c: print("HATA:", msg)
for p in pk:
    if p[0] == 0x04: chk(p[51] == sum(p[3:50]) & 0xff, p.hex())
    if p[0] == 0x05: chk(p[12] == sum(p[3:11]) & 0xff, p.hex())
    if p[0] == 0x06: chk(p[4] == 0xff - p[3], p.hex())
    if p[0] == 0x08: chk(p[58] == sum(p[3:58]) & 0xff, p.hex())
for dpi, b in [(400,0x09),(800,0x12),(1200,0x1c),(2400,0x38),(3200,0x4b),(5000,0x75)]:
    chk(math.floor(dpi*3/128) == b, f"dpi {dpi}")
for dpi, b in [(16000,0xbc),(18000,0xd3)]:
    chk(math.floor(dpi*3/256 + 0.5) == b, f"dpi {dpi}")
for a, b, dk in [(0x33,0xc8,60),(0x13,0xe8,30),(0x13,0xf8,31),(0x33,0xa8,58)]:
    chk(((a & 0xf0) | (b >> 4)) == dk, f"derin {dk}")
print(f"{ok} kontrol doğru, {bad} hata ({len(pk)} paket)")
