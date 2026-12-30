// The guided demo and every button of the built app, in jsdom: no browser needed.
// From the repository root:
//   cargo build --release -p bioreso-app --target wasm32-unknown-unknown
//   wasm-bindgen --target web --no-typescript --out-dir target/dom target/wasm32-unknown-unknown/release/bioreso_app.wasm
//   (cd app/tests/dom && npm ci) && node --experimental-vm-modules app/tests/dom/demo.mjs target/dom
// The canvases stay blank here (jsdom draws nothing); everything else is the real app.
import { JSDOM, VirtualConsole } from 'jsdom';
import vm from 'node:vm';
import fs from 'node:fs';
import path from 'node:path';
import util from 'node:util';

const dir = path.resolve(process.argv[2] || 'target/dom');
const errors = [];
let pass = 0;
const bad = [];
const ok = (name, cond, why = '') => { if (cond) pass++; else bad.push(name + (why ? ' => ' + why : '')); };
const sleep = ms => new Promise(r => setTimeout(r, ms));
// jsdom says so for every canvas and for scrolling; those are not faults of the app.
const harmless = s => /Not implemented/.test(s);

async function boot(url, seed = {}) {
  const vc = new VirtualConsole();
  vc.on('error', (...a) => { const s = a.map(String).join(' '); if (!harmless(s)) errors.push(url + ' console.error ' + s.slice(0, 300)); });
  vc.on('jsdomError', e => { const s = e.message + ' ' + (e.detail || ''); if (!harmless(s)) errors.push(url + ' ' + s.slice(0, 300)); });
  const dom = new JSDOM('<!DOCTYPE html><html lang="uk"><head></head><body><p id="wait">…</p></body></html>',
    { url, pretendToBeVisual: true, runScripts: 'outside-only', virtualConsole: vc });
  const w = dom.window;
  for (const [k, v] of Object.entries(seed)) w.localStorage.setItem(k, v);
  w.TextEncoder ??= util.TextEncoder;
  w.TextDecoder ??= util.TextDecoder;
  w.matchMedia ??= () => ({ matches: false, addEventListener() {}, removeEventListener() {}, addListener() {}, removeListener() {} });
  Object.defineProperty(w.navigator, 'clipboard', { value: { writeText: async t => { w.copied = t; } } });
  // Missing in jsdom; the app scrolls the chosen point into view.
  w.Element.prototype.scrollIntoView ??= function () {};
  w.URL.createObjectURL ??= () => 'blob:test';
  w.URL.revokeObjectURL ??= () => {};
  // The app's own ES modules, evaluated inside the jsdom window.
  const ctx = dom.getInternalVMContext();
  const cache = new Map();
  const mod = p => {
    if (!cache.has(p)) cache.set(p, new vm.SourceTextModule(fs.readFileSync(p, 'utf8'), {
      context: ctx, identifier: 'file://' + p, initializeImportMeta(m) { m.url = 'file://' + p; } }));
    return cache.get(p);
  };
  const glue = mod(path.join(dir, 'bioreso_app.js'));
  await glue.link((spec, ref) => mod(path.resolve(path.dirname(new URL(ref.identifier).pathname), spec)));
  await glue.evaluate();
  // The bytes, and the object around them, must belong to the window's own realm.
  const raw = fs.readFileSync(path.join(dir, 'bioreso_app_bg.wasm'));
  const arg = vm.runInContext('n => ({ module: new Uint8Array(n) })', ctx)(raw.length);
  arg.module.set(raw);
  glue.namespace.initSync(arg);
  await sleep(100);
  return w;
}

const $ = (w, s) => w.document.querySelector(s);
const $$ = (w, s) => [...w.document.querySelectorAll(s)];
const byText = (w, sel, t) => $$(w, sel).find(e => e.textContent.includes(t));
const view = w => $(w, 'main').dataset.view;
const step = w => { const t = $(w, '.tour'); return t ? Number(t.dataset.step) : null; };
const until = async (what, f, ms = 10000) => { const end = Date.now() + ms; while (Date.now() < end) { if (f()) return true; await sleep(25); } bad.push('timed out: ' + what); return false; };

const SEED = { notes: 'REAL NOTES, must stay', lab: 'REAL LAB, must stay', blind: 'REAL BLIND, must stay', lang: 'UK' };
// The language is the person's own choice; the test itself switches it once.
const untouched = (w, keys = Object.keys(SEED)) => keys.every(k => w.localStorage.getItem(k) === SEED[k] || (console.log('changed', k, JSON.stringify(w.localStorage.getItem(k))), false));
const tempClean = w => ['lab', 'notes', 'blind'].every(k => w.sessionStorage.getItem(k) === null);

// 1. The whole demo, by itself, quickly.
async function whole() {
  const w = await boot('http://localhost/?demo=fast', SEED);
  const seen = new Map();
  const facts = { spots: 0, note: false, lung: false, card: false, lit: 0, running: false, stopped: false, confirm: false, untouched: true, skipped: 0 };
  await until('the demo starts', () => $(w, '.tour'), 3000);
  const end = Date.now() + 150000;
  while (Date.now() < end && $(w, '.tour')) {
    const s = step(w);
    if (!seen.has(s)) seen.set(s, { view: view(w), says: $(w, '.tour strong')?.textContent });
    facts.skipped = Number($(w, '.tour').dataset.skipped);
    facts.spots = Math.max(facts.spots, $$(w, '.spots ol li').length);
    facts.note ||= (w.sessionStorage.getItem('notes') || '').includes('Демо: пробна замітка');
    facts.lung ||= !!$(w, '.lung.on');
    facts.card ||= !!$(w, '.card h2, .card h3');
    facts.lit = Math.max(facts.lit, $$(w, '.tour-hit').length);
    facts.running ||= !!$(w, 'button.stop');
    facts.confirm ||= !!byText(w, 'button.go', 'Дозволити старт');
    facts.untouched &&= untouched(w);
    await sleep(40);
  }
  ok('demo ended by itself', !$(w, '.tour'));
  const steps = [...seen.keys()].sort((a, b) => a - b);
  ok('every step shown in turn', steps.length === 26 && steps.every((s, i) => s === i), JSON.stringify(steps));
  ok('no step skipped', facts.skipped === 0, facts.skipped);
  for (const [s, v] of [[2, 'control'], [6, 'control'], [13, 'points'], [18, 'points'], [22, 'breath']])
    ok(`step ${s + 1} on ${v}`, seen.get(s)?.view === v, seen.get(s)?.view);
  ok('captions in Ukrainian', [...seen.values()].every(v => v.says && /[а-яіїєґ]/i.test(v.says)));
  ok('lit up what it pressed', facts.lit === 1, facts.lit);
  ok('calibration reached Confirm', facts.confirm);
  ok('session ran', facts.running);
  ok('two spots recorded', facts.spots === 2, facts.spots);
  ok('point explained', facts.card);
  ok('note saved in the temporary profile', facts.note);
  ok('breathing timer ran', facts.lung);
  ok('own records never touched', facts.untouched);
  ok('own records still there', untouched(w));
  ok('temporary profile wiped', tempClean(w));
  ok('back on the start page', view(w) === 'start', view(w));
  ok('says it is over', ($(w, '.notice')?.textContent || '').includes('Демо завершено'), $(w, '.notice')?.textContent);
  ok('no light left', $$(w, '.tour-hit').length === 0);
}

// 2. Started by its button, paused, stepped, stepped back, left.
async function controls() {
  const w = await boot('http://localhost/', SEED);
  byText(w, 'main button', 'Демо: покажи все сам').click();
  await until('panel', () => $(w, '.tour'));
  ok('starts at step 1', step(w) === 0, step(w));
  ok('Step back disabled at first', byText(w, '.tour button', 'Крок назад').disabled);
  byText(w, '.tour button', 'Пауза').click();
  await sleep(50);
  ok('Pause pressed', byText(w, '.tour button', 'Продовжити')?.getAttribute('aria-pressed') === 'true');
  await sleep(3000);
  ok('paused stays put', step(w) === 0, step(w));
  byText(w, '.tour button', 'Далі').click();
  await sleep(50);
  ok('Next: one step', step(w) === 1, step(w));
  byText(w, '.tour button', 'Далі').click();
  await sleep(50);
  ok('Next pressed the device tab', step(w) === 2 && view(w) === 'control', step(w) + ' ' + view(w));
  byText(w, '.tour button', 'Крок назад').click();
  await sleep(50);
  ok('Step back', step(w) === 1, step(w));
  byText(w, '.tour button', 'Продовжити').click();
  await until('runs again', () => step(w) >= 3, 15000);
  byText(w, '.tour button', 'Вийти з демо').click();
  await sleep(50);
  ok('left the demo', !$(w, '.tour'));
  ok('says it was stopped', ($(w, '.notice')?.textContent || '').includes('Демо зупинено'));
  ok('view put back', view(w) === 'start', view(w));
  ok('records untouched after leaving', untouched(w) && tempClean(w));
  // From the More page, in English.
  byText(w, 'header button', 'Eng').click();
  await sleep(50);
  byText(w, 'nav button', 'More').click();
  await sleep(50);
  byText(w, 'main button', 'Demo: the app shows itself').click();
  await until('panel in English', () => ($(w, '.tour')?.textContent || '').includes('Demo · step 1 of 26'));
  ok('English caption', /This is the demo/.test($(w, '.tour strong').textContent));
  byText(w, '.tour button', 'Leave the demo').click();
  await sleep(50);
  ok('back on More', view(w) === 'more', view(w));
  ok('records untouched (English run)', untouched(w, ['notes', 'lab', 'blind']) && tempClean(w));
}

// 3. Every button on every page is pressed once and nothing breaks.
async function everyButton() {
  const w = await boot('http://localhost/', {});
  const pages = [
    ['start', () => $(w, 'header .name').click()],
    ...[['points', 'Точки'], ['muscles', "М'язи"], ['control', 'Прилад'], ['more', 'Ще']].map(([v, t]) => [v, () => byText(w, 'nav button', t).click()]),
    ...[['lab', 'Щоденник'], ['breath', 'Повільне дихання'], ['base', 'Імпульси']].map(([v, t]) => [v, async () => { byText(w, 'nav button', 'Ще').click(); await sleep(40); byText(w, '.doors button', t).click(); }]),
  ];
  const pressed = new Set(), off = new Set();
  // Hundreds of point buttons do the same thing; a few of each kind are enough.
  const group = b => b.closest('.codes') ? 'point code ' + Math.min([...b.parentNode.children].indexOf(b), 3) : null;
  const name = b => (b.getAttribute('aria-label') || b.textContent).trim().replace(/\s+/g, ' ').slice(0, 60);
  for (const [v, enter] of pages) {
    await enter();
    await sleep(60);
    ok('opened ' + v, view(w) === v, view(w));
    for (let round = 0; round < 300; round++) {
      $$(w, 'details:not([open])').forEach(d => { d.open = true; });
      const all = $$(w, 'header button, main button, .notice button, dialog button');
      all.filter(b => b.disabled).forEach(b => off.add(v + ' / ' + name(b)));
      const key = b => v + ' / ' + (group(b) || name(b));
      const next = all.find(b => !b.disabled && !pressed.has(key(b)) && !(b.closest('header') && v !== 'start'));
      if (!next) break;
      pressed.add(key(next));
      next.click();
      await sleep(25);
      if ($(w, '.tour')) byText(w, '.tour button', 'Вийти з демо').click();
      if (w.document.documentElement.lang !== 'uk') { byText(w, 'header button', 'Укр').click(); await sleep(30); }
      if (view(w) !== v) { await enter(); await sleep(40); }
    }
  }
  for (const k of pressed) off.delete(k);
  console.log(`buttons pressed: ${pressed.size}; never enabled here: ${off.size}`);
  ok('pressed many buttons', pressed.size >= 80, pressed.size);
  ok('no own records made by the demo buttons', tempClean(w));
}

const t0 = Date.now();
for (const [n, f] of [['whole demo', whole], ['demo controls', controls], ['every button', everyButton]]) {
  try { await f(); } catch (e) { bad.push(n + ' CRASH ' + e.stack.split('\n').slice(0, 3).join(' ')); }
}
ok('no errors or panics', errors.length === 0, errors.slice(0, 5).join(' | '));
console.log(`${pass} checks passed, ${bad.length} failed, ${((Date.now() - t0) / 1000).toFixed(0)} s`);
for (const b of bad) console.log('FAIL ' + b);
process.exit(bad.length ? 1 : 0);
