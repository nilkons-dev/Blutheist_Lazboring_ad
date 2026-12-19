#!/usr/bin/env python3
"""OpenGym catalogue JSON -> crates/core/data/exercises.tsv

Usage: python3 tools/build_catalog.py <opengym_dir> [out.tsv]
Reads <opengym_dir>/catalogue/exercises/*.json (each file: one exercise object or a list of them)
and writes: id, name, bodyPart, target, equipment, category (tab separated, with header).
Key names are matched loosely (bodyPart/body_part, ...). Exercises missing an id or a name are skipped.
UNTESTED against the real OpenGym files (they were not available when this was written).
"""
import glob, json, os, sys

def pick(d, *keys):
    for k in keys:
        v = d.get(k)
        if isinstance(v, list):
            v = v[0] if v else ""
        if v not in (None, ""):
            return str(v).replace("\t", " ").replace("\n", " ").strip()
    return ""

def main():
    src = sys.argv[1]
    out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(os.path.dirname(__file__), "..", "crates", "core", "data", "exercises.tsv")
    rows, seen, skipped = [], set(), 0
    for p in sorted(glob.glob(os.path.join(src, "catalogue", "exercises", "*.json"))):
        data = json.load(open(p, encoding="utf-8"))
        for e in (data if isinstance(data, list) else [data]):
            if not isinstance(e, dict):
                skipped += 1; continue
            r = [pick(e, "id"), pick(e, "name"), pick(e, "bodyPart", "body_part"), pick(e, "target", "primaryMuscles"),
                 pick(e, "equipment"), pick(e, "category") or "strength"]
            if not r[0] or not r[1] or r[0] in seen:
                skipped += 1; continue
            seen.add(r[0]); rows.append(r)
    with open(out, "w", encoding="utf-8") as f:
        f.write("id\tname\tbodyPart\ttarget\tequipment\tcategory\n")
        for r in rows:
            f.write("\t".join(r) + "\n")
    print(f"{len(rows)} exercises written, {skipped} skipped -> {out}")

if __name__ == "__main__":
    main()
