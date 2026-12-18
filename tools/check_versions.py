#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""版本号三件套一致性检查（Lead 验收用）。

设计意图
========
回放契约规定「引擎版本 / 规则版本 / 地图生成版本」必须同时出现在三处：
  1. manifest.json（一次批量运行的全局声明）
  2. summary.json（评分汇总，供人阅读与存档）
  3. 每份回放的 init 行（Web UI 解析时唯一可见的版本来源）

任何一处漏写、写死旧值、或与另外两处不一致，都会让 Web UI 按错误的策略去解析
同一批数据；而这种错误在单元测试里看不出来（各 crate 各自自洽），只有在
「跨文件」层面才暴露。所以这里做的是跨文件比对，而不是要求某个 crate 单测覆盖。

判定规则（刻意严格）
====================
- manifest 三件套必须齐全且为正整数；
- summary 三件套必须齐全，且与 manifest 完全相等（同一次运行不该出现两套版本）；
- 每份回放 init 的三件套必须与 manifest 完全相等；
- 同时顺带检查 matches.jsonl 的 map_gen_version 与 manifest 一致（它也是协议的一部分，
  下游常按它过滤可比性的对局）。

用法
====
    python3 tools/check_versions.py <out_dir> [<out_dir> ...]

退出码 0 表示全部一致；1 表示存在不一致（全部差异打印出来后退出）。
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

VERSION_KEYS = ("engine_version", "rules_version", "map_gen_version")
U32_MAX = 0xFFFFFFFF


def _is_positive_version(value: object) -> bool:
    """版本号必须是 1..=u32::MAX 的整数；Python 的 bool 是 int 子类，必须显式排除。"""
    return isinstance(value, int) and not isinstance(value, bool) and 0 < value <= U32_MAX


def _replay_policy(manifest: dict):
    """读取 manifest.config.replay_sample 的原始策略字符串（缺失/类型不对返回 None）。"""
    config = manifest.get("config")
    if not isinstance(config, dict):
        return None
    policy = config.get("replay_sample")
    return policy if isinstance(policy, str) else None


def _policy_allows_no_replays(manifest: dict) -> bool:
    """策略为 none 或数字 0 时，合法产出本来就没有回放文件。"""
    policy = _replay_policy(manifest)
    if policy is None:
        return False
    p = policy.strip()
    if p == "none":
        return True
    if p.isdigit():
        return int(p) == 0
    return False


def _load_json(path: Path) -> dict:
    """读 JSON 文件；失败时抛出带文件名的异常，便于定位是哪一批产物坏了。"""
    try:
        with path.open("r", encoding="utf-8") as fh:
            data = json.load(fh)
    except FileNotFoundError:
        raise SystemExit(f"缺少文件：{path}")
    except json.JSONDecodeError as exc:
        raise SystemExit(f"{path} 不是合法 JSON：{exc}")
    if not isinstance(data, dict):
        raise SystemExit(f"{path} 顶层不是 JSON 对象")
    return data


def _versions_of(obj: dict) -> dict:
    """从任意一层对象里抽出三件套（缺字段记为 None，便于报出「漏写」而不是 TypeError）。"""
    return {key: obj.get(key) for key in VERSION_KEYS}


def check_dir(out_dir: Path) -> list[str]:
    """检查一个输出目录，返回人类可读的问题列表（空列表 = 通过）。"""
    problems: list[str] = []

    manifest = _load_json(out_dir / "manifest.json")
    summary = _load_json(out_dir / "summary.json")

    man = _versions_of(manifest)
    for key, value in man.items():
        # 版本号必须是正整数：0 或字符串都说明序列化路径出了问题，
        # 而且 Web UI 侧的「版本不匹配」判断会被这种值污染。
        # [BUG-ATTACK-018][已修复] 复现：manifest/summary/init 的 engine_version 全改为 JSON true 后本检查仍报 OK 退出 0；问题：isinstance(True, int) 为真，布尔版本被当正整数；严重级别：P3
        if not _is_positive_version(value):
            problems.append(f"manifest.json 的 {key}={value!r} 不是正整数")
    listed = manifest.get("versions")
    if isinstance(listed, dict):
        for key in VERSION_KEYS:
            if key in listed and not _is_positive_version(listed[key]):
                problems.append(f"manifest.json 内 versions.{key}={listed[key]!r} 不是正整数")
            if key in listed and listed[key] != man.get(key):
                problems.append(
                    f"manifest.json 内 versions.{key}={listed[key]} 与顶层 {key}={man.get(key)} 不一致"
                )

    summ = _versions_of(summary)
    for key, value in summ.items():
        if not _is_positive_version(value):
            problems.append(f"summary.json 的 {key}={value!r} 不是正整数")
    if summ != man:
        problems.append(f"summary.json 三件套 {summ} 与 manifest.json {man} 不一致")

    # matches.jsonl：逐行解析比按行 split 更抗格式漂移（例如中间出现空行）。
    matches_path = out_dir / "matches.jsonl"
    if not matches_path.exists():
        problems.append(f"缺少 {matches_path}")
    else:
        with matches_path.open("r", encoding="utf-8") as fh:
            for lineno, line in enumerate(fh, start=1):
                line = line.strip()
                if not line:
                    continue
                try:
                    row = json.loads(line)
                except (json.JSONDecodeError, ValueError) as exc:
                    problems.append(f"matches.jsonl:{lineno} 不是合法 JSON：{exc}")
                    continue
                if not isinstance(row, dict):
                    problems.append(
                        f"matches.jsonl:{lineno} 不是 JSON 对象，得到 {type(row).__name__}"
                    )
                    continue
                got = row.get("map_gen_version")
                if not _is_positive_version(got):
                    problems.append(f"matches.jsonl:{lineno} map_gen_version={got!r} 不是正整数")
                elif got != man.get("map_gen_version"):
                    problems.append(
                        f"matches.jsonl:{lineno} map_gen_version={got!r} 与 manifest 的 {man.get('map_gen_version')!r} 不一致"
                    )

    replays = sorted((out_dir / "replays").glob("*.jsonl"))
    # [BUG-ATTACK-019][已修复] 复现：qfr run --replay-sample none 合法产出后本脚本报"replays 下没有回放文件"退出 1；问题：把不产回放的合法策略误判为不一致；严重级别：P3
    if not replays:
        if _policy_allows_no_replays(manifest):
            print(
                f"   说明：manifest.config.replay_sample={_replay_policy(manifest)!r}，"
                "按策略未生成回放，跳过 replays 检查"
            )
        else:
            problems.append(f"{out_dir}/replays 下没有回放文件")
    for path in replays:
        try:
            with path.open("r", encoding="utf-8") as fh:
                first = fh.readline().strip()
        except (OSError, UnicodeDecodeError) as exc:
            problems.append(f"{path.name}: 无法读取首行：{exc}")
            continue
        try:
            init = json.loads(first)
        except (json.JSONDecodeError, ValueError) as exc:
            problems.append(f"{path.name}: 首行不是合法 JSON：{exc}")
            continue
        # [BUG-ATTACK-014][已修复] 复现：把回放首行改成合法 JSON null/[] 后此处 init.get 抛 AttributeError（matches.jsonl 行同理）；问题：未校验解析结果是 dict，工具崩溃而非报告不一致；严重级别：P2
        if not isinstance(init, dict):
            problems.append(f"{path.name}: 首行不是 JSON 对象，得到 {type(init).__name__}")
            continue
        if init.get("type") != "init":
            problems.append(f"{path.name}: 首行 type={init.get('type')!r}，应为 init")
            continue
        # [BUG-REVIEW-017][已修复] 位置 tools/check_versions.py:118 / 问题：只比对 init 顶层三件套，不校验 init.map.map_gen_version 冗余字段与顶层一致（docs/replay-format §3 要求一致，Web UI 会告警） / 严重级别：P3
        map_obj = init.get("map")
        if not isinstance(map_obj, dict):
            problems.append(f"{path.name}: init.map 不是 JSON 对象")
        else:
            map_ver = map_obj.get("map_gen_version")
            if not _is_positive_version(map_ver):
                problems.append(f"{path.name}: init.map.map_gen_version={map_ver!r} 不是正整数")
            elif map_ver != man.get("map_gen_version"):
                problems.append(
                    f"{path.name}: init.map.map_gen_version={map_ver!r} 与 manifest 的 {man.get('map_gen_version')!r} 不一致"
                )
        got = _versions_of(init)
        for key, value in got.items():
            if not _is_positive_version(value):
                problems.append(f"{path.name}: init 的 {key}={value!r} 不是正整数")
        if got != man:
            problems.append(f"{path.name}: init 三件套 {got} 与 manifest {man} 不一致")

    return problems


def main(argv: list[str]) -> int:
    if len(argv) < 2:
        print(__doc__)
        return 2
    failed = False
    for raw in argv[1:]:
        out_dir = Path(raw)
        print(f"== 检查 {out_dir}")
        problems = check_dir(out_dir)
        if not problems:
            print("   OK：manifest / summary / matches / replays 版本号完全一致")
            continue
        failed = True
        for item in problems:
            print(f"   [不一致] {item}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
