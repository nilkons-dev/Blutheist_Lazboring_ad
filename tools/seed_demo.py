#!/usr/bin/env python3
"""Dev tool: add demo history and body data to a LAZBORING_DATA/state.json so the screenshot tool
(`examples/shot.rs`) has something to draw.  Usage: python3 tools/seed_demo.py <data_dir> [YYYY-MM-DD today]
"""
import json, sys, datetime, pathlib

d = pathlib.Path(sys.argv[1]) / "state.json"
today = datetime.date.fromisoformat(sys.argv[2]) if len(sys.argv) > 2 else datetime.date.today()
s = json.loads(d.read_text())
t = s["train"]

def sets(w, r, n):
    return [{"w": w, "r": r, "kind": "Normal", "done": True, "rir": None} for _ in range(n)]

sessions = []
names = [(1, "Push", "barbell-bench-press", 60), (2, "Pull", "barbell-bent-over-row", 55), (3, "Legs", "barbell-back-squat", 80)]
sid = 100
for k in range(0, 70, 3):
    rid, name, ex, base = names[(k // 3) % 3]
    day = today - datetime.timedelta(days=k + 1)
    w = base + (70 - k) / 14 * 2.5
    sessions.append({"id": sid, "date": day.isoformat(), "routine": rid, "name": name, "secs": 2400 + k * 20, "t0": 0,
                     "ex": [{"ex": ex, "sets": sets(round(w / 2.5) * 2.5, 8, 4)},
                            {"ex": "lat-pulldown", "sets": sets(50, 10, 3)}]})
    sid += 1
t["sessions"] = sessions
t["body"] = [{"date": (today - datetime.timedelta(days=i)).isoformat(), "kg": round(82.0 - (30 - i) * 0.12 + (0.3 if i % 4 == 0 else 0), 1),
              "cm": ({"waist": round(88.0 - (30 - i) * 0.06, 1), "chest": 101.0} if i in (0, 14, 29) else {})}
             for i in range(29, -1, -1) if i % 2 == 0 or i < 5]
t["goal_kg"] = 78.0
t["next_id"] = max(t.get("next_id", 0), sid + 1)
d.write_text(json.dumps(s))
print("seeded", len(sessions), "sessions,", len(t["body"]), "body entries")
