#!/usr/bin/env python3
"""Python 工具回归测试（标准库 unittest，不依赖 Rust 二进制或第三方库）。

运行：python3 -m unittest discover -s tools/tests -p 'test_*.py' -v
覆盖 U16–U24、U26–U28、U34（以及 U20 样例生成）。
"""
from __future__ import annotations

import copy
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TOOLS = ROOT / "tools"
SAMPLES = ROOT / "samples"


def run_tool(script: str, *args) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(TOOLS / script), *[str(a) for a in args]],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
        timeout=60,
    )


def base_terrain(width: int = 8, height: int = 8, teams: int = 2):
    terrain = [0] * (width * height)
    if teams == 2:
        bases = [(1, 1), (width - 4, height - 4)]
    else:
        bases = [(1, 1), (width - 4, 1), ((width - 3) // 2, height - 4)]
    for t, (bx, by) in enumerate(bases):
        for dy in range(3):
            for dx in range(3):
                terrain[(by + dy) * width + (bx + dx)] = 3 + t
    return terrain, bases


def make_replay_dicts(team_names=("a", "b"), *, include_seed=True, map_gen=1, engine=1,
                      rules=2, frames=None, init_mutator=None, end_mutator=None,
                      seed=42):
    names = list(team_names)
    teams = len(names)
    width = height = 8
    terrain, bases = base_terrain(width, height, teams)
    init = {
        "type": "init",
        "engine_version": engine,
        "rules_version": rules,
        "map_gen_version": map_gen,
        "map": {"width": width, "height": height, "map_gen_version": map_gen, "terrain": terrain},
        "teams": [
            {"team_id": t, "ai_name": names[t], "base_x": bases[t][0], "base_y": bases[t][1]}
            for t in range(teams)
        ],
        "max_ticks": 300,
        "flag_spawn_interval": 5,
        "center_radius": 4,
    }
    if include_seed:
        init["seed"] = seed
    if init_mutator:
        init_mutator(init)
    if frames is None:
        frames = [{
            "type": "frame", "tick": 1, "scores": [0] * teams,
            "units": [], "flags": [], "bombs": [], "events": [],
        }]
    end = {
        "type": "end", "match_index": 0, "seed": seed, "map_gen_version": map_gen,
        "ticks": len(frames), "scores": [0] * teams, "kills": [0] * teams,
        "deaths": [0] * teams, "winner": None, "ai_names": names,
    }
    if end_mutator:
        end_mutator(end)
    return [init] + frames + [end]


def write_jsonl(objs, path: Path) -> None:
    path.write_text(
        "\n".join(json.dumps(o, ensure_ascii=False, separators=(",", ":")) for o in objs) + "\n",
        encoding="utf-8",
    )


class AnalyzeAiTests(unittest.TestCase):
    def test_duplicate_ai_name_is_scored_per_slot(self):
        # U16：同名 AI 占两个槽位时，按槽位 index 归属分数与胜负。
        with tempfile.TemporaryDirectory() as tmp:
            run_dir = Path(tmp) / "run"
            (run_dir / "replays").mkdir(parents=True)
            frames = [{
                "type": "frame", "tick": 1, "scores": [1, 2],
                "units": [], "flags": [], "bombs": [], "events": [],
            }]
            def end_mut(end):
                end["scores"] = [1, 2]
                end["winner"] = 1
            objs = make_replay_dicts(["dup", "dup"], frames=frames, end_mutator=end_mut)
            write_jsonl(objs, run_dir / "replays" / "r0.jsonl")
            proc = run_tool("analyze_ai.py", "--json", run_dir)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            data = json.loads(proc.stdout)
            stats = data["runs"][0]["by_ai"]["dup"]
            self.assertEqual(stats["appearances"], 2)
            self.assertEqual(stats["wins"], 1)
            self.assertEqual(stats["draws"], 0)
            self.assertAlmostEqual(stats["win_rate"], 0.5)
            self.assertAlmostEqual(stats["avg_score"], 1.5)

    def test_non_object_json_lines_are_counted_bad_not_crash(self):
        # U17：合法非对象 JSON 行（数组/null/字符串）跳过并计入 bad_lines。
        with tempfile.TemporaryDirectory() as tmp:
            run_dir = Path(tmp) / "run"
            (run_dir / "replays").mkdir(parents=True)
            objs = make_replay_dicts()
            text = "\n".join(json.dumps(o, separators=(",", ":")) for o in objs)
            extra = "[1,2,3]\nnull\n\"str\"\n"
            (run_dir / "replays" / "r0.jsonl").write_text(extra + text + "\n", encoding="utf-8")
            proc = run_tool("analyze_ai.py", "--json", run_dir)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            data = json.loads(proc.stdout)
            self.assertEqual(data["runs"][0]["replays"], 1)
            self.assertEqual(data["runs"][0]["totals"]["bad_lines"], 3)

    def test_zero_replays_totals_are_initialized(self):
        # U19：0 份回放时打印不得 KeyError，所有指标初始化为 0。
        with tempfile.TemporaryDirectory() as tmp:
            run_dir = Path(tmp) / "empty"
            run_dir.mkdir()
            proc = run_tool("analyze_ai.py", run_dir)
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
            self.assertNotIn("Traceback", proc.stdout + proc.stderr)
            self.assertIn("0 份回放", proc.stdout)
            self.assertIn("合计: 移动 0 / 冲突 0", proc.stdout)
            proc_json = run_tool("analyze_ai.py", "--json", run_dir)
            self.assertEqual(proc_json.returncode, 0, proc_json.stderr)
            totals = json.loads(proc_json.stdout)["runs"][0]["totals"]
            for key in ("conflicts", "illegal", "moves", "backtracks", "stalls", "void_falls", "bad_lines"):
                self.assertEqual(totals[key], 0, key)


class AnalyzeCarrierTests(unittest.TestCase):
    def test_non_object_line_and_unknown_unit_attribution(self):
        # U18：非对象行跳过；flag_picked 未知单位使用明确兜底键，不让 None 参与排序/格式化。
        with tempfile.TemporaryDirectory() as tmp:
            run_dir = Path(tmp) / "run"
            (run_dir / "replays").mkdir(parents=True)
            frames = [{
                "type": "frame", "tick": 1, "scores": [0, 0],
                "units": [], "flags": [], "bombs": [],
                "events": [{"type": "flag_picked", "unit": 99, "flag": 1}],
            }]
            objs = make_replay_dicts(["alpha", "beta"], frames=frames)
            text = "null\n" + "\n".join(json.dumps(o, separators=(",", ":")) for o in objs) + "\n"
            (run_dir / "replays" / "r0.jsonl").write_text(text, encoding="utf-8")
            proc = run_tool("analyze_carrier.py", run_dir)
            self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
            self.assertNotIn("Traceback", proc.stdout + proc.stderr)
            self.assertIn("unknown", proc.stdout)
            self.assertIn("1 份回放", proc.stdout)


class MakeDemoReplayTests(unittest.TestCase):
    def test_samples_regenerated_and_bomb_kills_use_owner_unit(self):
        # U20：bomb 击杀的 by 必须是放置者 unit id（不是 bomb id），kills 记给 owner 队伍；
        # 重新生成的样例与 samples/ 一致，malformed/version_mismatch 仍保持故意坏数据性质。
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "samples"
            proc = run_tool("make_demo_replay.py", "--out", out)
            self.assertEqual(proc.returncode, 0, proc.stderr)
            for name in ("demo_2p.jsonl", "demo_3p.jsonl", "version_mismatch.jsonl", "malformed.jsonl"):
                self.assertTrue((out / name).is_file(), name)
                self.assertEqual(
                    (out / name).read_text(encoding="utf-8"),
                    (SAMPLES / name).read_text(encoding="utf-8"),
                    f"samples/{name} 应由生成器最新产物保持同步",
                )

            for name in ("demo_2p.jsonl", "demo_3p.jsonl"):
                lines = [json.loads(line) for line in (out / name).read_text(encoding="utf-8").splitlines()]
                unit_team = {}
                first_frame = next(o for o in lines if o.get("type") == "frame")
                for u in first_frame["units"]:
                    unit_team[u["id"]] = u["team"]
                bomb_owner = {}
                after_explosion = False
                current_bomb_owner = None
                bomb_deaths = 0
                for obj in lines:
                    if obj.get("type") != "frame":
                        continue
                    after_explosion = False
                    for e in obj.get("events", []):
                        if e["type"] == "bomb_placed":
                            bomb_owner[e["bomb"]] = e["unit"]
                            after_explosion = False
                        elif e["type"] == "bomb_exploded":
                            after_explosion = True
                            current_bomb_owner = bomb_owner.get(e["bomb"])
                        elif e["type"] == "unit_died":
                            if after_explosion:
                                self.assertEqual(
                                    e["by"], current_bomb_owner,
                                    f"{name}: 炸弹击杀 by 应为放置者 unit id",
                                )
                                self.assertIn(e["by"], unit_team, f"{name}: unit_died.by 应为单位 ID")
                                bomb_deaths += 1
                            else:
                                self.assertIn(e["by"], unit_team, f"{name}: 攻击击杀 by 应为单位 ID")
                        else:
                            after_explosion = False
                self.assertGreater(bomb_deaths, 0, f"{name} 应至少包含一次炸弹击杀用于覆盖 U20")
                end = lines[-1]
                kills_by_rule = [0] * len(end["kills"])
                for obj in lines:
                    if obj.get("type") != "frame":
                        continue
                    for e in obj.get("events", []):
                        if e["type"] == "unit_died" and e["by"] is not None:
                            kills_by_rule[unit_team[e["by"]]] += 1
                self.assertEqual(end["kills"], kills_by_rule, f"{name}: end.kills 口径须与 rules §2 一致")

            # malformed：仍含故意坏行、第 1 行是合法 init、共 8 行。
            raw = (out / "malformed.jsonl").read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(raw), 8)
            first = json.loads(raw[0])
            self.assertEqual(first["type"], "init")
            with self.assertRaises(json.JSONDecodeError):
                json.loads(raw[1])
            self.assertTrue(any("weather_report" in line for line in raw))
            self.assertEqual(raw[6], "")
            # version_mismatch：版本仍为故意不匹配的 99/7。
            mismatch = json.loads((out / "version_mismatch.jsonl").read_text(encoding="utf-8").splitlines()[0])
            self.assertEqual(mismatch["engine_version"], 99)
            self.assertEqual(mismatch["map"]["map_gen_version"], 7)


class ValidateReplayTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)

    def tearDown(self):
        self._tmp.cleanup()

    def write(self, name: str, objs) -> Path:
        path = self.tmp / name
        write_jsonl(objs, path)
        return path

    def test_valid_minimal_and_samples_pass(self):
        path = self.write("valid.jsonl", make_replay_dicts())
        proc = run_tool("validate_replay.py", "--quiet", path)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        for sample in ("demo_2p.jsonl", "demo_3p.jsonl"):
            proc = run_tool("validate_replay.py", "--quiet", "--expect-engine", "1",
                            "--expect-rules", "2", "--expect-map-gen", "1", SAMPLES / sample)
            self.assertEqual(proc.returncode, 0, f"{sample}: {proc.stdout}{proc.stderr}")

    def test_missing_optional_seed_is_accepted(self):
        # U23：init.seed 可选，缺失不报错。
        path = self.write("no_seed.jsonl", make_replay_dicts(include_seed=False))
        proc = run_tool("validate_replay.py", "--quiet", path)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)

    def test_map_version_mismatch_and_bad_types_are_reported(self):
        # U22：map.map_gen_version 冗余一致性与必填字段类型/范围。
        def bad_map(init):
            init["map"]["map_gen_version"] = 9
        path = self.write("mapver.jsonl", make_replay_dicts(init_mutator=bad_map))
        proc = run_tool("validate_replay.py", "--quiet", path)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("map_gen_version", proc.stdout)
        self.assertNotIn("Traceback", proc.stdout + proc.stderr)

        frames = [{
            "type": "frame", "tick": 1, "scores": ["x", 0],
            "units": [{
                "id": 1, "team": [], "x": 1, "y": 1, "hp": "3", "alive": "yes",
                "respawn_timer": "0", "carrying_flag": {}, "attacked_this_turn": "no",
            }],
            "flags": [{"id": "f", "x": 1, "y": 1, "carrier": []}],
            "bombs": [{"id": 1, "x": 1, "y": 1, "team": "0", "timer": "2", "radius": "2"}],
            "events": [
                {"type": "illegal_action", "unit": 1, "action": 5, "reason": []},
                {"type": "bomb_exploded", "bomb": 1, "x": 1, "y": 1, "radius": "big", "hit_units": [1, "x"]},
            ],
        }]
        def bad_end(end):
            end["match_index"] = "0"
            end["kills"] = ["a", "b"]
            end["deaths"] = [None, 0]
            end["ai_names"] = [1, 2]
        path2 = self.write("badtypes.jsonl", make_replay_dicts(frames=frames, end_mutator=bad_end))
        proc = run_tool("validate_replay.py", "--quiet", path2)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertNotIn("Traceback", proc.stdout + proc.stderr)
        self.assertGreaterEqual(proc.stdout.count("ERROR"), 5, proc.stdout)

        # team_id 为数组也不能导致校验器崩溃（不可哈希字段）。
        def bad_team(init):
            init["teams"][0]["team_id"] = []
        path3 = self.write("teamid.jsonl", make_replay_dicts(init_mutator=bad_team))
        proc = run_tool("validate_replay.py", "--quiet", path3)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertNotIn("Traceback", proc.stdout + proc.stderr)

        # flag.carrier=[]（不可哈希）与错误类型同样记录 ERROR 而非 traceback。
        bad_frame = [{
            "type": "frame", "tick": 1, "scores": [0, 0], "units": [],
            "flags": [{"id": 1, "x": 2, "y": 2, "carrier": []}],
            "bombs": [], "events": [],
        }]
        path4 = self.write("carrier.jsonl", make_replay_dicts(frames=bad_frame))
        proc = run_tool("validate_replay.py", "--quiet", path4)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertNotIn("Traceback", proc.stdout + proc.stderr)

    def test_invalid_utf8_and_huge_int_do_not_traceback(self):
        # U21：非法 UTF-8 与超长整数应转成错误条目而非 traceback。
        bad_utf8 = self.tmp / "bad_utf8.jsonl"
        bad_utf8.write_bytes(b'{"type":"frame"}\n\xff\xfe\n')
        proc = run_tool("validate_replay.py", "--quiet", bad_utf8)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("ERROR", proc.stdout)
        self.assertNotIn("Traceback", proc.stdout + proc.stderr)

        huge = self.tmp / "hugeint.jsonl"
        huge.write_text('{"type":"init","seed":' + "9" * 5000 + '}\n', encoding="utf-8")
        proc = run_tool("validate_replay.py", "--quiet", huge)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("ERROR", proc.stdout)
        self.assertNotIn("Traceback", proc.stdout + proc.stderr)


class CheckVersionsTests(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)

    def tearDown(self):
        self._tmp.cleanup()

    def make_run(self, name="run", replay_sample="all", include_replays=True,
                 mutate_manifest=None, mutate_summary=None, mutate_replay_init=None):
        out = self.tmp / name
        (out / "replays").mkdir(parents=True)
        manifest = {
            "engine_version": 1, "rules_version": 2, "map_gen_version": 1,
            "versions": {"engine_version": 1, "rules_version": 2, "map_gen_version": 1},
            "seed_mode": "per-match",
            "config": {"matches": 1, "replay_sample": replay_sample},
            "warnings": [],
        }
        summary = {
            "engine_version": 1, "rules_version": 2, "map_gen_version": 1,
            "versions": {"engine_version": 1, "rules_version": 2, "map_gen_version": 1},
            "total_matches": 1,
        }
        if mutate_manifest:
            mutate_manifest(manifest)
        if mutate_summary:
            mutate_summary(summary)
        (out / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")
        (out / "summary.json").write_text(json.dumps(summary), encoding="utf-8")
        match_row = {
            "match_index": 0, "seed": 42, "map_gen_version": 1, "ticks": 1,
            "scores": [0, 0], "kills": [0, 0], "deaths": [0, 0],
            "winner": None, "ai_names": ["a", "b"], "ai_seeds": [1, 2],
        }
        (out / "matches.jsonl").write_text(json.dumps(match_row) + "\n", encoding="utf-8")
        if include_replays:
            objs = make_replay_dicts(init_mutator=mutate_replay_init)
            write_jsonl(objs, out / "replays" / "match_00000.jsonl")
        return out

    def test_valid_and_missing_replays_policy(self):
        out = self.make_run()
        proc = run_tool("check_versions.py", out)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("OK", proc.stdout)

        # U28：none 策略没有回放是合法产物。
        out_none = self.make_run("none", replay_sample="none", include_replays=False)
        proc = run_tool("check_versions.py", out_none)
        self.assertEqual(proc.returncode, 0, proc.stdout + proc.stderr)
        self.assertIn("跳过 replays 检查", proc.stdout)

        # 策略为 all 却没有回放仍应报不一致。
        out_missing = self.make_run("missing", replay_sample="all", include_replays=False)
        proc = run_tool("check_versions.py", out_missing)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("没有回放文件", proc.stdout)

    def test_null_json_objects_do_not_traceback(self):
        # U24：matches 行与回放首行是合法非对象 JSON（null/[]）时记录问题而非崩溃。
        out = self.make_run("run_null_replay")
        (out / "replays" / "match_00000.jsonl").write_text("null\n", encoding="utf-8")
        proc = run_tool("check_versions.py", out)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertNotIn("Traceback", proc.stdout + proc.stderr)
        self.assertIn("不是 JSON 对象", proc.stdout)

        out2 = self.make_run("run_null_match", replay_sample="none", include_replays=False)
        (out2 / "matches.jsonl").write_text("[1,2]\n", encoding="utf-8")
        proc = run_tool("check_versions.py", out2)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertNotIn("Traceback", proc.stdout + proc.stderr)
        self.assertIn("不是 JSON 对象", proc.stdout)

    def test_bool_and_range_versions_are_rejected(self):
        # U27：布尔不是正整数；范围外版本同样拒绝。
        def bool_manifest(m):
            m["engine_version"] = True
            m["versions"]["engine_version"] = True
        def bool_summary(s):
            s["engine_version"] = True
            s["versions"]["engine_version"] = True
        def bool_init(init):
            init["engine_version"] = True
        out = self.make_run("run_bool", mutate_manifest=bool_manifest,
                            mutate_summary=bool_summary, mutate_replay_init=bool_init)
        proc = run_tool("check_versions.py", out)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("不是正整数", proc.stdout)
        self.assertNotIn("完全一致", proc.stdout)

        def range_manifest(m):
            m["rules_version"] = 4294967296
            m["versions"]["rules_version"] = 4294967296
        out2 = self.make_run("run_range", mutate_manifest=range_manifest)
        proc = run_tool("check_versions.py", out2)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("不是正整数", proc.stdout)

    def test_init_map_version_consistency(self):
        # U26：init.map.map_gen_version 与 manifest / 顶层一致。
        def bad_map(init):
            init["map"]["map_gen_version"] = 9
        out = self.make_run("run_map", mutate_replay_init=bad_map)
        proc = run_tool("check_versions.py", out)
        self.assertEqual(proc.returncode, 1, proc.stdout + proc.stderr)
        self.assertIn("init.map.map_gen_version", proc.stdout)


class BenchAiDocTests(unittest.TestCase):
    def test_docstring_examples_have_no_undefined_teams_flag(self):
        # U34：文档示例不得包含 argparse 未定义的 --teams。
        text = (TOOLS / "bench_ai.py").read_text(encoding="utf-8")
        doc = text.split('"""')[1]
        for line in doc.splitlines():
            if "bench_ai.py" in line:
                self.assertNotIn("--teams", line)
        proc = run_tool("bench_ai.py", "--help")
        self.assertEqual(proc.returncode, 0, proc.stderr)


if __name__ == "__main__":
    unittest.main()
