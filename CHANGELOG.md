# 更新日志

本项目按 Keep a Changelog 风格记录变更；版本号仍以 `engine 1 / rules 2 / map_gen 1` 三件套标识。

## [未发布] - 2026-12-18

**T1–T5 质量修复批次**：代码审查（23 条）与攻击测试（22 条）去重合并为 **35 条统一 bug**（U01–U35；P0=0、P1=4、P2=21、P3=10），基于基线 `746f29a` 完成统一修复与回归。关联本地提交：`af670f7`（代码/测试/样例）、`8bb2871`（文档与 `BUG_REPORT.md`）、`d0218a4`（U35 源码标记收尾，仅注释）、`e8c7051`（报告最终校对）。本批**不升版本号**（仍为 engine 1 / rules 2 / map_gen 1），**不改回放 JSON 字段与事件标签**；逐条证据见 [BUG_REPORT.md](BUG_REPORT.md)。

### 修复

**规则与模拟器**

- 击杀统计：所有 `by = Some(unit)` 的 HP 致死（含自炸/友伤）记给致死者所属队伍，`by = None` 的虚空/环境致死不计（U01）。
- 复活计时：死亡当 tick 不递减刚进入的倒计时，死亡 tick 到复活 tick 间隔恰为 10 tick；保留阵营满员时延后复活（U02）。
- AI 指令校验：`command.unit` 不属于当前决策队伍的指令被拒绝并记 `illegal_action`，不再允许代控敌方单位（U03）。
- `all_dead_loses`：启用时全灭队被排除出胜者候选，剩余队按胜条件判定，全部全灭为平局（U05）。
- 携带中的旗同步内部坐标，旧格可重新作为刷旗/掉旗候选，`flag_at` 只认地面旗（U06）。
- 地图生成中心区只认可走且非任何阵营的合法刷旗格；8×8 3 队 wall=100 会挖出合法中心格，中心区无合法格时返回新增 `MapGenError::CenterUnplayable`（U07）。
- `--units-per-team` 合法范围为 `1..=9`（CLI 与 `sim` 均拒绝 0/>9，不再静默截断）；新增 `SimError::BadUnitsPerTeam`，`GameState::new` 内部返回类型改为 `Result<Self, SimError>`（U08）。
- `init` 与 `outcome/end` 统一 AI 名称解析来源，空配置回退实例自报名时两端一致（U09）。
- AI（`raider`/`vanguard`）预测炸弹危险格改用 `BombView.radius`，移除写死的半径与引信阈值；默认规则下行为等价（U31）。
- 修正过期注释：虚空改为 rules_version 2「可进入但踏入即死」，击杀统计注释含自炸/友伤；`Rng::shuffle` 注释与炸弹实际结算顺序对齐（仅注释，不改行为；U32、U33）。

**CLI、种子与评分**

- 复用 `--out` 时在写盘前清理旧 `replays/match_*.jsonl`（含 `--replay-sample none`/`0` 分支），保留无关文件（U10）。
- manifest 只记录当前模式生效的种子字段：顶层未使用的 `base_seed`/`fixed_seed` 省略，`seed_plan` 对应字段为 null，忽略提示仍保留在 `warnings`（U29）。
- 评分配置新增 `ScoringConfig::validate` 并校验有限性与 rating 最坏情况溢出；CLI 运行前拒绝非法/会溢出的参数并非零退出，`compute_rating` 保证返回有限值，summary 不出现 `null`/`inf`（U25）。

**Web UI**

- 地图尺寸校验：`width`/`height` 须为 `1..=65535` 正整数且总格数 ≤ `1<<22`，非法/超限回退 15×15 并告警（新增常量 `QFR.MAX_MAP_DIM`/`QFR.MAX_MAP_CELLS`；U04）。
- 加载错误状态：成功加载清除 `__QFR_ERROR__` 并隐藏旧错误横幅，致命失败设置 `__QFR_ERROR__`，`__QFR_STATUS__.error` 反映加载错误（U11）。
- 键盘快捷键豁免覆盖所有 `input`/`select`/`textarea` 与 `contenteditable` 元素，保留 tick 输入框回车/跳转逻辑（U12）。
- URL 参数 key/value 解码均安全兜底，畸形 query 不再中断启动（U13）。
- 未知事件类型（含 `hasOwnProperty`/`toString`/`constructor` 等原型键）安全回退为原类型显示（U14）。
- `bomb_exploded` 高亮半径取整、非负并按地图最大边长裁剪，畸形大半径不再卡死渲染（U15）。
- 偶数尺寸地图中心区改用 `Math.floor(width/2)`/`Math.floor(height/2)`，与引擎一致（U30）。

**Python 工具与样例**

- `validate_replay.py`：补齐必填字段类型/范围校验，`init.seed` 改为可选，校验 `init.map.map_gen_version` 与顶层及 `end.map_gen_version` 与 init 的一致性；非法 UTF-8、超长整数、非对象 JSON 行、不可哈希字段转为规范错误报告而不 traceback（U21、U22、U23）。
- `check_versions.py`：拒绝布尔/越界版本号，校验 `init.map.map_gen_version` 一致性，接受 `replay_sample` 为 `none`/`0` 的无回放策略，非对象 JSON 不再崩溃（U24、U26、U27、U28）。
- `analyze_ai.py`：同名 AI 多槽按槽位取分/判胜负，非对象 JSON 行计入 `bad_lines`，0 份回放安全输出全 0 统计（U16、U17、U19）。
- `analyze_carrier.py`：跳过非对象行/非法帧元素，未知归属使用 `unknown`/`teamN` 稳定键（U18）。
- `make_demo_replay.py`：炸弹击杀 `unit_died.by` 记录放置者单位 ID，kills 记给放置者队伍；重新生成 `samples/`（U20）。
- `bench_ai.py`：删除 docstring 中不存在的 `--teams` 示例（队伍数由 AI 名字个数推导；U34）。

### 新增

- 回归测试：Rust 侧新增规则/模拟器/评分/CLI 等回归断言；新增 Python 工具测试 `tools/tests/test_tools.py` 与 WebUI 浏览器无关的 Node 桩回归 `webui/tests/node_tests.js`。
- 报告与文档：新增 [BUG_REPORT.md](BUG_REPORT.md)（35 条统一 bug 的完整报告集）；`README.md`、`AGENTS.md` 补充 Python unittest、WebUI Node 测试命令与无 chromium 时验收说明。
- 错误枚举：`MapGenError::CenterUnplayable` 与 `SimError::BadUnitsPerTeam`。

### 变更

- 文档校对（U35）：同步 `docs/internal-api.md`（rules 版本 2、CLI §11、错误枚举/签名/评分校验）、`docs/rules.md`（动作顺序、复活 10 tick、`all_dead_loses`、种子元数据、CLI 参数与清理、§14 回归清单）、`docs/replay-format.md`（坏样例实际结构、`init.seed` 可选、字段/版本校验、§8 改为可被校验器通过的 8×8 示例）、`docs/scoring.md`（校验与有限性）、`docs/webui-spec.md`、`webui/README.md`，并修正 malformed 样例与旧自测记录描述。
- 源码标记：T1/T2 共 47 处 `[BUG-REVIEW-*]`/`[BUG-ATTACK-*]` 标记，**47/47 均带 `[已修复]`**（U35 两处由 `d0218a4` 收尾并注明 T5 修订 `8bb2871`）。
- 样例与验证器行为：`samples/` 重新生成（保留 `malformed.jsonl`/`version_mismatch.jsonl` 的故意坏数据性质）；`validate_replay.py` 对外部手写回放的类型/版本一致性检查变严，属契约对齐预期。
- 版本与协议：未升 engine/rules/map_gen 版本号，未修改回放 JSON 契约字段、事件标签或规则数值。

### 验证

- Rust：`./scripts/cargo test --workspace` → **184 passed / 0 failed**（doc-test 0）。
- Python：`python3 -m unittest discover -s tools/tests -p 'test_*.py' -v` → **14 tests OK**。
- WebUI：`node webui/tests/node_tests.js` → 全部断言通过（最小 DOM/Canvas 桩）。
- 验收：`tools/acceptance.sh` 第 **1–4 关通过**；第 **5 关因环境无 chromium 未执行**（实测报「找不到 chromium/google-chrome」，非代码失败，未做真实浏览器截图/交互验证）。
- 样例：`samples/demo_2p.jsonl`、`samples/demo_3p.jsonl` 校验 0 error / 0 warning；`samples/version_mismatch.jsonl` 判 2 errors、`samples/malformed.jsonl` 判 8 errors / 2 warnings（故意坏数据反证，均退出 1）。
- 文档示例：`docs/replay-format.md` §8 的 8×8 最小回放经 `tools/validate_replay.py` 校验 0 error / 0 warning。
