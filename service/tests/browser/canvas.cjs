// Works the app in a browser as people do, with mouse and keyboard. Where things are on the canvas is told by a build with the feature
// `browser-tests`, by the same names that the tests of the app on a computer go by.

const pause = (ms) => new Promise((r) => setTimeout(r, ms));

class Canvas {
  constructor(page) {
    this.p = page;
    page.canvas = this;
    this.problems = [];
    // the browser only tells of its window for files if somebody listened before
    page.on('filechooser', () => {});
    page.on('pageerror', (e) => this.problems.push(String(e)));
    page.on('console', (m) => m.type() === 'error' && this.problems.push(`${m.text()} (${m.location().url})`));
  }

  /** What the browser complained about. egui has two styles in elements, for something that isn't used, and the page refuses those. That a new
      diagram was opened may be told before the server has it, which is only for counting. */
  wrong() {
    return this.problems.filter((p) => !p.includes('Applying inline style') && !/404 .*\/views\)/.test(p) && !this.expected?.test(p));
  }

  /** What's on the screen now: what can be clicked, and what's on the diagram. */
  async seen() {
    return this.p.evaluate(() => {
      const s = window.excalipanelSeen;
      return s ? JSON.parse(s()) : { nodes: [], app: null };
    });
  }

  async until(what, f, ms = 15000) {
    const end = Date.now() + ms;
    let last;
    for (;;) {
      last = await this.seen();
      const r = last.app && (await f(last));
      if (r) return r;
      if (Date.now() > end) {
        const labels = [...new Set(last.nodes.map((n) => n.label || n.value).filter(Boolean))].join(' | ');
        throw new Error(`waited in vain for ${what}\n${process.env.ALL ? `there is: ${labels}\n` : ''}${JSON.stringify({ ...last.app, elements: undefined })}\n${this.wrong().join('\n')}`);
      }
      await pause(60);
    }
  }

  /** A place on the page of something with this name. Exact names come first, then what begins so. */
  find(s, label, o = {}) {
    const fits = s.nodes.filter((n) => (!o.role || n.role === o.role || (o.role === 'TextInput' && n.role === 'MultilineTextInput')) && n.rect[2] > 0 && n.rect[3] > 0);
    const name = (n) => n.label ?? n.value ?? '';
    let all = fits.filter((n) => name(n) === label);
    if (!all.length && !o.exact) all = fits.filter((n) => name(n).startsWith(label));
    if (!all.length && !o.exact) all = fits.filter((n) => name(n).includes(label));
    if (o.left) all.sort((a, b) => a.rect[0] - b.rect[0]);
    if (o.right) all.sort((a, b) => b.rect[0] - a.rect[0]);
    if (o.high) all.sort((a, b) => a.rect[1] - b.rect[1]);
    if (o.low) all.sort((a, b) => b.rect[1] - a.rect[1]);
    return all[o.nth ?? 0];
  }

  async at(label, o = {}) {
    const n = await this.until(label, (s) => this.find(s, label, o));
    return { x: (n.rect[0] + n.rect[2] / 2), y: (n.rect[1] + n.rect[3] / 2), n };
  }

  async size() {
    return this.p.viewportSize() ?? this.p.evaluate(() => ({ width: innerWidth, height: innerHeight }));
  }

  /** Turns the wheel over a list until something in it can be clicked. */
  async reach(label, o = {}) {
    let last, wheeled, still = 0;
    for (let i = 0; i < 60; i++) {
      const { x, y, n } = await this.at(label, o);
      // what's around it may still find its place
      if (!last || last.x !== x || last.y !== y) {
        last = { x, y };
        await pause(90);
        continue;
      }
      const low = o.bottom ?? (await this.size()).height - 40;
      // what doesn't go along with the wheel isn't in a list
      if ((y > 80 || o.top) && y < low || still > 2) return { x, y, n };
      still = wheeled === y ? still + 1 : 0;
      wheeled = y;
      await this.p.mouse.move(Math.min(Math.max(x, 60), (await this.size()).width - 60), 500);
      await this.p.mouse.wheel(0, y <= 80 ? -120 : 120);
      await this.rest();
      await pause(100);
    }
    throw new Error(`${label} can't be reached`);
  }

  async has(label, o = {}) {
    return Boolean(this.find(await this.seen(), label, o));
  }

  async gone(label, o = {}) {
    await this.until(`${label} to go`, (s) => !this.find(s, label, o));
  }

  /** Lets the app draw what came of it, however long that takes. */
  async rest() {
    await this.p.evaluate(() => new Promise((r) => (document.hidden ? r() : requestAnimationFrame(() => requestAnimationFrame(r)))));
    await pause(80);
  }

  async click(label, o = {}) {
    const { x, y } = await this.reach(label, o);
    await this.p.mouse.move(x, y);
    await pause(40);
    await this.p.mouse.click(x, y, { button: o.button ?? 'left', clickCount: o.count ?? 1 });
    await this.rest();
  }

  /** Something on the diagram, by the text in it. */
  async element(text, f = (e) => e.text === text) {
    return this.until(`“${text}” on the diagram`, (s) => {
      const t = s.app.elements.find(f);
      return t && { ...t, all: s.app.elements };
    });
  }

  /** The box of an object with this name. */
  async box(name) {
    return this.until(`the box of ${name}`, (s) => {
      const t = s.app.elements.find((e) => e.text?.replaceAll('\n', ' ') === name);
      if (!t) return undefined;
      const [x, y] = [t.rect[0] + t.rect[2] / 2, t.rect[1] + t.rect[3] / 2];
      return s.app.elements.filter((e) => e.part?.object && x > e.rect[0] && y > e.rect[1] && x < e.rect[0] + e.rect[2] && y < e.rect[1] + e.rect[3])
        .sort((a, b) => a.rect[2] * a.rect[3] - b.rect[2] * b.rect[3])[0];
    });
  }

  /** A place in it, from its top left corner to its bottom right one. */
  async spot(name, x = 0.5, y = 0.5) {
    const { rect: r } = await this.box(name);
    return [r[0] + r[2] * x, r[1] + r[3] * y];
  }

  async select(name, o = {}) {
    const [x, y] = await this.spot(name, 0.5, 0.12);
    if (o.more) await this.p.keyboard.down('Shift');
    await this.p.mouse.move(x, y);
    await pause(30);
    await this.p.mouse.click(x, y);
    if (o.more) await this.p.keyboard.up('Shift');
    await this.rest();
  }

  async drag(from, to, o = {}) {
    await this.p.mouse.move(...from);
    await pause(30);
    await this.p.mouse.down({ button: o.button ?? 'left' });
    for (let i = 1; i <= 6; i++) {
      await this.p.mouse.move(from[0] + ((to[0] - from[0]) * i) / 6, from[1] + ((to[1] - from[1]) * i) / 6);
      await pause(25);
    }
    if (!o.hold) await this.p.mouse.up({ button: o.button ?? 'left' });
    await this.rest();
  }

  async press(keys) {
    await this.p.keyboard.press(keys);
    await this.rest();
  }

  /** Waits until there's somewhere to write, as people do. */
  async type(text) {
    await this.until('somewhere to write', () => this.p.evaluate(() => document.activeElement instanceof HTMLInputElement));
    await this.p.keyboard.type(text, { delay: 12 });
    await this.rest();
  }

  /** Puts a text into a field in place of what's there. */
  async write(label, text, o = {}) {
    await this.click(label, { role: 'TextInput', ...o });
    await this.p.keyboard.press('Control+a');
    await pause(40);
    await this.type(text);
  }

  /** Types a part of what's wanted in a list with a search. */
  async choose(label, what) {
    await this.click(label, { role: 'ComboBox', right: true });
    await this.type(what);
    await this.press('Enter');
  }

  /** What's written somewhere. */
  async says(text) {
    return this.until(`“${text}”`, (s) => s.nodes.some((n) => (n.label ?? '').includes(text) || (n.value ?? '').includes(text)));
  }

  /** All is sent, and nothing is on its way. */
  async quiet() {
    return this.until('all to be sent', (s) => s.app.link === 'Online' && s.app.unsent === 0);
  }

  async shot(path) {
    await pause(350);
    await this.p.screenshot({ path });
  }
}

module.exports = { Canvas, pause };
