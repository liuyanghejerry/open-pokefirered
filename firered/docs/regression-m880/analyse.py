import re, struct
from pathlib import Path
from PIL import Image
ROOT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/assets/evolution")
TILES = (ROOT / "bg_tiles.bin").read_bytes(); MAP1 = (ROOT / "bg_map1.bin").read_bytes()
MAP2 = (ROOT / "bg_map2.bin").read_bytes(); PAL = (ROOT / "bg_pal.bin").read_bytes()
rows = [list(struct.unpack_from("<16H", PAL, i * 32)) for i in range(50)]
ch = lambda c: ((c & 31), ((c >> 5) & 31), ((c >> 10) & 31))
MON_BOX = (84, 28, 156, 99)
port_dir = Path("/tmp/m878/cmp5")
st = {}
for ln in open(port_dir / "port.log"):
    m = re.match(r"(\d+) .*?ps=(\d+).*?ix=(-?\d+),iy=(-?\d+),ox=(-?\d+),oy=(-?\d+)", ln)
    if m:
        st[int(m.group(1))] = (int(m.group(2)), (int(m.group(3)), int(m.group(4))), (int(m.group(5)), int(m.group(6))))
def sample(mp, off, x, y):
    sx, sy = (x + off[0]) % 256, (y + off[1]) % 256
    e = struct.unpack_from("<H", mp, ((sy // 8) * 32 + sx // 8) * 2)[0]
    if ((e >> 12) & 0xF) != 10: return None
    gx = 7 - sx % 8 if e & 0x400 else sx % 8
    gy = 7 - sy % 8 if e & 0x800 else sy % 8
    b = TILES[(e & 0x3FF) * 32 + gy * 4 + gx // 2]
    return b & 0xF if gx % 2 == 0 else b >> 4
def load(p):
    if p.suffix == ".png":
        return Image.open(p).convert("RGB").point(lambda v: (v >> 3) << 3).load()
    return Image.frombytes("RGBA", (240, 160), p.read_bytes()).convert("RGB").point(lambda v: (v >> 3) << 3).load()
pairs = [(22870, 893), (22670, 693), (22970, 993), (23030, 1054), (22790, 814)]
per_class = {}
spatial = {}
for r, p in pairs:
    ps, inner, outer = st[p]
    pal = rows[ps - 1]
    a, b = load(Path("/tmp/m863-rom") / f"f{r}.png"), load(port_dir / f"port_{p:04}.rgba")
    for y in range(0, 108):
        for x in range(0, 240):
            if MON_BOX[0] <= x < MON_BOX[2] and MON_BOX[1] <= y < MON_BOX[3]: continue
            ra, rb = a[x, y], b[x, y]
            if ra == rb: continue
            i1, i2 = sample(MAP1, inner, x, y), sample(MAP2, outer, x, y)
            if i1 is None or i2 is None: continue
            A, B = ch(pal[i1]), ch(pal[i2])
            fl = tuple((u + v) // 2 for u, v in zip(A, B))
            up = tuple((u + v + 1) // 2 for u, v in zip(A, B))
            rom = tuple(v >> 3 for v in ra)
            kind = "up" if rom == up else ("floor" if rom == fl else "other")
            d = per_class.setdefault((i1, i2), {"up": 0, "floor": 0, "other": 0, "n": 0})
            d[kind] += 1; d["n"] += 1
            if kind == "other":
                spatial.setdefault((y // 4, x // 8), 0)
                spatial[(y // 4, x // 8)] += 1
print("classes (n, up, floor, other):")
for k, v in sorted(per_class.items(), key=lambda t: -t[1]["n"])[:12]:
    print(f"  {k}: {v}")
print("spatial histogram of the 'other' pixels (y//4, x//8) buckets, top:")
for k, v in sorted(spatial.items(), key=lambda t: -t[1])[:12]:
    print(f"  y{k[0]*4}-{k[0]*4+3} x{k[1]*8}-{k[1]*8+7}: {v}")
print("total other:", sum(spatial.values()))
