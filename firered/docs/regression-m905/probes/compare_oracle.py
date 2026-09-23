"""比对 M904 电池那一份 67 场景报告与 M905 的 68 场景报告：公共场景一个都没变？"""
import json, sys
old = json.load(open("docs/regression-m904/oracle_67scenes_report.json"))
new = json.load(open(sys.argv[1]))
a, b = old["comparisons"], new["comparisons"]
common = sorted(set(a) & set(b))
changed = [(s, a[s].get("diff_pixels"), b[s].get("diff_pixels"),
            a[s].get("diff_pixels_no_exclude"), b[s].get("diff_pixels_no_exclude"))
           for s in common
           if (a[s].get("diff_pixels"), a[s].get("diff_pixels_no_exclude"),
               a[s].get("excluded_bands")) !=
              (b[s].get("diff_pixels"), b[s].get("diff_pixels_no_exclude"),
               b[s].get("excluded_bands"))]
print(f"公共场景 {len(common)}（旧 {len(a)} / 新 {len(b)}）")
if changed:
    print("变了：")
    for s, dp_o, dp_n, dne_o, dne_n in changed:
        print(f"  {s}: diff {dp_o} -> {dp_n} ; no_exclude {dne_o} -> {dne_n}")
else:
    print("变了：无（diff / no_exclude / excluded_bands 三项逐场相同）")
print("新增的场：", sorted(set(b) - set(a)))
bad = sorted(s for s, v in b.items() if v.get("verdict") != "pass")
print("新报告里非 pass 的场：", bad if bad else "无")
print("strict_ok:", new.get("strict_ok"), "needs_review:", new.get("needs_review"))
print("wall_seconds:", new.get("wall_seconds"))
fs = b.get("field_scroll", {})
print("field_scroll 每帧：", [f["diff_pixels"] for f in fs.get("frames", [])])
