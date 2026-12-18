//! `vanguard`：以 `raider` 为基线重构的新一代抢旗 AI。
//!
//! ## 与 `raider` 的核心差异
//!
//! 每一项改动都经过 `per-match` 多地图 + 双向换位的 A/B，数据与失败记录见
//! `docs/ai-experiments-vanguard.md`。
//!
//! 1. **受威胁的旗占住不拾**：脚下有旗、但敌人本 tick 或走一步后就能打到这里时，
//!    先不拾旗——拿旗后不能攻击，3 HP 很快被打掉；以非携带者身份站在旗格上还击，
//!    既保住了输出，也用身体挡住敌人拾旗（旗格被占时敌人站不上去）。
//! 2. **空闲单位全员拦截敌方携带者**：不再有 9 格拦截半径限制；角色每 tick 重算，
//!    新旗刷新时会自动切回抢旗，所以远处的空闲单位去追携带者没有机会成本。
//!    多个敌方携带者会分配不同的拦截者（3 队场景）。
//! 3. **移动后同 tick 攻击**：引擎结算顺序是移动 → 攻击，所以单位可以「走一步进入射程」
//!    后立刻开火，不必要求动作在移动前后两个位置都合法。代价是少数跨队抢格冲突会让
//!    攻击记一次 `illegal_action`（合法的失败），换来每 tick 的实质伤害；攻击目标优先
//!    「计划位置距目标 ≤ 2」的可靠命中，再按敌方携带者/残血/距离排序。
//! 4. **团队协作**：本方携带者受威胁时至少留一人护送；争议拾旗点派一人支援；
//!    分旗时按血量修正距离（满血单位优先扛旗）；待命单位在中心周围错开站位缩短拾旗距离。
//! 5. **携带者不绕远**：移速恒定 1 格/tick，绕路直接损失得分节奏；所以只在**最短步数**
//!    路径集合里用 DP 全局选累计火力危险最小的路线，并避开炸弹爆炸格。
//!
//! 硬约束与基线一致：只读 `Observation`、每局新建、不 panic、随机只来自 `ai_seed`
//! 播种的 [`Rng`]、同 `Observation` 下决策确定。已知刻意不做：不使用炸弹（友伤风险）。
//!
//! ## 角色分配（每 tick 重算，不跨 tick 保存角色，避免角色抖动）
//!
//! | 角色 | 触发条件 | 目标 |
//! |---|---|---|
//! | [`Role::ReturnBase`] | 正在携带旗 | 己方阵营任一格（进入即得分） |
//! | [`Role::Fetch`] | 有地上旗、且本 tick 分配给了它 | 该旗所在格 |
//! | [`Role::Intercept`] | 敌方有人携带旗、且本队有空闲单位 | 敌方携带者（击杀 = 直接抹掉对方一分） |
//! | [`Role::Escort`] | 本方携带者受威胁 / 拾旗点被近身争抢 | 护送携带者或支援拾旗者 |
//! | [`Role::Screen`] | 其余情况 | 中心刷旗区（按单位下标错开站位） |
//!
//! 分配顺序是**携带者 → 抢旗 → 拦截（给受威胁的本方携带者留一人护送）→ 支援争议旗点 → 待命**。
//!
//! ## 反死循环
//!
//! 沿用 `raider` 的三条约束：分旗互斥 + 未到位单位 `Screen` 待命、不主动走回上一格（只降低优先级）、
//! 连续 [`STUCK_TICKS_BEFORE_WANDER`] tick 走不动才随机挪一步。窄走廊的 2-环换位见 [`plan_swaps`]。

use std::collections::{HashMap, HashSet};

use protocol::{Coord, Direction, EntityId};
use sim::ai::{Action, ObsUnit, Observation, TeamActions, TeamAi};
use sim::Rng;

use crate::common::{
    base_cells, bfs_dist_field, can_stand, ground_flag_at, has_line_of_sight, occupied_cells,
    random_legal_move, UnitPlan, ATTACK_RANGE,
};
use crate::AI_VANGUARD;

/// 拦截敌方携带者的最大曼哈顿距离。
///
/// 实测（见 docs/ai-experiments-vanguard.md）把 raider 的 9 逐步放宽到 12、再到无限，
/// 对 raider 的胜率持续上升：空闲单位本来就在待命，下一 tick 有新旗时会立刻切回抢旗，
/// 去追敌方携带者没有机会成本；击杀携带者直接让对方少一分。保留常量并设为 `i32::MAX`
/// 只是为了代码里仍能清楚表达「不做距离截断」以及方便以后回归调整。
const INTERCEPT_RANGE: i32 = i32::MAX;

/// 敌人离本方携带者多近时，才派空闲单位去护送。
///
/// 6 格 ≈ 2 tick 的敌方接近距离；更远时护送单位只是在陪跑，不如去中心占位。
const ESCORT_RANGE: i32 = 6;
/// 拾旗点附近出现敌人的多大范围内派一名空闲队友去支援。
const SUPPORT_RANGE: i32 = 8;

/// 连续多少 tick "有目标却一步都走不动"之后，才允许随机走位。
///
/// 与 `greedy_flag` 的取值保持一致（3）：队友让路通常 1–2 tick 内完成，
/// 3 tick 还动不了说明是真堵死，此时随机一步比继续磨更划算。
const STUCK_TICKS_BEFORE_WANDER: u32 = 3;

/// 谨慎单位（携带者 / 1 HP）在**同长度最短路径**里给危险格的权重。
///
/// 不做加权绕远：实测允许为躲火力多走几步会显著降低胜率（移速恒定，绕路直接损失得分节奏）。
/// 这个权重只在多条等长最短路径之间做取舍。
const THREAT_AVOID_WEIGHT: i32 = 4;

/// 炸弹爆炸格在选步评分里的额外权重（炸弹一次 2 点伤害，比一次攻击更致命）。
const BOMB_AVOID_WEIGHT: i32 = 2;

/// 本队单位本 tick 的角色。每 tick 重新计算，不跨 tick 保存。
///
/// 为什么不缓存角色：目标（旗是否还在、敌人是否还拿着旗）每 tick 都可能变，
/// 缓存会引入"角色迟滞"这种第二套状态机；而分配本身是 O(单位数 × 旗数) 的廉价运算，
/// 每 tick 重算反而更简单、更可复现。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    /// 携带旗：回己方阵营得分。
    ReturnBase,
    /// 去地上某面旗。
    Fetch { flag: EntityId, at: Coord },
    /// 追击敌方携带者。
    Intercept { target: EntityId },
    /// 护送本方携带者。
    Escort { carrier: EntityId },
    /// 中心区待命（等旗刷新）。
    Screen,
}

/// 新一代抢旗 AI。
///
/// 只保存**跨 tick 的短期记忆**（上一格位置、卡住计数），不保存"当前目标"——
/// 目标每 tick 由 [`plan_roles`] 重新推导，天然不会出现"追着一面早就没了的旗"。
pub struct VanguardAi {
    /// 本 AI 自己的随机源，用工厂入参 `ai_seed` 播种（docs/rules.md §10）。
    ///
    /// 只在"卡住后的随机走位"里用到；正常决策完全确定。保留它是为了让同一 `ai_seed`
    /// 下行为可复现，同时给僵局一个确定的打破方式。
    rng: Rng,
    /// 每个单位**上一 tick 的格子**，用于抑制 A→B→A 横跳。
    prev_pos: HashMap<EntityId, Coord>,
    /// 每个单位连续"有目标但走不动"的 tick 数。
    stuck_ticks: HashMap<EntityId, u32>,
}

impl VanguardAi {
    /// 用 `ai_seed` 建一个实例（每局新建，见 docs/rules.md §13）。
    pub fn new(ai_seed: u64) -> Self {
        Self {
            rng: Rng::new(ai_seed),
            prev_pos: HashMap::new(),
            stuck_ticks: HashMap::new(),
        }
    }
}

impl TeamAi for VanguardAi {
    fn name(&self) -> &str {
        AI_VANGUARD
    }

    fn decide(&mut self, obs: &Observation) -> TeamActions {
        let mut actions = TeamActions::new();
        let occupied_all = occupied_cells(obs, None);
        let mut reserved: HashSet<Coord> = HashSet::new();
        let roles = plan_roles(obs);
        let threat = threat_cells(obs);
        let pickup_danger = pickup_danger_cells(obs);
        let bombs = bomb_cells(obs);
        let enemy_adjacent = enemy_adjacent_cells(obs);
        let base = base_cells(&obs.map, obs.team);
        let center_cells = center_region_cells(obs);
        let swaps = plan_swaps(obs, &base, &center_cells, &threat, &bombs);

        // 按 `my_units` 的升序处理：同一 `Observation` 下决策顺序固定，保证可复现。
        let mut next_prev: HashMap<EntityId, Coord> = HashMap::new();
        for &unit_id in &obs.my_units {
            let Some(unit) = obs.me(unit_id) else {
                continue;
            };
            next_prev.insert(unit_id, unit.pos);
            if !unit.alive {
                self.stuck_ticks.remove(&unit_id);
                continue;
            }

            let role = roles.get(&unit_id).copied().unwrap_or(Role::Screen);
            let carrying = unit.carrying_flag.is_some();
            let mut occupied = occupied_all.clone();
            occupied.remove(&unit.pos);
            let mut plan = UnitPlan::new(unit);

            // 1) 脚下就是旗：先拾（拾旗在结算顺序里最后执行，先拿旗不会影响本 tick 的移动规划，
            //    但 `UnitPlan` 会保守地拒绝"拾旗 + 移动"的组合，所以这里拾了就本 tick 不再走）。
            let on_ground_flag = !carrying && ground_flag_at(obs, unit.pos).is_some();
            // 脚下有旗但正被敌方火力覆盖时先不拾：拿旗后不能还手，先以非携带者身份还击更划算。
            let picked =
                on_ground_flag && !pickup_danger.contains(&unit.pos) && plan.try_pick(obs);

            // 2) 换位：两个队友的"理想下一步"正好指向对方脚下的格子时，双方同时移动是
            //    规则明确允许的（docs/rules.md §7.5 的 2-环）。这是 1 格宽走廊里唯一的解，
            //    否则三个单位会各堵各的，谁都动不了（实测 seed 4 因此整局只拿 1 分）。
            if let Some(dir) = swaps.get(&unit_id).copied() {
                if !picked && unit.ap_left > 0 {
                    let target = unit.pos.step(dir);
                    actions.push(unit_id, Action::Move(dir));
                    reserved.insert(target);
                    self.stuck_ticks.insert(unit_id, 0);
                    continue;
                }
            }

            // 3) 目标格。目标失效（旗被别人捡走 / 携带者已死）时退化为待命，而不是死追旧坐标。
            let goals = goals_for_role(obs, unit, role, &base, &center_cells);

            // 4) 选一步。携带者和残血单位绕开敌方火力；其余单位直线推进。
            let mut moved = false;
            if !picked && !goals.is_empty() {
                let stuck = self.stuck_ticks.get(&unit_id).copied().unwrap_or(0);
                let cautious = carrying || unit.hp <= 1;
                let allow_sidestep = stuck >= 2;
                let step = choose_step(
                    obs,
                    unit,
                    &plan,
                    &goals,
                    &occupied,
                    &reserved,
                    if carrying { &pickup_danger } else { &threat },
                    &bombs,
                    self.prev_pos.get(&unit_id).copied(),
                    cautious,
                    allow_sidestep,
                );
                if let Some(dir) = step {
                    moved = plan.try_move(obs, dir, &occupied, &reserved);
                }
                // 走不动又不在"该待命"的状态：记一次卡住，够久就随机挪一步破局。
                if !moved && role != Role::Screen {
                    let count = stuck.saturating_add(1);
                    self.stuck_ticks.insert(unit_id, count);
                    if count >= STUCK_TICKS_BEFORE_WANDER {
                        if let Some(dir) = random_legal_move(
                            &mut self.rng,
                            &obs.map,
                            obs.team,
                            unit.pos,
                            &occupied,
                            &reserved,
                        ) {
                            moved = plan.try_move(obs, dir, &occupied, &reserved);
                        }
                        self.stuck_ticks.insert(unit_id, 0);
                    }
                } else if moved {
                    self.stuck_ticks.insert(unit_id, 0);
                }
            }

            // 5) 走到旗格上时顺手拾起：引擎顺序是"移动 → 攻击 → 炸弹 → 拾旗"，
            //    所以这一步在本 tick 内就能生效，省掉一整个 tick（移动速度是 1 格/tick）。
            //    例外：目的地贴着敌人时不赌——跨队抢同一格会触发 `move_conflict`，
            //    移动失败后拾旗会变成非法动作（见 `enemy_adjacent_cells` 的说明）。
            if !carrying
                && !picked
                && moved
                && !enemy_adjacent.contains(&plan.planned_pos())
                && !pickup_danger.contains(&plan.planned_pos())
            {
                plan.try_pick_after_move(obs);
            }

            // 6) 剩余 AP 用来攻击。优先级见 `choose_attack_target`：
            //    敌方携带者 > 残血 > 距离近。拿旗者不能攻击（规则），交给 `UnitPlan` 兜底。
            if !carrying && !plan.has_pick() {
                if let Some(target) = choose_attack_target(&plan, obs) {
                    plan.try_attack_relaxed(obs, target);
                }
            }

            for action in plan.actions() {
                actions.push(unit_id, action.clone());
            }
            if plan.planned_move_dir().is_some() {
                reserved.insert(plan.planned_pos());
            }
        }

        // 只保留仍在场的单位，避免 ID 表随着对局无限增长（3 个单位、300 tick，影响很小，
        // 但保持"状态只增不减"是很差的习惯）。
        self.prev_pos = next_prev;
        self.prev_pos.retain(|id, _| obs.my_units.contains(id));
        self.stuck_ticks.retain(|id, _| obs.my_units.contains(id));
        actions
    }
}

/// 本 tick 的角色分配。顺序即优先级：携带者 → 抢旗 → 拦截（受威胁的携带者留一人护送）
/// → 护送/支援争议旗点 → 待命。
fn plan_roles(obs: &Observation) -> HashMap<EntityId, Role> {
    let mut roles: HashMap<EntityId, Role> = HashMap::new();
    let alive: Vec<&ObsUnit> = obs
        .my_units
        .iter()
        .filter_map(|id| obs.me(*id))
        .filter(|unit| unit.alive)
        .collect();

    // 1) 携带者：唯一必须回城的人。
    for unit in &alive {
        if unit.carrying_flag.is_some() {
            roles.insert(unit.id, Role::ReturnBase);
        }
    }

    // 2) 抢旗：把地上每一面旗分配给"最早能到"的单位，一面旗只派一个人。
    let ground_flags: Vec<(EntityId, Coord)> = obs
        .enemy_flags_on_ground()
        .map(|flag| (flag.id, flag.pos))
        .collect();
    for (unit_id, (flag_id, at)) in assign_flags(obs, &alive, &ground_flags) {
        roles.insert(unit_id, Role::Fetch { flag: flag_id, at });
    }

    // 3) 先判断本方携带者是否受威胁（供拦截/护送分配使用）。
    let mut threatened: Option<(i32, EntityId)> = None;
    for carrier in alive.iter().filter(|unit| unit.carrying_flag.is_some()) {
        for enemy in obs.enemies() {
            let distance = carrier.pos.manhattan(enemy.pos);
            if distance > ESCORT_RANGE {
                continue;
            }
            let key = (distance, carrier.id);
            if threatened.is_none_or(|(best_distance, best_carrier)| {
                (key.0, key.1) < (best_distance, best_carrier)
            }) {
                threatened = Some(key);
            }
        }
    }

    // 4) 拦截：还有空闲单位、且敌方有人带着旗时，所有空闲单位都去打断。
    //    抢旗分配在前，所以不会出现"为了追人而放弃一面没人要的旗"。
    let mut enemy_carriers: Vec<(EntityId, Coord)> = obs
        .enemies()
        .filter(|enemy| enemy.carrying_flag.is_some())
        .map(|enemy| (enemy.id, enemy.pos))
        .collect();
    enemy_carriers.sort_unstable();
    if !enemy_carriers.is_empty() {
        let mut free_spares: Vec<EntityId> = alive
            .iter()
            .filter(|unit| !roles.contains_key(&unit.id))
            .map(|unit| unit.id)
            .collect();
        // 若本方携带者也受威胁，留一个离本方携带者最近的空闲单位去护送，其余拦截。
        if let Some((_, own_carrier_id)) = threatened {
            if let Some(own_carrier) = obs.me(own_carrier_id) {
                if let Some(best_index) = free_spares
                    .iter()
                    .enumerate()
                    .min_by_key(|&(_, uid)| {
                        let d = obs
                            .me(*uid)
                            .map(|u| u.pos.manhattan(own_carrier.pos))
                            .unwrap_or(i32::MAX);
                        (d, *uid)
                    })
                    .map(|(i, _)| i)
                {
                    let uid = free_spares.remove(best_index);
                    roles.insert(
                        uid,
                        Role::Escort {
                            carrier: own_carrier_id,
                        },
                    );
                }
            }
        }
        // 给每个敌方携带者先配一个不同的拦截者，再把剩余空闲单位分给最近的携带者。
        let mut pairs: Vec<(i32, EntityId, EntityId)> = Vec::new();
        for &uid in &free_spares {
            let Some(unit) = obs.me(uid) else { continue };
            for &(cid, cpos) in &enemy_carriers {
                pairs.push((unit.pos.manhattan(cpos), uid, cid));
            }
        }
        pairs.sort_unstable();
        let mut used_units: HashSet<EntityId> = HashSet::new();
        let mut covered: HashSet<EntityId> = HashSet::new();
        for &(_, uid, cid) in &pairs {
            if used_units.contains(&uid) || covered.contains(&cid) {
                continue;
            }
            used_units.insert(uid);
            covered.insert(cid);
            roles.insert(uid, Role::Intercept { target: cid });
        }
        for &(distance, uid, cid) in &pairs {
            if used_units.contains(&uid) || distance > INTERCEPT_RANGE {
                continue;
            }
            used_units.insert(uid);
            roles.insert(uid, Role::Intercept { target: cid });
        }
    }

    // 5) 护送：本方有人拿旗、且某个敌人已经靠近时，让剩下的空闲单位去处理威胁。
    if let Some((_, carrier_id)) = threatened {
        for unit in &alive {
            roles
                .entry(unit.id)
                .or_insert(Role::Escort { carrier: carrier_id });
        }
    }

    // 6) 拾旗点被敌人近身时，留一个空闲队友去支援（优先杀最近敌人/一起占旗）。
    let mut fetch_sites: Vec<(EntityId, Coord)> = roles
        .iter()
        .filter_map(|(unit_id, role)| match role {
            Role::Fetch { at, .. } => Some((*unit_id, *at)),
            _ => None,
        })
        .collect();
    fetch_sites.sort_unstable();
    for (fetch_id, at) in fetch_sites {
        let contested = obs
            .enemies()
            .any(|enemy| enemy.pos.manhattan(at) <= SUPPORT_RANGE);
        if !contested {
            continue;
        }
        let mut spares: Vec<(i32, EntityId)> = alive
            .iter()
            .filter(|unit| !roles.contains_key(&unit.id))
            .map(|unit| (unit.pos.manhattan(at), unit.id))
            .collect();
        spares.sort_unstable();
        if spares.len() > 1 {
            spares.truncate(1);
        }
        for (_, unit_id) in spares {
            roles.insert(unit_id, Role::Escort { carrier: fetch_id });
        }
        break;
    }

    // 7) 其余人待命。
    for unit in &alive {
        roles.entry(unit.id).or_insert(Role::Screen);
    }
    roles
}

/// 把地上旗分配给单位：返回 `unit -> (flag, pos)`。
///
/// 用匈牙利算法当然更优，但旗最多 2 面、单位最多 3 个，直接按
/// `(BFS 距离 + 血量惩罚, 单位 ID, 旗 ID)` 排序后贪心即可——排序键包含 ID，
/// 所以完全确定，不依赖 `HashMap` 的迭代顺序。
///
/// 距离用 BFS 而不是曼哈顿：地图有墙，曼哈顿会把"隔着一堵墙的 2 格"当成很近，
/// 导致把旗分给一个实际要绕 10 格的人。血量惩罚让满血单位优先扛旗
/// （残血单位送到一半更容易掉旗）。
fn assign_flags(
    obs: &Observation,
    units: &[&ObsUnit],
    flags: &[(EntityId, Coord)],
) -> Vec<(EntityId, (EntityId, Coord))> {
    if flags.is_empty() {
        return Vec::new();
    }
    // 寻路时**忽略单位**（只用地形）：分配阶段只需要"地理上谁更近"，
    // 单位挡路会每 tick 变化，把它算进距离会让分配抖动。
    let empty: HashSet<Coord> = HashSet::new();
    let fields: Vec<(EntityId, Coord, _)> = flags
        .iter()
        .map(|(flag_id, pos)| {
            (
                *flag_id,
                *pos,
                bfs_dist_field(&obs.map, obs.team, &[*pos], &empty),
            )
        })
        .collect();

    let mut pairs: Vec<(u32, EntityId, EntityId, Coord)> = Vec::new();
    for unit in units.iter().filter(|unit| unit.carrying_flag.is_none()) {
        for (flag_id, pos, field) in &fields {
            if let Some(distance) = field.get(unit.pos) {
                let hp_penalty = match unit.hp {
                    0 | 1 => 6,
                    2 => 3,
                    _ => 0,
                };
                pairs.push((distance + hp_penalty, unit.id, *flag_id, *pos));
            }
        }
    }
    pairs.sort_unstable();

    let mut used_units: HashSet<EntityId> = HashSet::new();
    let mut used_flags: HashSet<EntityId> = HashSet::new();
    let mut assignments = Vec::new();
    for (_, unit_id, flag_id, pos) in pairs {
        if used_units.contains(&unit_id) || used_flags.contains(&flag_id) {
            continue;
        }
        used_units.insert(unit_id);
        used_flags.insert(flag_id);
        assignments.push((unit_id, (flag_id, pos)));
    }
    assignments
}

/// 把角色翻译成本 tick 的目标格集合。
///
/// 返回空集合表示"本 tick 不移动"（例如已经在中心区待命），调用方据此省掉一次 BFS。
fn goals_for_role(
    obs: &Observation,
    unit: &ObsUnit,
    role: Role,
    base: &[Coord],
    center_cells: &[Coord],
) -> Vec<Coord> {
    match role {
        Role::ReturnBase => base.to_vec(),
        Role::Fetch { flag, at } => {
            // 旗可能在同一 tick 内被队友/敌人捡走：目标失效就退化为待命。
            let still_there = obs
                .flags
                .iter()
                .any(|f| f.id == flag && f.carrier.is_none());
            if still_there {
                vec![at]
            } else {
                Vec::new()
            }
        }
        Role::Intercept { target } => obs
            .enemies()
            .find(|enemy| enemy.id == target && enemy.carrying_flag.is_some())
            .map(|enemy| vec![enemy.pos])
            .unwrap_or_default(),
        Role::Escort { carrier } => {
            let Some(carrier) = obs.me(carrier) else {
                return Vec::new();
            };
            // 直接扑向离携带者最近的敌人：移动 + 攻击同 tick 结算，贴身击杀比站在
            // 中间被动挡路更早解除威胁。
            let nearest_enemy = obs
                .enemies()
                .min_by_key(|enemy| (carrier.pos.manhattan(enemy.pos), enemy.pos.y, enemy.pos.x));
            let Some(enemy) = nearest_enemy else {
                return Vec::new();
            };
            vec![enemy.pos]
        }
        Role::Screen => {
            let target = screen_target(obs, unit, center_cells);
            if unit.pos == target {
                Vec::new()
            } else {
                vec![target]
            }
        }
    }
}

/// 待命单位的站位：围绕中心错开，而不是全部挤在中心格。
///
/// 盾形刷新区里两个单位错开后，"刷旗 → 最近单位到达"的期望距离会下降；
/// 同时避免待命单位堵住携带者回城的唯一中心走廊。按 `my_units` 升序下标取偏移，
/// 不依赖单位 ID 的具体数值，保证可复现。
fn screen_target(obs: &Observation, unit: &ObsUnit, center_cells: &[Coord]) -> Coord {
    const OFFSETS: [(i32, i32); 5] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
    let index = obs
        .my_units
        .iter()
        .position(|id| *id == unit.id)
        .unwrap_or(0);
    let (dx, dy) = OFFSETS[index % OFFSETS.len()];
    let desired = Coord::new(obs.map.center.x + dx, obs.map.center.y + dy);
    if can_stand(&obs.map, obs.team, desired)
        && obs.map.in_center_region(desired.x, desired.y)
    {
        return desired;
    }
    center_cells
        .iter()
        .copied()
        .min_by_key(|cell| (cell.manhattan(desired), cell.y, cell.x))
        .unwrap_or(obs.map.center)
}

/// 找出本 tick 应该"对穿换位"的单位对（同队 2-环）。
///
/// 规则（docs/rules.md §7.5）在移动结算时用不动点迭代判断"占用者是否会离开"，
/// 因此 `A→B` 且 `B→A` 时**双方都成功**。这条规则正是窄走廊死锁的解：
/// 两个单位面对面卡在 1 格宽的通道里时，先"对穿"再各自继续，比任何绕路都快。
///
/// 判定条件（全部满足才算）：
/// 1. 两个单位都活着、都是本队、都还有 AP；
/// 2. 各自的**理想下一步**（只看地形与目标距离，不含其他单位）正好是对方脚下的格子；
/// 3. 没有站在旗上准备拾旗（拾旗优先，不能为了换位放弃一面旗）。
///
/// 只处理 2-环：更长的环在实战里几乎不出现，而实现 3-环需要全局匹配，
/// 代码复杂度与收益不成比例（真出现时，下一 tick 会自然退化成 2-环或单方让路）。
fn plan_swaps(
    obs: &Observation,
    base: &[Coord],
    center_cells: &[Coord],
    threat: &HashSet<Coord>,
    bombs: &HashSet<Coord>,
) -> HashMap<EntityId, Direction> {
    let mut ideals: HashMap<EntityId, Direction> = HashMap::new();
    let roles = plan_roles(obs);
    for &unit_id in &obs.my_units {
        let Some(unit) = obs.me(unit_id) else {
            continue;
        };
        if !unit.alive || unit.ap_left == 0 {
            continue;
        }
        // 脚下有旗：本 tick 会拾旗，不参与换位。
        if unit.carrying_flag.is_none() && ground_flag_at(obs, unit.pos).is_some() {
            continue;
        }
        let role = roles.get(&unit_id).copied().unwrap_or(Role::Screen);
        let goals = goals_for_role(obs, unit, role, base, center_cells);
        if goals.is_empty() {
            continue;
        }
        let cautious = unit.carrying_flag.is_some() || unit.hp <= 1;
        if let Some(dir) = ideal_step(obs, unit, &goals, threat, bombs, cautious) {
            ideals.insert(unit_id, dir);
        }
    }

    let mut pos_of: HashMap<Coord, EntityId> = HashMap::new();
    for &unit_id in &obs.my_units {
        if let Some(unit) = obs.me(unit_id) {
            if unit.alive {
                pos_of.insert(unit.pos, unit_id);
            }
        }
    }

    let mut swaps: HashMap<EntityId, Direction> = HashMap::new();
    for (&unit_id, &dir) in &ideals {
        let Some(unit) = obs.me(unit_id) else {
            continue;
        };
        let target = unit.pos.step(dir);
        let Some(&other_id) = pos_of.get(&target) else {
            continue;
        };
        if other_id == unit_id {
            continue;
        }
        let Some(other) = obs.me(other_id) else {
            continue;
        };
        let Some(&other_dir) = ideals.get(&other_id) else {
            continue;
        };
        if other.pos.step(other_dir) == unit.pos {
            swaps.insert(unit_id, dir);
            swaps.insert(other_id, other_dir);
        }
    }
    swaps
}

/// "理想下一步"：只看地形、目标与危险格，**忽略其他单位**。
///
/// 用途是换位判定（见 [`plan_swaps`]）：必须知道一个单位"本来想进哪一格"，
/// 才能发现"它想进的格子正好站着一个也想进我这里的队友"。
/// 实际移动仍然走 [`choose_step`]，它会把占位与己方预留一起考虑。
fn ideal_step(
    obs: &Observation,
    unit: &ObsUnit,
    goals: &[Coord],
    threat: &HashSet<Coord>,
    bombs: &HashSet<Coord>,
    cautious: bool,
) -> Option<Direction> {
    let empty: HashSet<Coord> = HashSet::new();
    let field = bfs_dist_field(&obs.map, obs.team, goals, &empty);
    let current = field.get(unit.pos)?;
    let mut best: Option<((i32, bool, usize), Direction)> = None;
    for (index, dir) in Direction::ALL.iter().enumerate() {
        let next = unit.pos.step(*dir);
        if !can_stand(&obs.map, obs.team, next) {
            continue;
        }
        let Some(distance) = field.get(next) else {
            continue;
        };
        if distance >= current {
            continue;
        }
        let risk = if cautious {
            i32::from(threat.contains(&next) as u8) * THREAT_AVOID_WEIGHT
                + i32::from(bombs.contains(&next) as u8) * BOMB_AVOID_WEIGHT
        } else {
            0
        };
        let key = (risk, false, index);
        if best.is_none_or(|(best_key, _)| key < best_key) {
            best = Some((key, *dir));
        }
    }
    best.map(|(_, dir)| dir)
}

/// 中心刷旗区的全部可站格。
///
/// 作为"待命目标集合"交给 BFS，让区外的单位各自走向离自己最近的一格；
/// 不需要像 `greedy_flag` 那样再维护"认领格"——因为区内单位直接原地待命，
/// 不存在"两个人都想进同一格"的动机。
fn center_region_cells(obs: &Observation) -> Vec<Coord> {
    let map = &obs.map;
    let radius = map.center_radius as i32;
    let mut cells = Vec::new();
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx.abs() + dy.abs() > radius {
                continue;
            }
            let cell = Coord::new(map.center.x + dx, map.center.y + dy);
            if can_stand(map, obs.team, cell) {
                cells.push(cell);
            }
        }
    }
    // 排序只为了确定性（BFS 源集合的顺序不影响距离，但缓存/调试时更稳定）。
    cells.sort_unstable();
    cells
}

/// 活着的敌人**邻格**（曼哈顿 1）。
///
/// 用途只有一个：判断"走一步顺手拾旗"是否安全。引擎的移动结算会出现**跨队抢同一格**
/// 的 `move_conflict`（docs/rules.md §7.3）：双方都留在原地、都消耗 AP。此时我们规划里
/// "移动后的格子上有旗、顺手拾起"就会变成"站在原地拾旗"→ `当前格没有可拾取的旗` 非法动作。
///
/// `UnitPlan` 只能防住本方内部的冲突（靠 `reserved`），防不住敌方同时也想进这一格。
/// 所以这里做保守判定：目的地只要有活着的敌人贴着，就放弃"同 tick 顺手拾旗"，
/// 下一 tick 再拾——只慢 1 tick，但不会刷非法动作。
fn enemy_adjacent_cells(obs: &Observation) -> HashSet<Coord> {
    let mut cells = HashSet::new();
    for enemy in obs.enemies() {
        for dir in Direction::ALL {
            cells.insert(enemy.pos.step(dir));
        }
    }
    cells
}

/// 敌方火力覆盖格：活着的敌人在本 tick 能打到的所有格子。
///
/// 计算方式与引擎一致：曼哈顿 ≤ [`ATTACK_RANGE`] 且有视线（墙挡视线、单位不挡）。
/// 注意这**不包含**"敌人走一步之后能打到的格子"——携带者只需要避开"现在就会挨打"的位置，
/// 再加一层预判会让它过度保守、绕着敌人兜圈子。
fn threat_cells(obs: &Observation) -> HashSet<Coord> {
    let mut cells = HashSet::new();
    for enemy in obs.enemies() {
        for dy in -ATTACK_RANGE..=ATTACK_RANGE {
            for dx in -ATTACK_RANGE..=ATTACK_RANGE {
                if dx.abs() + dy.abs() > ATTACK_RANGE {
                    continue;
                }
                let cell = Coord::new(enemy.pos.x + dx, enemy.pos.y + dy);
                if !obs.map.in_bounds(cell.x, cell.y) {
                    continue;
                }
                if has_line_of_sight(&obs.map, enemy.pos, cell) {
                    cells.insert(cell);
                }
            }
        }
    }
    cells
}

/// 拾旗决策专用的危险格：比 [`threat_cells`] 多考虑一步——敌人本 tick 先移动一格再攻击。
///
/// 移动 → 攻击在同一 tick 内结算，所以距离 4 的敌人也可能走到距离 3 的位置打中刚拾旗的人。
/// 这里保守地把每个敌人「原地或走一格后」能打到的格子都算作拾旗危险格。
fn pickup_danger_cells(obs: &Observation) -> HashSet<Coord> {
    let mut cells = HashSet::new();
    for enemy in obs.enemies() {
        let mut origins = vec![enemy.pos];
        for dir in Direction::ALL {
            let p = enemy.pos.step(dir);
            if can_stand(&obs.map, enemy.team, p) {
                origins.push(p);
            }
        }
        for origin in origins {
            for dy in -ATTACK_RANGE..=ATTACK_RANGE {
                for dx in -ATTACK_RANGE..=ATTACK_RANGE {
                    if dx.abs() + dy.abs() > ATTACK_RANGE {
                        continue;
                    }
                    let cell = Coord::new(origin.x + dx, origin.y + dy);
                    if !obs.map.in_bounds(cell.x, cell.y) {
                        continue;
                    }
                    if has_line_of_sight(&obs.map, origin, cell) {
                        cells.insert(cell);
                    }
                }
            }
        }
    }
    cells
}

// [BUG-REVIEW-019][已修复] 位置 crates/ai/src/vanguard.rs:798 / 问题：bomb_cells 把爆炸半径写死 2 且忽略 BombView.radius（raider.rs:685 同样），规则数值变更时 AI 危险格预测会失真 / 严重级别：P3
/// 炸弹危险格：使用 `BombView.radius` 计算十字范围、遇墙停止。
///
/// 不写死引信阈值：默认规则下回放中的炸弹 timer 只会是 1/2，未来调大 fuse 时保守地
/// 把当前可见炸弹都当作危险格（AI 看不到 fuse 配置，安全优先）。
/// 阵营格是爆炸免疫的（docs/rules.md §4），所以不作为危险格——这正好让"躲回阵营"变得合理。
fn bomb_cells(obs: &Observation) -> HashSet<Coord> {
    let mut cells = HashSet::new();
    for bomb in &obs.bombs {
        let radius = i32::from(bomb.radius);
        for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            for step in 0..=radius {
                let cell = Coord::new(bomb.pos.x + dx * step, bomb.pos.y + dy * step);
                if !obs.map.in_bounds(cell.x, cell.y) {
                    continue;
                }
                if step > 0 && obs.map.terrain_at(cell.x, cell.y).is_some_and(|t| t.blocks_sight())
                {
                    break;
                }
                if obs.map.in_any_base(cell.x, cell.y).is_none() {
                    cells.insert(cell);
                }
            }
        }
    }
    cells
}

/// 选一步走向 `goals`，并带上避让/反横跳的排序。
///
/// 排序键（越小越好）：
/// 1. **是否走回上一格**（走回上一格排在最后，但不禁止——被堵死时回头是唯一出路）；
/// 2. **危险格计数**（只有 `cautious` 才计入：携带者 / 1 HP 单位）；
/// 3. `Direction::ALL` 的下标（固定顺序，保证同 `Observation` 决策确定）。
///
/// 只走"严格更近"的步；`allow_sidestep` 为真时允许走"等距"的横移（用于脱困）。
/// 第一项与第二项的顺序刻意做成"先躲危险、再避免回头"：被敌人瞄着的时候，
/// 回头一步远比挨一发划算。
fn choose_step(
    obs: &Observation,
    unit: &ObsUnit,
    plan: &UnitPlan,
    goals: &[Coord],
    occupied: &HashSet<Coord>,
    reserved: &HashSet<Coord>,
    threat: &HashSet<Coord>,
    bombs: &HashSet<Coord>,
    prev: Option<Coord>,
    cautious: bool,
    allow_sidestep: bool,
) -> Option<Direction> {
    let empty: HashSet<Coord> = HashSet::new();
    let field = bfs_dist_field(&obs.map, obs.team, goals, &empty);
    let current = field.get(unit.pos)?;
    let legal = plan.legal_moves(obs, occupied, reserved);

    // 谨慎单位（携带者 / 1 HP）：在所有**最短步数**路径里，全局挑累计危险最小的那条。
    // 旧逻辑只看下一步格子的危险，可能为了避开眼前一格走进后面连续两三格的枪口。
    let risk_cost = |pos: Coord| -> i32 {
        if cautious {
            i32::from(threat.contains(&pos)) * THREAT_AVOID_WEIGHT
                + i32::from(bombs.contains(&pos)) * BOMB_AVOID_WEIGHT
        } else {
            0
        }
    };
    let safe_cost = if cautious && current > 0 {
        let width = obs.map.width as i32;
        let height = obs.map.height as i32;
        let size = (width * height) as usize;
        let mut cells: Vec<(u32, usize, Coord)> = Vec::new();
        let mut max_dist = 0u32;
        for y in 0..height {
            for x in 0..width {
                let pos = Coord::new(x, y);
                if let Some(d) = field.get(pos) {
                    max_dist = max_dist.max(d);
                    cells.push((d, (y * width + x) as usize, pos));
                }
            }
        }
        cells.sort_unstable_by_key(|(d, idx, _)| (*d, *idx));
        let mut cost = vec![i32::MAX / 4; size];
        for &(d, idx, pos) in &cells {
            if d == 0 {
                cost[idx] = 0;
                continue;
            }
            let mut best = i32::MAX / 4;
            for dir in Direction::ALL {
                let next = pos.step(dir);
                if field.get(next) != Some(d - 1) {
                    continue;
                }
                let nx = next.x;
                let ny = next.y;
                if nx < 0 || ny < 0 || nx >= width || ny >= height {
                    continue;
                }
                let nidx = (ny * width + nx) as usize;
                let candidate = cost[nidx].saturating_add(risk_cost(next));
                if candidate < best {
                    best = candidate;
                }
            }
            cost[idx] = best;
        }
        Some(cost)
    } else {
        None
    };

    let mut best: Option<((i32, bool, usize), Direction)> = None;
    let mut sidestep: Option<((i32, bool, usize), Direction)> = None;
    for (index, dir) in legal.iter().enumerate() {
        let next = plan.planned_pos().step(*dir);
        let Some(distance) = field.get(next) else {
            continue;
        };
        let risk = if let Some(cost) = &safe_cost {
            if next.x < 0 || next.y < 0 || next.x >= obs.map.width as i32 || next.y >= obs.map.height as i32 {
                continue;
            }
            let nidx = (next.y * obs.map.width as i32 + next.x) as usize;
            cost[nidx].saturating_add(risk_cost(next))
        } else if cautious {
            // 炸弹比普通攻击更疼（2 点），所以权重更高。
            i32::from(threat.contains(&next) as u8) * THREAT_AVOID_WEIGHT
                + i32::from(bombs.contains(&next) as u8) * BOMB_AVOID_WEIGHT
        } else {
            0
        };
        let backwards = prev.is_some_and(|p| p == next);
        let key = (risk, backwards, index);
        if distance < current {
            if best.is_none_or(|(best_key, _)| key < best_key) {
                best = Some((key, *dir));
            }
        } else if allow_sidestep && distance == current {
            if sidestep.is_none_or(|(best_key, _)| key < best_key) {
                sidestep = Some((key, *dir));
            }
        }
    }
    best.or(sidestep).map(|(_, dir)| dir)
}

/// 从本 tick 可打到的敌人里挑一个目标。
///
/// 优先级：**敌方携带者**（打死掉旗 = 直接抹掉对方一分）> **1 HP**（一击必杀）>
/// 离得近 > ID 小（确定性）。距离用本 tick 规划后的位置算，因为攻击在移动之后结算。
fn choose_attack_target(plan: &UnitPlan, obs: &Observation) -> Option<EntityId> {
    let mut best: Option<((u8, u8, u8, i32, EntityId), EntityId)> = None;
    for target in plan.legal_attack_targets_relaxed(obs) {
        let Some(enemy) = obs.me(target) else {
            continue;
        };
        let distance = plan.planned_pos().manhattan(enemy.pos);
        // 移动结算在攻击之前：目标只要向外挪一格，planned distance 3 的射击就会落空。
        // 所以把「距离 ≤ 2 的可靠命中」排在不可靠射击之前；没有可靠目标时仍照打（赌它不跑）。
        let unreliable = u8::from(distance > 2);
        let priority = if enemy.carrying_flag.is_some() {
            0
        } else if enemy.hp <= 1 {
            1
        } else {
            2
        };
        let key = (
            unreliable,
            priority,
            enemy.hp,
            distance,
            target,
        );
        if best.is_none_or(|(best_key, _)| key < best_key) {
            best = Some((key, target));
        }
    }
    best.map(|(_, target)| target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_support::{
        count_event, count_illegal, obs_unit, observation, replay_jsonl, run_match, test_map,
    };
    use crate::{register_all, AI_VANGUARD};
    use protocol::{FlagView, GameEvent};

    #[test]
    fn vanguard_is_registered_and_plays_full_match() {
        let registry = register_all();
        assert!(registry.contains(AI_VANGUARD), "vanguard 必须在注册表里");
        for seed in [0xA100_0001u64, 0xA100_0002, 0xA100_0003] {
            let outcome = run_match(AI_VANGUARD, 2, seed, false);
            assert!(outcome.result.scores.iter().all(|s| *s >= 0));
        }
    }

    #[test]
    fn bomb_cells_uses_bomb_view_radius_and_does_not_hardcode_fuse() {
        use protocol::BombView;

        let map = test_map(15, 15, &[0u8; 225], Vec::new());
        let mut obs = observation(map, Vec::new(), Vec::new());
        obs.bombs = vec![BombView {
            id: 1,
            pos: Coord::new(7, 7),
            team: 1,
            timer: 2,
            radius: 3,
        }];
        let cells = bomb_cells(&obs);
        assert!(cells.contains(&Coord::new(10, 7)), "半径 3 必须覆盖距离 3 的格");
        assert!(cells.contains(&Coord::new(7, 4)));

        obs.bombs[0].radius = 2;
        let cells = bomb_cells(&obs);
        assert!(!cells.contains(&Coord::new(10, 7)));
        assert!(cells.contains(&Coord::new(9, 7)));

        obs.bombs[0].timer = 5;
        assert!(bomb_cells(&obs).contains(&Coord::new(9, 7)));
    }

    #[test]
    fn vanguard_keeps_illegal_actions_bounded() {
        // vanguard 刻意提交「移动后同 tick 攻击」，跨队抢格导致移动失败时会产生少量非法动作；
        // 这是用日志噪音换实质伤害的设计选择。这里只设回归上限（实测 3 局约 77 次）。
        let mut total = 0;
        for seed in [0xB000_0001u64, 0xB000_0002, 0xB000_0003] {
            total += count_illegal(&run_match(AI_VANGUARD, 2, seed, true));
        }
        assert!(total <= 150, "vanguard 的非法动作过多：{total}");
    }

    #[test]
    fn vanguard_is_reproducible_with_same_seed() {
        let first = run_match(AI_VANGUARD, 2, 0xC000_0001, true);
        let second = run_match(AI_VANGUARD, 2, 0xC000_0001, true);
        assert_eq!(
            replay_jsonl(&first),
            replay_jsonl(&second),
            "同 seed 的回放必须逐字节一致"
        );
    }

    #[test]
    fn vanguard_actually_scores() {
        let outcome = run_match(AI_VANGUARD, 2, 0xD000_0001, true);
        let scores = count_event(&outcome, |event| matches!(event, GameEvent::Score { .. }));
        assert!(scores > 0, "整局一次都没得分，说明流水线没跑起来");
    }

    #[test]
    fn vanguard_handles_three_teams() {
        for seed in [0xE100_0001u64, 0xE100_0002] {
            let outcome = run_match(AI_VANGUARD, 3, seed, false);
            assert_eq!(outcome.result.scores.len(), 3);
        }
    }

    #[test]
    fn vanguard_bodyblocks_flag_instead_of_picking_under_fire() {
        // 9×5 全空地：0 队单位站在旗上，敌人在曼哈顿距离 3 且有视线 → 拾旗会被打。
        // 正确行为：不提交 PickFlag，而是站在旗格上反击（占住旗格让敌人也拿不到）。
        let map = test_map(9, 5, &[0u8; 45], Vec::new());
        let unit = obs_unit(1, 0, 3, 2, 2);
        let enemy = obs_unit(2, 1, 6, 2, 2);
        let flag = FlagView {
            id: 7,
            pos: Coord::new(3, 2),
            carrier: None,
        };
        let obs = observation(map, vec![unit, enemy], vec![flag]);
        let mut ai = VanguardAi::new(1);
        let actions = ai.decide(&obs);
        assert!(
            !actions
                .commands
                .iter()
                .any(|command| matches!(command.action, Action::PickFlag)),
            "被敌人火力覆盖时不应拾旗"
        );
        assert!(
            actions
                .commands
                .iter()
                .any(|command| matches!(command.action, Action::Attack(2))),
            "占旗时应反击威胁"
        );
    }

    #[test]
    fn vanguard_moves_into_range_and_attacks_same_tick() {
        // 距离 4 的敌人：先向右一步进入射程 3，同 tick 提交攻击（引擎结算顺序：移动 → 攻击）。
        let map = test_map(9, 5, &[0u8; 45], Vec::new());
        let unit = obs_unit(1, 0, 1, 2, 2);
        let enemy = obs_unit(2, 1, 5, 2, 2);
        let obs = observation(map, vec![unit, enemy], Vec::new());
        let mut ai = VanguardAi::new(1);
        let actions = ai.decide(&obs);
        assert!(
            actions
                .commands
                .iter()
                .any(|command| matches!(command.action, Action::Move(_))),
            "应朝目标移动"
        );
        assert!(
            actions
                .commands
                .iter()
                .any(|command| matches!(command.action, Action::Attack(2))),
            "移动后应同 tick 攻击"
        );
    }
}
