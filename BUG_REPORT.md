# 抢旗人（qfr）Bug 报告集（T1–T5）

- 日期：2026-12-18（Asia/Shanghai）
- 仓库：`/root/workspace/qfr`
- 基线提交：`746f29a82849a07786315f0d67e7f594c0ca9ad8`（短 `746f29a`）
- 修复提交（代码/测试/样例）：`af670f7265b64010d2af7c2fb94d7305d36ae6d8`（短 `af670f7`，本地提交，未 push）
- T5 文档与报告提交：`8bb2871338ee9e82737040f1860f49ba1295d18b`（短 `8bb2871`，本地提交，未 push；仅改 Markdown，未改任何源码/测试/配置/samples/脚本）
- U35 源码标记收尾提交：`d0218a4ea3b4f2a8c3bfb1a44c59809e2d8675cb`（短 `d0218a4`，仅注释，本地提交，未 push；两处标记追加 `[已修复]` 并注明 T5 修订 `8bb2871`）
- 范围：T1 代码审查（23 条）与 T2 攻击测试（22 条）→ T3 去重分级为 35 条统一 bug → T4 修复 U01–U34（34 条）→ T5 修复 U35（文档类 1 条）并编写本报告 → fixer 以 `d0218a4` 完成 U35 源码标记收尾。

> 事实依据：`.tmp/qa/T3-summary.md`、`.tmp/qa/T4-fix.md`、修复后的源码/测试/samples，以及 T5 在 2026-12-18 的复核命令结果。T5 未修改业务代码或测试逻辑。

## 1. 摘要统计

| 项目 | 数量/结果 |
|---|---|
| T1 代码审查原始 | 23 条（BUG-REVIEW-001..023，P1=2、P2=14、P3=7） |
| T2 攻击测试原始 | 22 条（BUG-ATTACK-001..022，P1=3、P2=14、P3=5） |
| 原始合计 | 45 条 |
| T3 去重后统一 bug | **35 条**（U01–U35）：P0=0、**P1=4**（U01–U04）、**P2=21**（U05–U25）、**P3=10**（U26–U35） |
| T4 修复 | U01–U34：34 条全部修复并补回归测试 |
| T5 修复 | U35：1 条文档类 bug，已完成文档校对与修订 |
| 遗留未修代码 bug | 0 条（代码类 U01–U34 全部修复） |
| T1/T2 源码标记最终状态 | **47/47 全部带 `[已修复]`**（T4 追加 45 处；U35 的 2 处由 `d0218a4` 追加并注明 T5 修订 `8bb2871`） |

T2 交付说明：attacker 写完全部报告和 22 处 `BUG-ATTACK-*` 注释标记后，子代理因账户配额（ACCOUNT_QUOTA/402）异常结束，未发送收尾消息；规划者已复核报告完整、22 处标记齐全、`git diff` 全为纯注释新增，确认 T2 交付完整。T1/T2 共 47 处源码标记：T4 为 U01–U34 对应的 45 处追加 `[已修复]`；U35 对应的 `BUG-REVIEW-023` 与 `BUG-ATTACK-022` 由 fixer 在 `d0218a4` 追加 `[已修复]` 并注明 T5 文档修订提交 `8bb2871`，最终 47/47 全部带 `[已修复]`。

## 2. 严重级别、角色与流程

| 级别 | 定义 |
|---|---|
| P0 | 致命：崩溃/数据损坏/安全/不可复现 |
| P1 | 严重：功能/规则/契约错误 |
| P2 | 一般：边界/健壮性/测试缺口 |
| P3 | 轻微：有实际影响的文档或风格 |

- **reviewer（T1）**：只读代码审查，发现问题只在源码插入注释标记并写报告，不修 bug、不改测试/文档。
- **attacker（T2）**：攻击/异常/边界测试，同样只标记不修复，不处理逻辑/测试/文档。
- **lead（T0/T3/T6）**：规划、汇总去重分级、裁定统一口径、交接与最终汇报。
- **fixer（T4）**：只修 U01–U34，统一修改业务代码/测试/样例并完成回归；不改 `.md` 文档。
- **scribe（T5）**：独立校对修订文档（U35）并编写本报告；不改业务代码/测试。

## 3. 统一 bug 总表（U01–U35）

位置列使用 T1/T2 报告（加标记前 HEAD 746f29a）的行号；T4 已按修复后的源码实际位置更新标记。

| 统一ID | 原 ID | 级别 | 位置 | 状态 |
|---|---|---|---|---|
| U01 | R001, A001 | P1 | crates/sim/src/state.rs:357 | 已修复（T4） |
| U02 | R002 | P1 | crates/sim/src/engine.rs:359 | 已修复（T4） |
| U03 | A002 | P1 | crates/sim/src/engine.rs:194 | 已修复（T4） |
| U04 | R011, A003 | P1 | webui/js/parser.js:329 | 已修复（T4） |
| U05 | R003 | P2 | crates/sim/src/engine.rs:244 | 已修复（T4） |
| U06 | R004 | P2 | crates/sim/src/flag.rs:276 | 已修复（T4） |
| U07 | R005 | P2 | crates/mapgen/src/lib.rs:432 | 已修复（T4） |
| U08 | R006, A010 | P2 | crates/sim/src/state.rs:164；crates/cli/src/runner.rs:198 | 已修复（T4） |
| U09 | R007 | P2 | crates/sim/src/engine.rs:175 | 已修复（T4） |
| U10 | R008, A005 | P2 | crates/cli/src/runner.rs:419 | 已修复（T4） |
| U11 | R009 | P2 | webui/js/main.js:280 | 已修复（T4） |
| U12 | R010, A021 | P2 | webui/js/controls.js:198 | 已修复（T4） |
| U13 | R012, A008 | P2 | webui/js/core.js:107 | 已修复（T4） |
| U14 | A006 | P2 | webui/js/log.js:181 | 已修复（T4） |
| U15 | A007 | P2 | webui/js/render.js:465 | 已修复（T4） |
| U16 | R013, A004 | P2 | tools/analyze_ai.py:255 | 已修复（T4） |
| U17 | R014, A016 | P2 | tools/analyze_ai.py:77 | 已修复（T4） |
| U18 | R014, A017 | P2 | tools/analyze_carrier.py:38 | 已修复（T4） |
| U19 | A015 | P2 | tools/analyze_ai.py:292 | 已修复（T4） |
| U20 | R015 | P2 | tools/make_demo_replay.py:359 | 已修复（T4） |
| U21 | A011 | P2 | tools/validate_replay.py:172 | 已修复（T4） |
| U22 | R016, A012 | P2 | tools/validate_replay.py:285,335 | 已修复（T4） |
| U23 | A013 | P2 | tools/validate_replay.py:224 | 已修复（T4） |
| U24 | A014 | P2 | tools/check_versions.py:117 | 已修复（T4） |
| U25 | A009 | P2 | crates/scoring/src/rating.rs:96 | 已修复（T4） |
| U26 | R017 | P3 | tools/check_versions.py:118 | 已修复（T4） |
| U27 | A018 | P3 | tools/check_versions.py:69 | 已修复（T4） |
| U28 | A019 | P3 | tools/check_versions.py:106 | 已修复（T4） |
| U29 | A020 | P3 | crates/cli/src/seed.rs:207 | 已修复（T4） |
| U30 | R018 | P3 | webui/js/render.js:220 | 已修复（T4） |
| U31 | R019 | P3 | crates/ai/src/raider.rs:685；vanguard.rs:798 | 已修复（T4） |
| U32 | R020 | P3 | crates/mapgen/src/rng.rs:143 | 已修复（仅注释，T4） |
| U33 | R021 | P3 | crates/protocol/src/types.rs:35；result.rs:31 | 已修复（仅注释，T4） |
| U34 | R022 | P3 | tools/bench_ai.py:24 | 已修复（T4） |
| U35 | R023, A022 | P3 | docs/internal-api.md:99,406；docs/rules.md:59 等 | 已修复（文档，T5） |

## 4. 逐条详述

### P1（4 条：U01–U04）

### U01（原 R001 / A001）· P1 · 击杀统计漏记自炸/友伤
- **位置**：`crates/sim/src/state.rs:357`。
- **问题**：`kill_unit` 只在 `killer_team != team` 时加击杀，自炸/友伤不记击杀，违反 `docs/rules.md` §2「炸弹击杀记给放炸弹的队伍，包括自炸/友伤」及 §4。
- **复现/证据**：T1 实测自炸局 deaths 23 而 `kills=[0,0]`；T2 30 局 random vs random 统计 1054 次同队炸弹致死，`end.kills` 全为 0，期望按 `by` 所属队加 1054。
- **修复（T4）**：所有 `by = Some(killer)` 的 HP 致死都给致死者所属队伍加 `kills`（含自炸/友伤）；`by = None`（虚空/环境）不计；同步 state/result/combat 注释。改动 `crates/sim/src/state.rs`、`combat.rs`、`crates/protocol/src/result.rs`。
- **测试/验证**：`crates/sim/src/tests.rs::kill_credit_counts_self_and_friendly_fire_but_not_void`、`bomb_self_and_friendly_fire_deaths_credit_owner_team`；`cargo test --workspace` 通过。
- **状态**：已修复（af670f7）。

### U02（原 R002）· P1 · 复活倒计时少 1 tick
- **位置**：`crates/sim/src/engine.rs:359`。
- **问题**：死亡当 tick 第 5 阶段就递减刚进入的倒计时，`respawn_ticks = 10` 实际间隔 9 tick 复活，违反 §2/§14-11「死亡后 10 tick 复活」。
- **复现/证据**：T1 回放 unit2 tick 4 死亡、tick 13 复活（间隔 9），unit3 tick 5→14、unit1 tick 16→25；旧单测直接连调 10 次 `resolve_respawns` 未计入死亡当 tick。
- **修复（T4）**：`Unit` 增加 `died_tick`；`resolve_respawns` 对 `died_tick == current_tick` 的单位跳过本轮递减，保持死亡时 `respawn_timer = respawn_ticks`，死亡 tick 到复活 tick 间隔恰为 10；保留阵营满员延后行为。
- **测试/验证**：`dead_unit_respawns_on_tenth_tick_in_own_base`（按 tick 断死 tick 1→复活 tick 11）、`respawn_is_delayed_while_own_base_is_full` 及既有复活位置测试通过。
- **状态**：已修复（af670f7）。

### U03（原 A002）· P1 · AI 可越权代控敌方单位
- **位置**：`crates/sim/src/engine.rs:194`。
- **问题**：收集 `TeamActions` 时未校验 `command.unit` 属于当前决策队伍，TeamAi 可提交敌方单位指令。
- **复现/证据**：T2 临时 Rust harness 令 0 队提交 1 队 unit 4 的 `Move(Down)`，unit4 从 (21,21) 移到 (21,22) 并产生 `unit_moved`，`illegal_action=0`。
- **修复（T4）**：收集指令时校验单位归属；非本队单位指令拒绝并记 `illegal_action`，不进入结算。
- **测试/验证**：`team_ai_cannot_command_enemy_units`（伪造越权 TeamAi）；正常 AI 行为/确定性既有测试全绿。
- **状态**：已修复（af670f7）。

### U04（原 R011 / A003）· P1 · WebUI 地图尺寸无上限导致资源耗尽
- **位置**：`webui/js/parser.js:329`。
- **问题**：`normalizeInit` 只对 `<=0` 回退 15，未校验 width/height 为整数及上限，恶意回放可让页面卡死/耗尽内存。
- **复现/证据**：T2 构造 `width=100000,height=100000,terrain=[]` 在 0.5s 内被 KILL（exit 137）；`width=2.5` 被接受并生成非整数地图尺寸。
- **修复（T4）**：新增常量 `QFR.MAX_MAP_DIM = 65535`、`QFR.MAX_MAP_CELLS = 1 << 22`（`webui/js/core.js`）；`normalizeInit` 校验正整数值域与总格数上限，非法/超限回退 15×15 并产生地图尺寸告警（`webui/js/parser.js`）。
- **测试/验证**：`node webui/tests/node_tests.js` 的 U04 段（1e5×1e5、2.5、0、负数、字符串、超格数）全部通过。
- **状态**：已修复（af670f7）。

### P2（21 条：U05–U25）

### U05（原 R003）· P2 · `all_dead_loses` 未纳入胜负判定
- **位置**：`crates/sim/src/engine.rs:244`。
- **问题**：`all_dead_loses` 只在 `should_finish` 中提前结束，`decide_winner` 仍按分数/击杀判胜，全灭队仍可能获胜。
- **修复（T4）**：`decide_winner` 支持存活掩码；启用 `all_dead_loses` 时排除全灭队，剩余队按胜条件判定，全部全灭为平局；默认关闭行为不变；`should_finish` 在存活队伍数 ≤1 时结束。
- **测试/验证**：`winner_rules_cover_ties_and_kill_tiebreak`（新增掩码断言）、`engine::tests::all_dead_loses_rule_excludes_eliminated_teams`。
- **状态**：已修复（T4）。

### U06（原 R004）· P2 · 携带中的旗仍占用旧格
- **位置**：`crates/sim/src/flag.rs:276`。
- **问题**：内部 `Flag.pos` 在拾取后不更新，`is_free_for_flag` 把被携带的旗算作占据旧格，错误排除刷旗/掉旗候选。
- **修复（T4）**：拾取/移动时同步内部 `Flag.pos` 与携带者坐标；`flag_at` 只认地面旗；`is_free_for_flag` 不把被携带的旗算作占据旧格。改动 `state.rs`、`flag.rs`、`conflict.rs`。
- **测试/验证**：`carried_flag_old_cell_is_available_for_new_flags`、`carried_flag_view_coordinates_follow_carrier`。
- **状态**：已修复（T4）。

### U07（原 R005）· P2 · 小地图中心被阵营占满导致无合法刷旗格
- **位置**：`crates/mapgen/src/lib.rs:432`。
- **问题**：`ensure_center_walkable` 把 `TeamBase` 当作可站中心格，8×8、3 队、`wall_density_percent=100` 可生成无任何合法刷旗格的整局无旗地图。
- **复现/证据**：T1 临时探针生成该规格成功，中心区 39 格中 `is_walkable && in_any_base.is_none()` 为 0。
- **修复（T4）**：中心/刷旗可行格只认可走且不属于任何阵营的格；中心区无非阵营可行格时返回新增 `MapGenError::CenterUnplayable`；该规格现在会挖出合法中心格；修正把虚空/阵营当可站的脆弱测试断言。
- **测试/验证**：`tiny_full_wall_map_still_has_a_legal_flag_cell`、`center_region_without_any_non_base_cell_is_rejected`、`bases_are_intact_and_center_is_not_all_wall`。
- **状态**：已修复（T4）。

### U08（原 R006 / A010）· P2 · `units_per_team > 9` 静默截断
- **位置**：`crates/sim/src/state.rs:164`、`crates/cli/src/runner.rs:198`。
- **问题**：超过 3×3 阵营容量的单位被循环 break 静默丢弃，CLI 只警告规则未调参；manifest 写 10 而每队实际 9 个单位。
- **复现/证据**：T2 运行 `--units-per-team 10` 退出 0，manifest `units_per_team=10`，回放每队仅 9（共 18）单位。
- **修复（T4）**：CLI 拒绝 0 或 >9 并给出范围错误；`Sim::new`/`GameState::new` 返回新增 `SimError::BadUnitsPerTeam { got, max }`，不再静默截断；边界 9 仍合法；`GameState::new` 内部签名改为 `Result<Self, SimError>`。
- **测试/验证**：`units_per_team_over_base_capacity_is_rejected`（sim 与 cli smoke 各一）、`args_validation_rejects_bad_combinations`。
- **状态**：已修复（T4）。

### U09（原 R007）· P2 · init 与 end 的 AI 名不一致
- **位置**：`crates/sim/src/engine.rs:175`。
- **问题**：`config.ai_names` 为空时 init 回退 `ai.name()`，而 `outcome().ai_names` 直接用空配置，两端不一致。
- **修复（T4）**：新增 `resolve_ai_names` 统一 config 优先、实例自报名兜底；init 与 outcome/end 共用同一来源与长度。
- **测试/验证**：`init_and_end_report_ai_names_from_config`（空串与空 Vec 两端断言）。
- **状态**：已修复（T4）。

### U10（原 R008 / A005）· P2 · 复用输出目录残留旧回放
- **位置**：`crates/cli/src/runner.rs:419`。
- **问题**：复用 `--out` 不清理旧 `replays/match_*.jsonl`，`--replay-sample none` 更提前返回，旧回放与新 manifest/matches 混放。
- **复现/证据**：T1 先 3 局再 1 局仍留 3 个回放；T2 先 all 2 局再 none 1 局仍留 2 个旧回放。
- **修复（T4）**：写盘前统一 `clear_stale_replays` 清理本目录 `replays/match_*.jsonl`（含 none/0 分支），保留无关文件；清理失败结构化报错。
- **测试/验证**：`crates/cli/tests/smoke.rs::reusing_output_dir_cleans_stale_replays`（all 3→all 1、all→none、keep.txt 保留）。
- **状态**：已修复（T4）。

### U11（原 R009）· P2 · WebUI 错误横幅与 `__QFR_ERROR__` 状态不同步
- **位置**：`webui/js/main.js:280`。
- **问题**：成功加载不清旧 errorBanner/`__QFR_ERROR__`；fatal 不设置 `__QFR_ERROR__`，违反 webui-spec §7。
- **修复（T4）**：成功加载清除 `__QFR_ERROR__`、由 loaded 事件重同步并隐藏 errorBanner；fatal 解析失败设置 `__QFR_ERROR__` 并显示横幅；`__QFR_STATUS__.error` 反映 `loadError`。
- **测试/验证**：`node webui/tests/node_tests.js` U11 段（成功→failLoad→成功→fatal→再次成功）。
- **状态**：已修复（T4）。

### U12（原 R010 / A021）· P2 · 键盘快捷键劫持表单控件
- **位置**：`webui/js/controls.js:198`。
- **问题**：`onKeyDown` 只跳过 `input[type=text]`，number/range/radio 等聚焦时方向键/空格仍被播放控制拦截。
- **修复（T4）**：跳过所有 `input`（任意 type）、`select`、`textarea` 与 `contenteditable` 元素；保留 Enter/change 逻辑及 Ctrl/Meta/Alt 豁免。
- **测试/验证**：`node webui/tests/node_tests.js` U12 段。
- **状态**：已修复（T4）。

### U13（原 R012 / A008）· P2 · 畸形 URL query 中断启动
- **位置**：`webui/js/core.js:107`。
- **问题**：`QFR.query` 对 key 的 `decodeURIComponent` 未捕获异常，畸形百分号编码在 boot 时抛 URIError。
- **复现/证据**：T2 设置 `location.search='?%E0%A4%A=1'` 调 `QFR.query('replay')` 抛 URIError。
- **修复（T4）**：key/value 解码都 try/catch；畸形 key 按原始串继续匹配，不中断 boot。
- **测试/验证**：`node webui/tests/node_tests.js` U13 段（`?%E0%A4%A=1&replay=...`）。
- **状态**：已修复（T4）。

### U14（原 A006）· P2 · 未知事件类型命中 Object 原型链
- **位置**：`webui/js/log.js:181`。
- **问题**：`EVENT_RENDERERS[type]` 走原型链，`hasOwnProperty`/`toString`/`valueOf`/`constructor`/`__proto__` 等 type 抛错或错显，违反未知事件原样显示。
- **修复（T4）**：用 `hasOwnProperty` 判定并校验是函数；原型键按未知事件安全回退显示原类型名与摘要。
- **测试/验证**：`node webui/tests/node_tests.js` U14 段。
- **状态**：已修复（T4）。

### U15（原 A007）· P2 · `bomb_exploded.radius` 无界导致渲染卡死
- **位置**：`webui/js/render.js:465`。
- **问题**：事件高亮按事件自带 radius 无界生成格子，畸形 `radius=1e9` 可卡死浏览器。
- **复现/证据**：T2 构造该事件用 mock canvas 渲染，0.5s 被 KILL（exit 137）。
- **修复（T4）**：半径取整、非负并按地图最大边长裁剪，逐方向遇边界停止。
- **测试/验证**：`node webui/tests/node_tests.js` U15 段（`radius=1e9`）。
- **状态**：已修复（T4）。

### U16（原 R013 / A004）· P2 · 同名 AI 多槽统计口径错误
- **位置**：`tools/analyze_ai.py:255`。
- **问题**：用 `team_names.index(name)` 取分并按名字判胜负，同局被重复计入胜场/均分只取第一槽。
- **复现/证据**：T1 两队同名样例输出 appearances=2、wins=2、win_rate=1.0、avg_score=1.0（应为 1/0.5/1.5）；T2 12 局同名汇总 wins=20 而 summary 为 10。
- **修复（T4）**：按当前槽位 `index` 取分、比较 winner，与 summary 口径一致。
- **测试/验证**：`tools/tests/test_tools.py::AnalyzeAiTests::test_duplicate_ai_name_is_scored_per_slot`。
- **状态**：已修复（T4）。

### U17（原 R014 / A016）· P2 · `analyze_ai` 遇合法非对象 JSON 行崩溃
- **位置**：`tools/analyze_ai.py:77`。
- **问题**：只捕获 `JSONDecodeError`，`[1,2,3]`/null 等非对象行让 `row.get` 抛 AttributeError。
- **修复（T4）**：`load_replay` 检查 JSON 行是 dict，非对象计入 `bad_lines` 并跳过。
- **测试/验证**：`AnalyzeAiTests::test_non_object_json_lines_are_counted_bad_not_crash`。
- **状态**：已修复（T4）。

### U18（原 R014 / A017）· P2 · `analyze_carrier` 非对象行与未知归属崩溃
- **位置**：`tools/analyze_carrier.py:38`。
- **问题**：非对象 JSON 行崩溃；`flag_picked` 未知单位生成 `None` 归属键，后续排序/格式化 TypeError。
- **修复（T4）**：跳过非对象行和非法帧元素；未知归属用 `unknown`/`teamN` 稳定字符串键，避免 None 参与排序/格式化。
- **测试/验证**：`AnalyzeCarrierTests::test_non_object_line_and_unknown_unit_attribution`。
- **状态**：已修复（T4）。

### U19（原 A015）· P2 · `analyze_ai` 0 份回放 KeyError
- **位置**：`tools/analyze_ai.py:292`。
- **问题**：输出目录没有回放时 totals 为空 Counter，打印 `format(**totals)` 抛 `KeyError: 'moves'`。
- **修复（T4）**：totals 初始化全部指标键为 0（`TOTAL_KEYS`），0 份回放正常输出且 JSON totals 全量键存在。
- **测试/验证**：`AnalyzeAiTests::test_zero_replays_totals_are_initialized`。
- **状态**：已修复（T4）。

### U20（原 R015）· P2 · 样例生成器炸弹击杀 `by` 写成炸弹 ID
- **位置**：`tools/make_demo_replay.py:359`。
- **问题**：炸弹击杀把 `unit_died.by` 写成炸弹 ID 而非放置者 unit，`kill()` 还错记击杀队。
- **复现/证据**：旧 `samples/demo_2p.jsonl` 中 bomb=3（放置者 unit4）后的 `unit_died unit=4 by=3`；T1/T2 均确认。
- **修复（T4）**：炸弹记录 owner unit id，死亡事件 `by` 传 owner，kills 按 rules §2 记给 owner 队伍；重新生成 4 个 samples，保留 malformed/version_mismatch 的故意坏数据性质。
- **测试/验证**：`MakeDemoReplayTests::test_samples_regenerated_and_bomb_kills_use_owner_unit`；合法样例校验 0 error。
- **状态**：已修复（T4）。

### U21（原 A011）· P2 · `validate_replay.py` 遇畸形输入 traceback
- **位置**：`tools/validate_replay.py:172`。
- **问题**：非法 UTF-8、超长整数、不可哈希字段（如 `flag.carrier=[]`）抛未捕获异常而非收集错误。
- **复现/证据**：T2 fixtures 分别抛 UnicodeDecodeError、ValueError（4300 位整数）、TypeError（unhashable list），退出 1 且非报告格式。
- **修复（T4）**：捕获解码/JSON/递归/数值异常并转成规范 ERROR 条目，字段先做类型校验再作 dict key，继续检查后续内容。
- **测试/验证**：`ValidateReplayTests::test_invalid_utf8_and_huge_int_do_not_traceback`、`test_map_version_mismatch_and_bad_types_are_reported`。
- **状态**：已修复（T4）。

### U22（原 R016 / A012）· P2 · 校验器漏查字段类型与 map 版本一致性
- **位置**：`tools/validate_replay.py:285,335`。
- **问题**：多个必填字段只查存在不查类型/范围；未校验 `init.map.map_gen_version` 与顶层一致。
- **复现/证据**：T1/T2 构造 map_gen=9、hp/carrying_flag/attacked_this_turn 为字符串、team_id 为数组等样本仍返回 0 error。
- **修复（T4）**：按 replay-format 校验 init/map/teams/frame 的 units/flags/bombs/events/end 必填字段类型与范围；校验 `init.map.map_gen_version` 与顶层一致、`end.map_gen_version` 与 init 一致。
- **测试/验证**：`ValidateReplayTests::test_map_version_mismatch_and_bad_types_are_reported`、`test_valid_minimal_and_samples_pass`。
- **状态**：已修复（T4）。

### U23（原 A013）· P2 · `init.seed` 可选却被校验器误报必填
- **位置**：`tools/validate_replay.py:224`。
- **问题**：文档 §3 标 `seed` 可选（缺失回退 0），校验器却把缺失报 ERROR。
- **修复（T4）**：从必填列表移除 `seed`；存在时仍校验 u64 类型与范围。
- **测试/验证**：`ValidateReplayTests::test_missing_optional_seed_is_accepted`（缺 seed 0 error）。
- **状态**：已修复（T4）。

### U24（原 A014）· P2 · `check_versions.py` 遇非对象 JSON 崩溃
- **位置**：`tools/check_versions.py:117`。
- **问题**：回放首行或 matches 行为合法非对象 JSON（null/[]）时 `.get` 抛 AttributeError。
- **修复（T4）**：json.loads 后检查 dict，非对象记入 problems 不崩溃；同时捕获 ValueError。
- **测试/验证**：`CheckVersionsTests::test_null_json_objects_do_not_traceback`。
- **状态**：已修复（T4）。

### U25（原 A009）· P2 · 极端评分参数导致 rating 溢出为 inf/null
- **位置**：`crates/scoring/src/rating.rs:96`。
- **问题**：CLI 只检查参数有限，乘积仍可能溢出为 ±inf；serde_json 把非有限浮点写成 `null`，破坏 summary 契约。
- **复现/证据**：T2 以 `baseline-rating`/`points-per-decade = 1.7976931348623157e308` 运行退出 0，CLI 打印 `inf`，summary rating 为 `null`。
- **修复（T4）**：新增 `ScoringConfig::validate` 校验权重/先验/端点及 rating 最坏情况有限性；CLI 运行前拒绝并返回 `评分参数非法：...`、非零退出；`compute_rating` 对绕过校验的极端参数做有限钳制，始终返回有限值。
- **测试/验证**：`rating.rs::extreme_finite_config_never_produces_non_finite_rating`、`crates/cli/src/runner.rs::scoring_config_overrides_and_rejects_bad_weights`、`crates/cli/tests/smoke.rs::extreme_scoring_parameters_are_rejected`；CLI 实测退出 1。
- **状态**：已修复（T4）。

### P3（10 条：U26–U35）

### U26（原 R017）· P3 · `check_versions.py` 不校验 `init.map.map_gen_version`
- **位置**：`tools/check_versions.py:118`。
- **问题**：只校验 init 顶层三件套，忽略 map 内冗余版本与顶层的一致性。
- **修复（T4）**：把 `init.map.map_gen_version` 纳入与 manifest 的一致性检查（类型+数值）。
- **测试/验证**：`CheckVersionsTests::test_init_map_version_consistency`。
- **状态**：已修复（T4）。

### U27（原 A018）· P3 · 布尔版本号被当作正整数通过
- **位置**：`tools/check_versions.py:69`。
- **问题**：Python `isinstance(True, int)` 为真，`engine_version=true` 被当正整数通过。
- **修复（T4）**：排除 bool，要求 1..=u32::MAX 的整数，覆盖 manifest/summary/init/nested versions/matches/map。
- **测试/验证**：`CheckVersionsTests::test_bool_and_range_versions_are_rejected`。
- **状态**：已修复（T4）。

### U28（原 A019）· P3 · `--replay-sample none` 被版本检查误判不一致
- **位置**：`tools/check_versions.py:106`。
- **问题**：合法 `none/0` 产出没有回放文件，脚本一律判不一致退出 1。
- **修复（T4）**：读取 `manifest.config.replay_sample`，`none`/`0` 无回放时说明并按策略视为可接受；all/缺省无回放仍报不一致。
- **测试/验证**：`CheckVersionsTests::test_valid_and_missing_replays_policy`；CLI `--replay-sample none` 后 check_versions 实测退出 0。
- **状态**：已修复（T4）。

### U29（原 A020）· P3 · manifest 记录未生效的种子字段
- **位置**：`crates/cli/src/seed.rs:207`。
- **问题**：per-match 下 `--seed 123` 被忽略但 manifest/seed_plan 仍写 `fixed_seed=123`；fixed 下 `--base-seed` 同理，误导复现。
- **修复（T4）**：按模式只保留生效种子：顶层未使用字段省略，`seed_plan` 对应字段为 null；warnings 仍记录忽略提示。
- **测试/验证**：`crates/cli/tests/seed_modes.rs::fixed_mode_ignores_base_seed_metadata`、`seed_is_ignored_outside_fixed_mode_with_a_warning` 及 seed.rs 单测。
- **状态**：已修复（T4）。

### U30（原 R018）· P3 · 偶数尺寸地图中心偏移半格
- **位置**：`webui/js/render.js:220`。
- **问题**：中心按 `(width-1)/2`，与引擎 `width/2` 向下取整差半格（20×20 实际中心 10，UI 画 9.5）。
- **修复（T4）**：改为 `Math.floor(width / 2)` / `Math.floor(height / 2)`。
- **测试/验证**：`node webui/tests/node_tests.js` U30 段（20×20 地图圆心断言）。
- **状态**：已修复（T4）。

### U31（原 R019）· P3 · AI 炸弹危险格写死半径 2 与引信阈值
- **位置**：`crates/ai/src/raider.rs:685`、`vanguard.rs:798`。
- **问题**：`bomb_cells` 写死半径 2、引信阈值 ≤2，不读 `BombView.radius`，规则参数变更时危险格预测失真。
- **修复（T4）**：raider/vanguard 的 `bomb_cells` 改用 `BombView.radius`，去掉写死引信阈值（默认 fuse=2 下行为等价，未来 fuse 变化会保守纳入全部可见炸弹）。
- **测试/验证**：`bomb_cells_uses_bomb_view_radius_and_does_not_hardcode_fuse`（raider/vanguard）+ 既有 AI 整局/可复现测试全绿。
- **状态**：已修复（T4）。

### U32（原 R020）· P3 · `Rng::shuffle` 注释与实现不符
- **位置**：`crates/mapgen/src/rng.rs:143`。
- **问题**：注释称用于同 tick 多枚炸弹结算排序，实际 `bomb.rs` 按 bombs 放置顺序结算，shuffle 全仓未调用。
- **修复（T4，仅注释）**：修正文档说明实际结算顺序，保留冻结公共 API `Rng::shuffle` 与函数行为，不改结算顺序。
- **测试/验证**：既有 `rng::tests::shuffle_is_a_permutation_and_deterministic` 及全量 `cargo test --workspace` 通过（无逻辑变化）。
- **状态**：已修复（T4，仅注释）。

### U33（原 R021）· P3 · 协议注释与 rules_version=2 口径不一致
- **位置**：`crates/protocol/src/types.rs:35`、`result.rs:31`。
- **问题**：虚空注释仍写「不可通行」，击杀注释仍写只统计敌方击杀，与现行规则矛盾。
- **修复（T4，仅注释）**：更新 Void 常量/地形注释为 rules_version 2「可进入但踏入即死」；kills 注释改为含自炸/友伤、`by = None` 不计；同步 result/conflict/combat/引擎相关注释。
- **测试/验证**：无逻辑变化；`cargo test --workspace` 全量通过。
- **状态**：已修复（T4，仅注释）。

### U34（原 R022）· P3 · `bench_ai.py` 用法示例含不存在的 `--teams`
- **位置**：`tools/bench_ai.py:24`。
- **问题**：docstring 示例带 `--teams 2/3`，argparse 未定义该参数，照文档执行报 unrecognized arguments。
- **修复（T4）**：删除 docstring 示例中未定义的 `--teams`（队伍数由 AI 名字个数推导）。
- **测试/验证**：`BenchAiDocTests::test_docstring_examples_have_no_undefined_teams_flag`；2 队与 3 队示例实跑 `--matches 1` 均退出 0。
- **状态**：已修复（T4）。

### U35（原 R023 / A022）· P3 · 文档与实现/契约漂移（T5 文档修复）
- **位置**：`docs/internal-api.md:99,406`、`webui/README.md:56,73,128,172`、`docs/rules.md:59`、`docs/replay-format.md:260`、`docs/scoring.md`、`docs/webui-spec.md`、`README.md`、`AGENTS.md` 等。
- **问题**：版本号与章节引用过时（rules 版本仍写 1、CLI 契约指向错误章节）；WebUI 把三个版本都写成 1，并把 malformed 说成缺 init/第 1 行截断；rules §2「攻击后可继续移动」与 §9 顺序矛盾、§11 缺 `--created-time`/`--quiet` 等参数；replay-format §8 声称最小示例可通过校验器但实际被拒；评分/种子/旧的输出目录行为与修复后不一致。
- **修复（T5）**：仅修改 Markdown 文档，具体修订：
  - `docs/internal-api.md`：`RULES_VERSION` 改 2；CLI 契约引用改为 §11；补充 `MapGenError::CenterUnplayable`、`SimError::BadUnitsPerTeam`；写明 `Sim::new` 冻结签名未变、内部 `GameState::new` 返回类型改为 `Result<Self, SimError>`；补充 `ScoringConfig::validate` 及评分有限性说明。
  - `docs/rules.md`：§1 明确中心须有合法刷旗格否则 `CenterUnplayable`；§2 复活计时写明死亡当 tick 不递减、死亡 tick→复活 tick 间隔 10，并统一动作顺序（同 tick 移动→攻击→炸弹→拾旗，攻击后不能回头移动、可跨 tick 继续移动）；§8 精确化 `all_dead_loses`（全灭队排除、剩余按胜条件、全部全灭平局）；§9 补充越权指令拒绝与死亡当 tick 不递减、结束条件；§10/§12 种子元数据（未生效字段省略/`seed_plan` 为 null）；§11 补齐 `--created-time`、`--quiet`、`--units-per-team 1..=9`、`--replay-sample none/0`、复用 `--out` 清理旧 `replays/match_*.jsonl`、评分参数溢出校验；§12 同步；§14 更新复活断言并补充本轮关键回归测试名（自炸/友伤、越权 AI、旧回放清理等）。
  - `docs/replay-format.md`：修正 §3 示例说明（5×5 非合法可玩示例）；更新 samples 说明（demo 合法、malformed 首行合法 init 坏行在后、version_mismatch 故意版本不匹配）；§7 补充 `init.seed` 可选、字段类型/范围校验、`init.map.map_gen_version` 与顶层及 `end.map_gen_version` 与 init 一致性；§8 换成经 `tools/validate_replay.py` 实际验证为 0 error / 0 warning 的 8×8 最小示例。
  - `docs/scoring.md`：新增 §2.1 配置校验与有限性保证（权重/先验/端点、最坏情况 rating 溢出拒绝、`compute_rating` 有限兜底、JSON 不写 null）。
  - `docs/webui-spec.md` 与 `webui/README.md`：版本改 engine 1 / rules 2 / map_gen 1；按实际 `samples/malformed.jsonl`（首行合法 init）修正描述与旧自测记录；补充地图尺寸 1..65535/总格数 ≤1<<22 上限回退 15×15 与常量 `QFR.MAX_MAP_DIM`/`MAX_MAP_CELLS`、`__QFR_ERROR__`/errorBanner 行为、键盘表单豁免、未知事件原型键、`bomb_exploded` 半径裁剪、偶数尺寸中心 floor、`node webui/tests/node_tests.js` 测试命令及无 chromium 说明；修正 webui README 目录/§9 限制描述。
  - `README.md` 与 `AGENTS.md`：补充 Python unittest、WebUI Node 测试命令与第 5 关需 chromium（无浏览器先跑 1–4 关）说明；目录结构补充 `tools/tests/`、`webui/tests/`、`BUG_REPORT.md`；修正 samples 坏数据说明。
- **测试/验证**：T5 只改 Markdown；grep 已清除旧版本常量、旧版本一致性说法、CLI 错误章节引用等过时表述；§8 示例用校验器实测 0 error / 0 warning；git diff 仅 Markdown；Python 14、Node、Rust 184 测试及验收 1–4 关复核通过。
- **状态**：已修复（T5 文档提交 `8bb2871`）；源码内两处标记已由 `d0218a4` 追加 `[已修复]` 并注明 T5 修订，最终 47/47 全部带 `[已修复]`。

## 5. 回归与验收证据

以下命令在仓库根 `/root/workspace/qfr` 执行；Rust 需 `export PATH=/root/.cargo/bin:$PATH` 并使用 `./scripts/cargo`。

| 验证项 | 命令 | 结果 |
|---|---|---|
| Rust 全量 | `./scripts/cargo test --workspace` | **184 passed / 0 failed**（ai 49、cli unit 31、cli reproducibility 2、seed_modes 7、smoke 8、mapgen 15、protocol 14、scoring 18、sim unit 40；doc-test 0）；T4 与 T5 复核均通过 |
| Python 工具 | `python3 -m unittest discover -s tools/tests -p 'test_*.py' -v` | **14 tests OK**（T4 与 T5 复核均通过） |
| WebUI Node | `node webui/tests/node_tests.js` | 全部断言通过（U04/U11/U12/U13/U14/U15/U30；无浏览器 DOM/Canvas 桩） |
| 验收 1–4 关 | 对 1/2/3/4 分别执行 `ARTIFACT_DIR=<dir> tools/acceptance.sh <stage>` | 第 1–4 关全部 OK；T4 用 `.tmp/qa/fix/accept`，T5 用 `.tmp/qa/scribe/accept` 复核通过 |
| 验收第 5 关 | `ARTIFACT_DIR=.tmp/qa/scribe/accept tools/acceptance.sh 5` | **未执行成功（非代码失败）**：环境未安装 chromium/google-chrome，`shot.js` 报「找不到 chromium/google-chrome」，退出 1 |
| samples 校验 | `python3 tools/validate_replay.py --quiet --expect-engine 1 --expect-rules 2 --expect-map-gen 1 samples/demo_2p.jsonl samples/demo_3p.jsonl` | 2 文件 0 error / 0 warning，退出 0 |
| 坏样例反证 | 同上校验 `samples/version_mismatch.jsonl`、`samples/malformed.jsonl` | 均判失败（version_mismatch 2 errors；malformed 8 errors / 2 warnings），退出 1 |
| 文档示例 | 校验 `docs/replay-format.md` §8 的 8×8 最小示例 | 0 error / 0 warning，退出 0 |

- **samples 重新生成**：T4 用 `tools/make_demo_replay.py` 重新生成 `samples/`，修复 U20 的炸弹击杀 `by` 归属并保持 malformed/version_mismatch 的故意坏数据性质；`demo_2p/demo_3p` 为合法样例，malformed/version_mismatch 为故意反例。
- **版本与契约**：本次未升版本号（仍为 engine 1 / rules 2 / map_gen 1），未改回放 JSON 字段/事件标签；Rust release 构建成功（T4 日志）。
- **提交与产物**：三笔本地提交均**未 push**：`af670f7`（代码修复+测试+样例，39 文件）、`8bb2871`（T5 文档+本报告，仅 Markdown，9 文件）、`d0218a4`（U35 两处源码标记收尾，仅注释，2 文件）。`.tmp/`、`out/`、`target/` 产物未纳入提交；历史 `out/` 评测未触碰。
- **T5 复核日志**：`.tmp/qa/scribe/accept/logs/stage_{1,2,3,4}.log`（验收复核）及 `.tmp/qa/scribe/minimal.jsonl`（§8 示例验证用临时文件）。

## 6. 遗留风险与已知限制

1. **无 chromium**：验收第 5 关的 Web UI 无头截图/CDP 断言、真实浏览器点击/键盘/布局未在本环境执行；WebUI 仅通过 Node 模块/最小 DOM+Canvas 桩测试验证。需在有 chromium 的环境补跑 `tools/acceptance.sh 5`（并重核 `samples/` 重新生成后的截图/自测记录）。
2. **验证器变严**：`validate_replay.py` 现在强制校验必填字段类型/范围、`init.seed` 可选语义、`init.map.map_gen_version` 与顶层一致、`end.map_gen_version` 与 init 一致等；仓内合法 samples 与引擎产物已通过，外部手写/历史不规范回放可能被判错（属契约对齐预期）。
3. **新增错误类型**：`MapGenError::CenterUnplayable`（U07）与 `SimError::BadUnitsPerTeam`（U08）是新增公开错误变体；调用方若做穷举 match 需适配，文档已同步。8×8 3 队 wall=100 现在会挖出合法中心格；中心区被阵营/墙/虚空占满时明确报错而非生成无旗地图。
4. **U31 行为与未来规则参数**：默认 `bomb_fuse=2` 下 AI 行为与修复前等价；未来若调大 fuse，AI 会保守地把全部可见炸弹纳入危险格（不再使用硬编码阈值 2）。
5. **U32 仅注释**：`Rng::shuffle` 保留冻结公共 API 与行为，未被引擎调用；修正的只是文档，不改变炸弹结算顺序。
6. **U35 相关源码标记（已解决，不再遗留）**：`crates/protocol/src/versions.rs` 的 `BUG-REVIEW-023` 与 `tools/validate_replay.py` 的 `BUG-ATTACK-022` 已由 `d0218a4` 追加 `[已修复]` 并注明 T5 修订 `8bb2871`；当前 47/47 处标记全部带 `[已修复]`。
7. **U29 历史产物**：只影响新生成的 manifest/seed_plan；旧输出目录中的历史 metadata 不会自动迁移。
8. **U25 行为变化**：极端评分参数现在会被 CLI 在运行前拒绝（非零退出），这是为防止 `summary.json` 出现 `null` 的预期行为变化。
9. **WebUI 历史自测记录**：`webui/README.md` 第 7 节 2025 年 Chromium 自测数据保留为历史记录，已标注本轮无 chromium 未重跑、malformed 旧记录与当前样例不符，以及截图可能早于 U20 的 samples 重新生成。
10. **T2 交付例外**：attacker 因账户配额异常结束无收尾消息，但经规划者复核报告/标记/纯注释 diff 完整；不影响 T3 输入完整性。

## 7. 复现测试命令与相关文件

```bash
cd /root/workspace/qfr
export PATH=/root/.cargo/bin:$PATH
./scripts/cargo test --workspace
python3 -m unittest discover -s tools/tests -p 'test_*.py' -v
node webui/tests/node_tests.js
for s in 1 2 3 4; do ARTIFACT_DIR=.tmp/qa/scribe/accept tools/acceptance.sh "$s"; done
python3 tools/validate_replay.py --quiet --expect-engine 1 --expect-rules 2 --expect-map-gen 1 samples/demo_2p.jsonl samples/demo_3p.jsonl
python3 tools/validate_replay.py --quiet samples/version_mismatch.jsonl samples/malformed.jsonl   # 预期失败（反证）
```

- 原始报告与证据：`.tmp/qa/T1-review.md`、`.tmp/qa/T2-attack.md`、`.tmp/qa/T3-summary.md`、`.tmp/qa/T4-fix.md`、`.tmp/qa/T5-report.md`。
- 修复后测试：`crates/sim/src/tests.rs`、`crates/sim/src/engine.rs`（`#[cfg(test)]`）、`crates/mapgen/src/lib.rs`、`crates/scoring/src/{config,rating}.rs`、`crates/cli/src/{runner,seed}.rs`、`crates/cli/tests/{smoke,seed_modes}.rs`、`crates/ai/src/{raider,vanguard}.rs`、`tools/tests/test_tools.py`、`webui/tests/node_tests.js`。
- 修订文档：`docs/internal-api.md`、`docs/rules.md`、`docs/replay-format.md`、`docs/scoring.md`、`docs/webui-spec.md`、`webui/README.md`、`README.md`、`AGENTS.md`。
- 关键样例与脚本：`samples/{demo_2p,demo_3p,malformed,version_mismatch}.jsonl`、`tools/{validate_replay,check_versions,analyze_ai,analyze_carrier,bench_ai,make_demo_replay}.py`、`tools/acceptance.sh`、`webui/.selfcheck/{cdp_check,interact_demo}.js`、`tools/shot.js`。
