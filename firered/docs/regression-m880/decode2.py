"""M880: decode with the map entries' palette bank honoured."""
import re, struct
from pathlib import Path
from PIL import Image
ROOT = Path("/Users/liuyanghe02/develop/open-pokefirered/firered/assets")
TILES = (ROOT / "evolution/bg_tiles.bin").read_bytes(); MAP1 = (ROOT / "evolution/bg_map1.bin").read_bytes()
MAP2 = (ROOT / "evolution/bg_map2.bin").read_bytes(); PAL = (ROOT / "evolution/bg_pal.bin").read_bytes()
TB = (ROOT / "battle_interface/textbox_pal.bin").read_bytes()
rows = [list(struct.unpack_from("<16H", PAL, i * 32)) for i in range(50)]
bank0 = [((TB[i*3] >> 3) | ((TB[i*3+1] >> 3) << 5) | ((TB[i*3+2] >> 3) << 10)) for i in range(len(TB) // 3)]
ch = lambda c: ((c & 31), ((c >> 5) & 31), ((c >> 10) & 31))
MON_BOX = (84, 28, 156, 99)
port_dir = Path("/tmp/m880/cmp7")
st = {}
for ln in open(port_dir / "port.log"):
    m = re.match(r"(\d+) .*?ps=(\d+).*?ix=(-?\d+),iy=(-?\d+),ox=(-?\d+),oy=(-?\d+)", ln)
    if m:
        st[int(m.group(1))] = (int(m.group(2)), (int(m.group(3)), int(m.group(4))), (int(m.group(5)), int(m.group(6))))

def sample(mp, off, row, x, y):
    """-> (15-bit colour, bank) or (None, bank): colour 0 index is transparent."""
    sx, sy = (x + off[0]) % 256, (y + off[1]) % 256
    e = struct.unpack_from("<H", mp, ((sy // 8) * 32 + sx // 8) * 2)[0]
    bank = (e >> 12) & 0xF
    gx = 7 - sx % 8 if e & 0x400 else sx % 8
    gy = 7 - sy % 8 if e & 0x800 else sy % 8
    b = TILES[(e & 0x3FF) * 32 + gy * 4 + gx // 2]
    pi = b & 0xF if gx % 2 == 0 else b >> 4
    if pi == 0:
        return None, bank
    if bank == 10:
        return row[pi], bank
    if bank == 0:
        return bank0[pi], bank
    return None, bank

def load(p):
    if p.suffix == ".png":
        return Image.open(p).convert("RGB").point(lambda v: (v >> 3) << 3).load()
    return Image.frombytes("RGBA", (240, 160), p.read_bytes()).convert("RGB").point(lambda v: (v >> 3) << 3).load()

pairs = [(22870, 893), (22670, 693), (22970, 993), (23030, 1054), (22790, 814)]
tally = {"floor": 0, "up": 0, "other": 0, "single": 0}
banks = {}
other_ex = []
for r, p in pairs:
    ps, inner, outer = st[p]
    pal = rows[ps - 1]
    a, b = load(Path("/tmp/m863-rom") / f"f{r}.png"), load(port_dir / f"port_{p:04}.rgba")
    for y in range(0, 108):
        for x in range(0, 240):
            if MON_BOX[0] <= x < MON_BOX[2] and MON_BOX[1] <= y < MON_BOX[3]: continue
            ra, rb = a[x, y], b[x, y]
            if ra == rb: continue
            c1, k1 = sample(MAP1, inner, pal, x, y)
            c2, k2 = sample(MAP2, outer, pal, x, y)
            rom = tuple(v >> 3 for v in ra)
            banks[(k1, k2)] = banks.get((k1, k2), 0) + 1
            if c1 is not None and c2 is not None:
                A, B = ch(c1), ch(c2)
                fl = tuple((u + v) // 2 for u, v in zip(A, B))
                up = tuple((u + v + 1) // 2 for u, v in zip(A, B))
                if rom == fl: tally["floor"] += 1
                elif rom == up: tally["up"] += 1
                else:
                    tally["other"] += 1
                    if len(other_ex) < 4: other_ex.append((r, x, y, k1, k2, A, B, rom, fl))
            elif c1 is not None or c2 is not None:
                one = ch(c1 if c1 is not None else c2)
                if rom == one: tally["single"] += 1
                else:
                    tally["other"] += 1
                    if len(other_ex) < 8: other_ex.append((r, x, y, k1, k2, one, None, rom, None))
            else:
                tally["other"] += 1
print("differing pixels by (bank1, bank2):", dict(sorted(banks.items(), key=lambda t: -t[1])[:6]))
print("match tally:", tally)
for e in other_ex: print("   ", e)
