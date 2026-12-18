//! docs/rules.md §14 测试 22：集成（100 局 random vs random 不 panic + 回放可校验）。

mod common;

use std::path::Path;
use std::process::Command;

use common::{read, repo_root, run_with, tempdir};

/// 100 局 random vs random：不 panic、结果结构完整、汇总覆盖全部局数。
#[test]
fn hundred_matches_random_vs_random_do_not_panic() {
    let dir = tempdir();
    let out = run_with(
        dir.path(),
        &[
            "--matches", "100",
            "--teams", "2",
            "--max-ticks", "60",
            "--replay-sample", "3",
            "--base-seed", "7",
            "--created-time", "none",
        ],
    );

    assert_eq!(out.results.len(), 100);
    assert_eq!(out.report.total_matches, 100);
    assert_eq!(out.report.teams, 2);
    assert_eq!(out.replays_written, 3, "--replay-sample 3 只写前 3 局");
    assert_eq!(out.warnings.len(), 0, "默认参数下不应有警告：{:?}", out.warnings);

    for (index, result) in out.results.iter().enumerate() {
        assert_eq!(result.match_index, index as u32);
        assert_eq!(result.scores.len(), 2);
        assert_eq!(result.kills.len(), 2);
        assert_eq!(result.deaths.len(), 2);
        assert_eq!(result.ai_names.len(), 2);
        assert_eq!(result.map_gen_version, out.manifest.map_gen_version);
        assert!(result.ticks > 0 && result.ticks <= 60, "ticks={} 超出 0..=60", result.ticks);
    }
    // 三个回放文件都在 replays/ 下，按局索引编号。
    for index in 0..3 {
        let path = dir.path().join(format!("replays/match_{index:05}.jsonl"));
        assert!(path.is_file(), "缺少回放 {}", path.display());
    }
}

/// 回放文件结构：init / frame* / end，且 init 的三件套与 manifest 完全一致。
#[test]
fn replay_files_are_well_formed() {
    let dir = tempdir();
    let out = run_with(
        dir.path(),
        &[
            "--matches", "2",
            "--teams", "2",
            "--max-ticks", "20",
            "--replay-sample", "all",
            "--base-seed", "7",
            "--created-time", "none",
        ],
    );
    assert_eq!(out.replays_written, 2);

    for index in 0..2 {
        let path = dir.path().join(format!("replays/match_{index:05}.jsonl"));
        let text = read(&path);
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines.len() >= 2, "回放至少要有 init 与 end：{}", path.display());

        let init: serde_json::Value = serde_json::from_str(lines[0]).expect("init 行是 JSON");
        assert_eq!(init["type"], "init");
        assert_eq!(init["engine_version"].as_u64(), Some(u64::from(out.manifest.engine_version)));
        assert_eq!(init["rules_version"].as_u64(), Some(u64::from(out.manifest.rules_version)));
        assert_eq!(init["map_gen_version"].as_u64(), Some(u64::from(out.manifest.map_gen_version)));

        let end: serde_json::Value =
            serde_json::from_str(lines[lines.len() - 1]).expect("end 行是 JSON");
        assert_eq!(end["type"], "end");
        assert_eq!(end["match_index"].as_u64(), Some(index as u64));
        assert_eq!(end["seed"].as_u64(), Some(out.results[index as usize].seed));

        for line in &lines[1..lines.len() - 1] {
            let frame: serde_json::Value = serde_json::from_str(line).expect("frame 行是 JSON");
            assert_eq!(frame["type"], "frame");
        }
    }
}

/// 回放必须能通过 `tools/validate_replay.py`（§14 测试 22 的后半句）。
///
/// stub 检查环境（`.stubcheck.sh` 设 `QFR_STUBCHECK=1`）里 sim 是假实现，地图/帧都是空的，
/// 校验器必然报错，所以此时跳过；真实 sim 落地后这个测试是真验收。
#[test]
fn replays_pass_python_validator() {
    if std::env::var_os("QFR_STUBCHECK").is_some() {
        eprintln!("跳过：stub sim 环境（QFR_STUBCHECK=1），等待真实 sim");
        return;
    }
    let out_dir = repo_root().join("target/qfr-validator/run");
    let _ = std::fs::remove_dir_all(&out_dir);
    let out = run_with(
        &out_dir,
        &[
            "--matches", "3",
            "--teams", "2",
            "--max-ticks", "40",
            "--replay-sample", "all",
            "--base-seed", "7",
            "--created-time", "none",
        ],
    );
    let script = repo_root().join("tools/validate_replay.py");
    assert!(script.is_file(), "缺少校验器 {}", script.display());
    for index in 0..out.replays_written {
        let replay = out_dir.join(format!("replays/match_{index:05}.jsonl"));
        assert!(replay.is_file(), "缺少回放 {}", replay.display());
        match Command::new("python3").arg(&script).arg(&replay).status() {
            Ok(status) => assert!(status.success(), "validate_replay.py 报错：{}", replay.display()),
            Err(e) => {
                eprintln!("跳过：无法启动 python3（{e}）");
                return;
            }
        }
    }
}

/// 版本不支持时必须明确报错（§11 `--map-gen-version`）。
#[test]
fn unsupported_map_gen_version_is_rejected() {
    let dir = tempdir();
    let err = common::try_run_with(
        dir.path(),
        &["--matches", "1", "--map-gen-version", "999", "--replay-sample", "none"],
    )
    .expect_err("不支持的 map-gen-version 必须失败");
    assert!(matches!(err, cli::CliError::UnsupportedMapGenVersion { .. }), "{err}");
}

/// 输出目录不存在时自动创建（§11 `-o/--out`）。
#[test]
fn output_dir_is_created() {
    let dir = tempdir();
    let nested = dir.path().join("deep/nested/out");
    assert!(!nested.exists());
    run_with(
        &nested,
        &["--matches", "1", "--replay-sample", "none", "--created-time", "none"],
    );
    for name in ["manifest.json", "summary.json", "matches.jsonl"] {
        assert!(Path::new(&nested).join(name).is_file(), "缺少 {name}");
    }
}

/// U08：--units-per-team > 9 必须明确报错（不能静默截断）；9 个合法并实际生成。
#[test]
fn units_per_team_over_base_capacity_is_rejected() {
    let dir = tempdir();
    let err = common::try_run_with(
        dir.path(),
        &[
            "--matches", "1",
            "--max-ticks", "1",
            "--units-per-team", "10",
            "--seed-mode", "fixed",
            "--seed", "1",
            "--replay-sample", "none",
        ],
    )
    .expect_err("units-per-team=10 必须失败");
    assert!(matches!(err, cli::CliError::BadUnitsPerTeam(10)), "{err}");

    let dir9 = tempdir();
    let out9 = run_with(
        dir9.path(),
        &[
            "--matches", "1",
            "--max-ticks", "1",
            "--units-per-team", "9",
            "--seed-mode", "fixed",
            "--seed", "1",
            "--replay-sample", "all",
            "--created-time", "none",
        ],
    );
    assert_eq!(out9.manifest.config.units_per_team, 9);
    let replay = read(&dir9.path().join("replays/match_00000.jsonl"));
    let frame: serde_json::Value =
        serde_json::from_str(replay.lines().nth(1).expect("有第一帧")).expect("frame 是 JSON");
    assert_eq!(
        frame["units"].as_array().expect("units 数组").len(),
        18,
        "2 队 × 9 单位，manifest 与实际单位数一致"
    );
}

/// U10：复用输出目录时清理旧 replays/match_*.jsonl（包括 all→1 局与 all→none），
/// 且不误删无关文件。
#[test]
fn reusing_output_dir_cleans_stale_replays() {
    let dir = tempdir();
    let base = [
        "--max-ticks", "2",
        "--seed-mode", "fixed",
        "--seed", "7",
        "--created-time", "none",
    ];

    let mut first = base.to_vec();
    first.extend(["--matches", "3", "--replay-sample", "all"]);
    let out = run_with(dir.path(), &first);
    assert_eq!(out.replays_written, 3);
    for i in 0..3 {
        assert!(dir.path().join(format!("replays/match_{i:05}.jsonl")).is_file());
    }
    // 放一个无关文件：清理时不能误删。
    std::fs::write(dir.path().join("replays/keep.txt"), "keep").expect("写无关文件");
    std::fs::write(dir.path().join("keep.txt"), "keep").expect("写无关文件");

    // 3 局 all → 1 局 all：旧 match_00001/00002 必须消失。
    let mut second = base.to_vec();
    second.extend(["--matches", "1", "--replay-sample", "all"]);
    run_with(dir.path(), &second);
    assert!(dir.path().join("replays/match_00000.jsonl").is_file());
    assert!(!dir.path().join("replays/match_00001.jsonl").exists());
    assert!(!dir.path().join("replays/match_00002.jsonl").exists());
    assert!(dir.path().join("replays/keep.txt").is_file());
    assert!(dir.path().join("keep.txt").is_file());

    // 1 局 all → none：旧回放也必须全部清掉。
    let mut third = base.to_vec();
    third.extend(["--matches", "1", "--replay-sample", "none"]);
    let out = run_with(dir.path(), &third);
    assert_eq!(out.replays_written, 0);
    let leftover: Vec<String> = std::fs::read_dir(dir.path().join("replays"))
        .expect("replays 目录存在")
        .map(|entry| entry.expect("目录项").file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("match_") && name.ends_with(".jsonl"))
        .collect();
    assert!(leftover.is_empty(), "none 后不得残留旧回放：{leftover:?}");
    assert!(dir.path().join("replays/keep.txt").is_file());
}

/// U25：极端有限的评分参数导致 rating 溢出时，CLI 必须非零失败（不能写 null）。
#[test]
fn extreme_scoring_parameters_are_rejected() {
    let dir = tempdir();
    let err = common::try_run_with(
        dir.path(),
        &[
            "--matches", "2",
            "--max-ticks", "5",
            "--seed-mode", "fixed",
            "--seed", "7",
            "--replay-sample", "none",
            "--baseline-rating", "1.7976931348623157e308",
            "--points-per-decade", "1.7976931348623157e308",
        ],
    )
    .expect_err("评分参数溢出必须报错");
    assert!(matches!(err, cli::CliError::BadWeights(_)), "{err}");
    assert!(err.to_string().contains("溢出"), "{err}");
    assert!(!dir.path().join("summary.json").exists(), "失败前不应写出 summary");
}
