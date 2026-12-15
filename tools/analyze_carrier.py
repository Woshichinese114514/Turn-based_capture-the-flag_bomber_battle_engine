#!/usr/bin/env python3
"""按 AI 名字统计抢旗/掉旗/得分/击杀，用于解释胜率来源（只依赖标准库）。

用法：
    python3 tools/analyze_carrier.py out/<run> [out/<run2> ...]

统计口径（从回放事件还原，同一 AI 名字在多个槽位/批次合并）：
* picks：flag_picked 次数；
* drops：携带者阵亡导致的掉旗（unit_died 时该单位正携旗）；
* scores：score 事件次数；
* drop_rate：drops / picks（拾旗后在送回前掉旗的比例）；
* kills：unit_died.by 指向该 AI 单位时的击杀数。
"""
from __future__ import annotations

import glob
import json
import os
import sys
from collections import defaultdict


def analyze_run(run_dir: str, stats):
    replays = sorted(glob.glob(os.path.join(run_dir, "replays", "*.jsonl")))
    for path in replays:
        team_names = {}
        team_of = {}
        carrying = {}
        with open(path, "r", encoding="utf-8") as handle:
            for line in handle:
                line = line.strip()
                if not line:
                    continue
                try:
                    row = json.loads(line)
                except json.JSONDecodeError:
                    continue
                kind = row.get("type")
                if kind == "init":
                    for team in row.get("teams") or []:
                        team_names[team.get("team_id")] = team.get("ai_name")
                elif kind == "frame":
                    for unit in row.get("units") or []:
                        team_of[unit.get("id")] = unit.get("team")
                    for event in row.get("events") or []:
                        etype = event.get("type")
                        if etype == "flag_picked":
                            uid = event.get("unit")
                            carrying[uid] = team_of.get(uid)
                            stats[team_names.get(team_of.get(uid))]["picks"] += 1
                        elif etype == "unit_died":
                            uid = event.get("unit")
                            if uid in carrying:
                                stats[team_names.get(carrying.pop(uid))]["drops"] += 1
                            killer = event.get("by")
                            if killer is not None and killer in team_of:
                                stats[team_names.get(team_of[killer])]["kills"] += 1
                        elif etype == "score":
                            uid = event.get("unit")
                            if uid in carrying:
                                carrying.pop(uid, None)
                            stats[team_names.get(team_of.get(uid))]["scores"] += 1
    return len(replays)


def main() -> None:
    if len(sys.argv) < 2:
        print(__doc__)
        raise SystemExit(2)
    stats = defaultdict(lambda: {"picks": 0, "drops": 0, "scores": 0, "kills": 0})
    total_replays = 0
    for run_dir in sys.argv[1:]:
        total_replays += analyze_run(run_dir, stats)
    print(f"共 {total_replays} 份回放")
    header = f"{'AI':<16}{'picks':>8}{'drops':>8}{'drop_rate':>11}{'scores':>8}{'kills':>8}"
    print(header)
    for name in sorted(stats):
        entry = stats[name]
        rate = entry["drops"] / entry["picks"] if entry["picks"] else 0.0
        print(
            f"{name:<16}{entry['picks']:>8}{entry['drops']:>8}{rate:>11.3f}"
            f"{entry['scores']:>8}{entry['kills']:>8}"
        )


if __name__ == "__main__":
    main()
