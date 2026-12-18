#!/usr/bin/env node
/*
 * webui/tests/node_tests.js —— WebUI 纯前端模块的 Node 回归测试（不依赖浏览器/构建）。
 * 运行：node webui/tests/node_tests.js
 *
 * 覆盖：U04 地图尺寸上限、U11 加载错误状态、U12 键盘表单豁免、U13 畸形 query、
 *       U14 未知事件原型键、U15 爆炸高亮半径裁剪、U30 偶数尺寸中心区坐标。
 */

'use strict';
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.resolve(__dirname, '..');
const failures = [];
function check(cond, message) {
  if (!cond) { failures.push(message); process.stderr.write('FAIL: ' + message + '\n'); }
}
function section(name) { process.stdout.write('.. ' + name + '\n'); }

// ---- 最小 DOM / Canvas 桩：让 main.js 的 boot() 与 render() 能在 Node 下运行 ----
function makeElement(id) {
  const children = [];
  const el = {
    id: id || '',
    tagName: 'DIV',
    hidden: false,
    className: '',
    textContent: '',
    value: '',
    max: '',
    disabled: false,
    checked: false,
    style: { setProperty() {} },
    classList: { add() {}, remove() {}, toggle() {} },
    children: children,
    parentElement: null,
    listeners: {},
    get firstChild() { return children.length ? children[0] : null; },
    appendChild(child) { children.push(child); return child; },
    removeChild(child) { const i = children.indexOf(child); if (i >= 0) children.splice(i, 1); return child; },
    addEventListener(evt, fn) { (this.listeners[evt] = this.listeners[evt] || []).push(fn); },
    setAttribute() {},
    querySelectorAll() { return []; },
    getBoundingClientRect() { return { width: 800, height: 600, left: 0, top: 0 }; },
    getContext() { return makeCtx(this); },
  };
  return el;
}

const ctxRecord = { arcs: [], fillRects: [] };
function makeCtx() {
  const ctx = {
    fillStyle: '', strokeStyle: '', lineWidth: 1, globalAlpha: 1,
    font: '', textAlign: '', textBaseline: '',
    setTransform() {}, save() {}, restore() {}, beginPath() {}, closePath() {},
    moveTo() {}, lineTo() {}, quadraticCurveTo() {}, stroke() {}, fill() {},
    strokeRect() {}, fillText() {}, setLineDash() {},
    fillRect(x, y, w, h) { ctxRecord.fillRects.push({ x: x, y: y, w: w, h: h }); },
    arc(x, y, r) { ctxRecord.arcs.push({ x: x, y: y, r: r }); },
    measureText() { return { width: 10 }; },
  };
  return ctx;
}

const elements = {};
const documentStub = {
  readyState: 'complete',
  title: '',
  activeElement: null,
  getElementById(id) {
    if (!elements[id]) elements[id] = makeElement(id);
    return elements[id];
  },
  createElement() { return makeElement(''); },
  addEventListener() {},
};

global.window = global;
global.document = documentStub;
global.location = { search: '' };
global.devicePixelRatio = 1;
global.addEventListener = function () {};
global.requestAnimationFrame = function () { return 0; };
global.setTimeout = function () { return 0; };
global.clearTimeout = function () {};

for (const file of ['core.js', 'parser.js', 'state.js', 'render.js', 'log.js', 'controls.js', 'main.js']) {
  const full = path.join(ROOT, 'js', file);
  vm.runInThisContext(fs.readFileSync(full, 'utf8'), { filename: full });
}
const QFR = global.QFR;

function makeInit(mapOverrides, teams) {
  const map = Object.assign({ width: 15, height: 15, map_gen_version: 1, terrain: Array(225).fill(0) }, mapOverrides || {});
  const init = {
    type: 'init', engine_version: 1, rules_version: 2, map_gen_version: 1, map: map,
    teams: teams || [
      { team_id: 0, ai_name: 'a', base_x: 1, base_y: 1 },
      { team_id: 1, ai_name: 'b', base_x: 11, base_y: 11 },
    ],
    max_ticks: 10, flag_spawn_interval: 5, center_radius: 4, seed: 1,
  };
  return init;
}
function makeReplayText(initOverrides, events, frameOverrides, mapOverrides) {
  const init = makeInit(mapOverrides, undefined);
  if (initOverrides) {
    for (const k of Object.keys(initOverrides)) {
      if (k === 'map') Object.assign(init.map, initOverrides.map);
      else init[k] = initOverrides[k];
    }
  }
  const frame = Object.assign({
    type: 'frame', tick: 1, scores: [0, 0], units: [], flags: [], bombs: [], events: events || [],
  }, frameOverrides || {});
  const end = {
    type: 'end', match_index: 0, seed: 1, map_gen_version: 1, ticks: 1,
    scores: [0, 0], kills: [0, 0], deaths: [0, 0], winner: null, ai_names: ['a', 'b'],
  };
  return [init, frame, end].map(o => JSON.stringify(o)).join('\n') + '\n';
}

// ---- U04：地图尺寸整数/范围/上限校验，超限回退 15×15 并告警 ----
section('U04 parser init size validation');
{
  const cases = [
    { width: 100000, height: 100000, terrain: [] },
    { width: 2.5, height: 2, terrain: [] },
    { width: 0, height: 5, terrain: [] },
    { width: -3, height: 5, terrain: [] },
    { width: '20', height: 20, terrain: [] },
    { width: 65535, height: 100, terrain: [] },
  ];
  for (const c of cases) {
    const t0 = Date.now();
    const parsed = QFR.parser.parseText(makeReplayText(null, [], null, c));
    const elapsed = Date.now() - t0;
    check(parsed.init.map.width === 15 && parsed.init.map.height === 15,
      'U04 bad size ' + JSON.stringify(c) + ' 应回退 15×15，得到 ' + parsed.init.map.width + 'x' + parsed.init.map.height);
    check(parsed.init.map.terrain.length === 225, 'U04 fallback terrain 长度应为 225');
    check(parsed.warnings.some(w => /地图尺寸/.test(w.text)),
      'U04 bad size 应产生地图尺寸告警');
    check(elapsed < 1000, 'U04 畸形尺寸解析不应卡死，耗时 ' + elapsed + 'ms');
  }
  const ok = QFR.parser.parseText(makeReplayText(null, [], null, { width: 20, height: 10, terrain: Array(200).fill(0) }));
  check(ok.init.map.width === 20 && ok.init.map.height === 10, 'U04 合法尺寸 20×10 应保留');
  check(!ok.init.map.sizeIssue, 'U04 合法尺寸不应有 sizeIssue');
}

// ---- U13：QFR.query 对畸形 key/value 不抛异常 ----
section('U13 core.query malformed encoding');
{
  global.location = { search: '?%E0%A4%A=1&replay=../samples/demo_2p.jsonl' };
  let v = null, err = null;
  try { v = QFR.query('replay'); } catch (e) { err = e; }
  check(err === null, 'U13 畸形 key 不应抛异常：' + err);
  check(v === '../samples/demo_2p.jsonl', 'U13 应跳过畸形 key 并解析后续参数，得到 ' + v);
  global.location = { search: '?replay=%E0%A4%A' };
  try { v = QFR.query('replay'); } catch (e) { err = e; }
  check(err === null && v === '%E0%A4%A', 'U13 畸形 value 应回退原串');
  global.location = { search: '' };
}

// ---- U14：未知事件类型不因原型链键抛错/误渲染 ----
section('U14 log.eventText prototype keys');
{
  const parsed = QFR.parser.parseText(makeReplayText(null, [], null, null));
  QFR.parser.buildUnitTeamIndex(parsed);
  const acc = QFR.parser.createAccessors(parsed);
  const frame = parsed.frames[0];
  for (const t of ['hasOwnProperty', 'toString', 'valueOf', 'constructor', '__proto__', 'weird_new_event']) {
    let r = null, err = null;
    try { r = QFR.log.eventText({ type: t, foo: 1 }, acc, frame); } catch (e) { err = e; }
    check(err === null, 'U14 type=' + t + ' 不应抛异常：' + err);
    check(r && r.unknownType === true && typeof r.text === 'string' && r.text.indexOf(t) >= 0,
      'U14 type=' + t + ' 应按未知事件原样显示');
  }
}

// ---- U12：表单控件聚焦时不抢全局快捷键 ----
section('U12 controls keydown form controls');
{
  let stepped = 0;
  const realStep = QFR.state.step;
  QFR.state.step = function (d) { stepped++; };
  function key(target, key) {
    let prevented = false;
    const ev = { target: target, key: key, preventDefault() { prevented = true; } };
    QFR.controls.onKeyDown(ev);
    return prevented;
  }
  const controls = [
    { tagName: 'INPUT', type: 'number' },
    { tagName: 'INPUT', type: 'text' },
    { tagName: 'INPUT', type: 'range' },
    { tagName: 'INPUT', type: 'radio' },
    { tagName: 'SELECT' },
    { tagName: 'TEXTAREA' },
    { tagName: 'DIV', isContentEditable: true },
  ];
  for (const c of controls) {
    const p = key(c, 'ArrowRight');
    check(p === false && stepped === 0, 'U12 ' + c.tagName + '/' + (c.type || '') + ' 不应拦截 ArrowRight');
  }
  const p = key({ tagName: 'BODY' }, 'ArrowRight');
  check(p === true && stepped === 1, 'U12 非表单焦点时 ArrowRight 应触发步进');
  QFR.state.step = realStep;
}

// ---- U30：偶数尺寸地图中心区按 floor(width/2)/floor(height/2) ----
section('U30 render center for even map');
{
  const map = { width: 20, height: 20, map_gen_version: 1, terrain: Array(400).fill(0) };
  const parsed = QFR.parser.parseText(makeReplayText(null, [], { tick: 1, scores: [0, 0] }, map));
  QFR.state.loadReplay(parsed, 'even');
  ctxRecord.arcs = [];
  const frame = parsed.frames[0];
  QFR.render.render(frame);
  const layout = QFR.render.getLayout();
  const expectedX = layout.originX + Math.floor(20 / 2) * layout.cell + layout.cell / 2;
  const expectedY = layout.originY + Math.floor(20 / 2) * layout.cell + layout.cell / 2;
  const centerArc = ctxRecord.arcs.find(a => Math.abs(a.r - (4 + 0.5) * layout.cell) < 1e-6);
  check(!!centerArc, 'U30 应画出中心区圆弧');
  if (centerArc) {
    check(Math.abs(centerArc.x - expectedX) < 1e-6 && Math.abs(centerArc.y - expectedY) < 1e-6,
      'U30 中心应为 (' + expectedX + ',' + expectedY + ')，实际 (' + centerArc.x + ',' + centerArc.y + ')');
  }
}

// ---- U15：bomb_exploded 异常半径不会无界循环 ----
section('U15 render bomb_exploded huge radius');
{
  const events = [{ type: 'bomb_exploded', bomb: 1, x: 5, y: 5, radius: 1000000000, hit_units: [] }];
  const parsed = QFR.parser.parseText(makeReplayText(null, events, { tick: 1, scores: [0, 0] }, { width: 15, height: 15, terrain: Array(225).fill(0) }));
  QFR.state.loadReplay(parsed, 'huge-radius');
  ctxRecord.fillRects = [];
  const t0 = Date.now();
  QFR.render.render(parsed.frames[0]);
  const elapsed = Date.now() - t0;
  check(elapsed < 500, 'U15 异常半径渲染不应卡死，耗时 ' + elapsed + 'ms');
  check(ctxRecord.fillRects.length < 1000, 'U15 异常半径不应生成大量高亮格：' + ctxRecord.fillRects.length);
}

// ---- U11：加载错误状态机（成功清 banner/__QFR_ERROR__，fatal 设置钩子） ----
section('U11 main load error state');
{
  const valid = makeReplayText(null, [], null, null);
  QFR.app.loadText(valid, 'ok1');
  check(elements.errorBanner.hidden === true, 'U11 成功加载后错误横幅应隐藏');
  check(global.__QFR_ERROR__ === undefined, 'U11 成功加载后 __QFR_ERROR__ 应被清除');

  QFR.loader.failLoad('boom-1');
  check(global.__QFR_ERROR__ === 'boom-1', 'U11 failLoad 应设置 __QFR_ERROR__');
  check(elements.errorBanner.hidden === false, 'U11 failLoad 应显示错误横幅');
  check(elements.errorBanner.textContent.indexOf('boom-1') >= 0 || elements.errorBanner.children.length > 0,
    'U11 错误横幅应有内容');

  QFR.app.loadText(valid, 'ok2');
  check(global.__QFR_ERROR__ === undefined, 'U11 再次成功加载应清除旧 __QFR_ERROR__');
  check(elements.errorBanner.hidden === true, 'U11 再次成功加载应隐藏旧错误横幅');

  QFR.app.loadText('not a replay\n', 'fatal');
  check(typeof global.__QFR_ERROR__ === 'string' && global.__QFR_ERROR__.length > 0,
    'U11 fatal 解析失败应设置 __QFR_ERROR__');
  check(elements.errorBanner.hidden === false, 'U11 fatal 解析失败应显示错误横幅');
  check(global.__QFR_STATUS__ && typeof global.__QFR_STATUS__.error === 'string',
    'U11 fatal 的 __QFR_STATUS__.error 应反映错误');

  QFR.app.loadText(valid, 'ok3');
  check(global.__QFR_ERROR__ === undefined && elements.errorBanner.hidden === true,
    'U11 fatal 后重新成功加载应清除错误状态');
}

if (failures.length) {
  process.stderr.write('\n' + failures.length + ' 个断言失败\n');
  process.exit(1);
}
process.stdout.write('全部 WebUI Node 回归断言通过\n');
process.exit(0);
