// What people do with the app in a browser, by mouse and keyboard, and what the server has after that. `editing_in_a_browser.rs` starts it.
// Each of these begins with a landscape of its own. The names in `replays` are the tests of the app on a computer that it does again, as
// far as they can be done from the outside: what only looks into the app's memory, or needs a file on the computer, isn't.
//
//   node editing.cjs <input> [folder for pictures]

const fs = require('fs');
const path = require('path');
const assert = require('assert');
const { chromium } = require('playwright');
const { Canvas, pause } = require('./canvas.cjs');

const input = JSON.parse(fs.readFileSync(process.argv[2]));
const shots = process.argv[3];
const only = process.env.ONLY;

const scenarios = [];
const scenario = (name, replays, f) => scenarios.push({ name, replays, f });

const control = async (v) => {
  const r = await fetch(input.control, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(v) });
  assert(r.ok, `${JSON.stringify(v)}: ${r.status}`);
  return r.json();
};

/** Asks the server as somebody, without the page. */
const api = async (who, method, at, body) => {
  const r = await fetch(`${input.address}/api${at}`, { method, headers: { authorization: 'Bearer ' + input[who].token, 'content-type': 'application/json' }, body: body && JSON.stringify(body) });
  assert(r.ok, `${method} ${at}: ${r.status} ${await r.clone().text()}`);
  return r.headers.get('content-type')?.includes('json') ? r.json() : r.text();
};

const values = (o) => Object.values(o ?? {});
const named = (all, name) => values(all).find((x) => x.name === name);

/** A landscape, and whoever has it open. */
class Place {
  constructor(browser, id) {
    this.browser = browser;
    this.id = id;
  }

  /** What the server has. */
  async project() {
    return (await api('ann', 'GET', `/landscapes/${this.id}/project`)).project;
  }

  async model() {
    return (await this.project()).model;
  }

  /** The server has it, and nothing more is on its way. */
  async has(c, what, f, ms = 12000) {
    const end = Date.now() + ms;
    for (;;) {
      const p = await this.project();
      const r = f(p.model, p);
      if (r) {
        await c.quiet();
        return r;
      }
      if (Date.now() > end) {
        const { elements, ...now } = (await c.seen()).app;
        throw new Error(`the server doesn't have ${what}. The page says ${JSON.stringify(now)}`);
      }
      await pause(120);
    }
  }

  async context(who, o = {}) {
    // pictures are for screens with twice the dots
    if (shots) o = { deviceScaleFactor: 2, ...o };
    const x = await this.browser.newContext({ viewport: { width: 1500, height: 900 }, acceptDownloads: true, reducedMotion: 'reduce', ...o });
    // only a real screen has the size of what's drawn right by itself, and not one that's made up for a test
    if (o.deviceScaleFactor) await x.addInitScript(() => delete ResizeObserverEntry.prototype.devicePixelContentBoxSize);
    await x.addCookies([{ name: 'excalipanel-session', value: input[who].token, url: o.address ?? input.address, httpOnly: true, sameSite: 'Lax' }]);
    return x;
  }

  async open(who = 'ann', o = {}) {
    const x = o.context ?? (await this.context(who, o));
    const p = await x.newPage();
    const c = new Canvas(p);
    await p.goto(`${o.address ?? input.address}/edit/${this.id}${o.rest ?? ''}`);
    await c.until('the landscape', (s) => s.app.link === 'Online' && s.app.diagram, 60000);
    await pause(300);
    if (o.diagram) await this.show(c, o.diagram);
    return c;
  }

  /** Goes to a diagram by the panel at the side. */
  async show(c, name) {
    const s = await c.seen();
    if (s.app.diagram === name && !s.app.page) return;
    const there = (ms) => c.until(name, (s) => s.app.diagram === name && !s.app.page, ms);
    await c.click(name, { role: 'Button', exact: true, right: true, low: true });
    // the list moves down when there's something new to tell, which can be just then
    await there(4000).catch(async () => {
      await c.press('Escape');
      await c.click(name, { role: 'Button', exact: true, right: true, low: true });
      await there();
    });
    await pause(150);
  }

  async page(c, name) {
    await c.click(name, { role: 'Button', exact: true, right: true });
    await pause(150);
  }
}

const shot = async (c, name) => {
  if (shots) await c.shot(path.join(shots, name + '.png'));
};

/** Draws a line between two objects, and says what it stands for. */
const connect = async (c, a, b, name) => {
  await c.press('Escape');
  await c.press('a');
  await c.drag(await c.spot(a, 0.5, 0.15), await c.spot(b, 0.5, 0.15));
  await c.type(name);
  await c.press('Enter');
};

/** Drags an object from the bar at the bottom onto the diagram, and names it. */
const add = async (c, kind, name, to) => {
  const { x, y } = await c.reach(kind, { role: 'Button', low: true, exact: true, bottom: 890 });
  await c.drag([x, y], to);
  await c.type(name);
  await c.press('Enter');
  await c.press('Escape');
  await c.box(name);
};

const rename = async (c, from, to) => {
  await c.press('Escape');
  await c.select(from);
  await c.write('Name', to);
  await c.press('Enter');
  await c.press('Escape');
};

const with_all = { scenario, api, control, values, named, shot, connect, add, rename, input, assert, pause };
require('./editing/model.cjs')(with_all);
require('./editing/work.cjs')(with_all);
require('./editing/browser.cjs')(with_all);
require('./editing/boards.cjs')(with_all);

/** A test that isn't there any more, or never was, can't be done again. */
const root = path.join(__dirname, '../../..');
const tests = ['tests', 'service/tests'].flatMap((d) => fs.readdirSync(path.join(root, d)).filter((f) => f.endsWith('.rs')).map((f) => fs.readFileSync(path.join(root, d, f), 'utf8'))).join('\n');
for (const t of scenarios.flatMap((s) => s.replays)) assert(tests.includes(`\nfn ${t}()`), `there's no test ${t}`);

(async () => {
  const browser = await chromium.launch();
  const failed = [];
  let n = 0;
  for (const s of scenarios) {
    if (only && !only.split(',').some((w) => s.name.includes(w))) continue;
    n += 1;
    const began = Date.now();
    const id = await control({ do: 'landscape', name: 'Checkout example' });
    const place = new Place(browser, id);
    try {
      await s.f(place);
      for (const x of browser.contexts()) {
        for (const p of x.pages()) {
          const c = p.canvas;
          if (c) assert.deepEqual(c.wrong(), []);
        }
      }
      console.log(`  ${s.name} (${((Date.now() - began) / 1000).toFixed(1)} s)${s.replays.length ? ': ' + s.replays.join(', ') : ''}`);
    } catch (e) {
      failed.push(s.name);
      console.error(`FAILED ${s.name}\n${e.stack}`);
      let i = 0;
      for (const x of browser.contexts()) {
        for (const p of x.pages()) await p.screenshot({ path: path.join(path.dirname(process.argv[2]), `failed-${s.name.replaceAll(' ', '-')}-${i++}.png`) }).catch(() => {});
      }
      console.error(`pictures are in ${path.dirname(process.argv[2])}`);
      await control({ do: 'mend' });
    }
    for (const x of browser.contexts()) await x.close();
  }
  await browser.close();
  console.log(`${n - failed.length} of ${n} are fine`);
  if (failed.length || !n) process.exit(1);
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
