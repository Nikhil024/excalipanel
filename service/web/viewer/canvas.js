// The picture of a diagram, and moving around in it. The picture is drawn by the server as the app draws it. Over it lies a layer of
// this page's own that can be clicked and reached with the keyboard, in the coordinates of the diagram.

import { turnsOf } from './through.js';
import { svg } from './words.js';

// How long a light takes along one line, how long it's away before it starts anew, and how long what it came to stays bright, in ms.
const HOP = 700;
const AWAY = 800;
const FLARE = 600;
// With more lines than this nothing runs, as nobody could follow it.
const MOST_RUNNING = 150;

const LEAST = 0.05;
const MOST = 8;

export function parsePicture(text) {
  const doc = new DOMParser().parseFromString(text, 'image/svg+xml');
  const root = doc.documentElement;
  if (root.nodeName !== 'svg') throw new Error('no picture');
  const [x, y] = (root.getAttribute('data-at') || '0 0').split(' ').map(Number);
  const [, , width, height] = root.getAttribute('viewBox').split(' ').map(Number);
  const paper = root.querySelector(':scope > rect');
  const fill = paper ? paper.getAttribute('fill') : '#ffffff';
  if (paper) paper.remove();
  root.querySelectorAll('a').forEach((a) => {
    a.setAttribute('target', '_blank');
    a.setAttribute('rel', 'noopener noreferrer nofollow');
  });
  return { root: document.adoptNode(root), box: { x, y, width, height }, fill };
}

// The first of the lines that an arrow is drawn with, as a hand-drawn one goes there twice.
const firstLine = (d) => {
  const again = d.indexOf('M', 1);
  return again > 0 ? d.slice(0, again) : d;
};

export class Canvas {
  // `on` has `select(part)`, `enter(part)`, `badge(step)`, `moved()` and `resized()`.
  constructor(stage, on) {
    this.stage = stage;
    this.on = on;
    this.camera = { x: 0, y: 0, zoom: 1 };
    // how much of the stage lies below something else, at the top and at the bottom
    this.covered = { top: 0, bottom: 0 };
    this.fingers = new Map();
    this.root = svg('svg', { class: 'paper', 'aria-hidden': 'false' });
    this.stage.append(this.root);
    this.listen();
    new ResizeObserver(() => this.known && (this.known.width !== this.size.width || this.known.height !== this.size.height) && this.resized()).observe(stage);
  }

  get size() {
    return { width: Math.max(1, this.stage.clientWidth), height: Math.max(1, this.stage.clientHeight) };
  }

  clear() {
    this.root.replaceChildren();
    this.diagram = null;
    this.stage.style.background = '';
  }

  // Shows a picture, with what's known about it: names for its parts, and which of them lead somewhere.
  show(picture, diagram, nameOf) {
    const base = svg('g', { class: 'base', 'aria-hidden': 'true' });
    base.append(...picture.root.childNodes);
    this.box = picture.box;
    this.diagram = diagram;
    this.base = base;
    this.stage.style.background = picture.fill;
    const over = svg('g', { transform: `translate(${-picture.box.x} ${-picture.box.y})` });
    this.root.replaceChildren(base, over);
    this.look();
    this.of = new Map();
    for (const g of base.querySelectorAll('[data-p]')) {
      const k = g.getAttribute('data-p');
      if (!this.of.has(k)) this.of.set(k, []);
      this.of.get(k).push(g);
    }
    this.lines = new Map();
    this.boxes = new Map();
    const layers = ['frames', 'wires', 'nodes', 'marks'].map((c) => svg('g', { class: c }));
    [this.frames, this.wires, this.nodes, this.marks] = layers;
    over.append(...layers);
    const reach = (e, id, name) => {
      e.setAttribute('tabindex', '0');
      e.setAttribute('role', 'button');
      e.setAttribute('aria-label', name);
      e.setAttribute('data-hit', id);
      e.addEventListener('focus', () => {
        if (e.matches(':focus-visible')) this.bring([id]);
      });
    };
    for (const p of diagram.placements) {
      const r = svg('rect', { class: 'hit', x: p.x, y: p.y, width: p.width, height: p.height, rx: Math.min(32, Math.min(p.width, p.height) / 4) });
      reach(r, p.id, nameOf(p));
      (p.frame ? this.frames : this.nodes).append(r);
      this.boxes.set(p.id, { x: p.x, y: p.y, width: p.width, height: p.height, hit: r });
      if (p.into) {
        const g = svg('g', { class: 'into', transform: `translate(${p.x + p.width - 26} ${p.y + p.height - 21})`, 'data-into': p.id, tabindex: 0, role: 'button', 'aria-label': 'Go into ' + nameOf(p) });
        g.append(svg('circle', { r: 13 }), svg('path', { d: 'M-5 0h10M1 -4.500l4.500 4.500l-4.500 4.500' }));
        this.nodes.append(g);
      }
    }
    for (const e of diagram.edges) {
      const drawn = (this.of.get(e.id) || []).find((g) => g.getAttribute('data-r') === 'line');
      const inner = drawn && drawn.querySelector('g');
      const path = inner && inner.querySelector('path');
      if (!path) continue;
      const turn = inner.getAttribute('transform') || '';
      const d = firstLine(path.getAttribute('d'));
      // what points a line out lies right over it, below its name
      const line = svg('path', { d, class: 'line' });
      const at = svg('g', { transform: turn }, line);
      const shine = svg('g', { class: 'shine', mask: drawn.getAttribute('mask') }, at);
      drawn.after(shine);
      const g = svg('g', { class: 'wire' }, svg('g', { transform: `translate(${this.box.x} ${this.box.y}) ${turn}` }, svg('path', { d, class: 'reach' })));
      for (const [event, on] of [['pointerenter', true], ['pointerleave', false]]) g.addEventListener(event, () => shine.classList.toggle('near', on));
      g.addEventListener('focus', () => shine.classList.toggle('focus', g.matches(':focus-visible')));
      g.addEventListener('blur', () => shine.classList.remove('focus'));
      reach(g, e.id, nameOf(e));
      this.wires.append(g);
      const label = (this.of.get(e.id) || []).filter((x) => x.getAttribute('data-r') === 'name');
      this.lines.set(e.id, { hit: g, shine, at, line, label, inner });
      // the name of a line can be clicked too
      for (const n of label) {
        const b = n.getBBox();
        g.append(svg('rect', { class: 'reach-name', x: b.x + this.box.x, y: b.y + this.box.y, width: b.width, height: b.height }));
      }
    }
  }

  // ---------------------------------------------------------------- camera

  // What's at the top left stays there, so that opening something at the side doesn't move what's looked at.
  resized() {
    const { width, height } = this.size;
    if (!this.known || !this.box) return;
    const c = this.camera;
    this.camera = { x: c.x + (width - this.known.width) / 2 / c.zoom, y: c.y + (height - this.known.height) / 2 / c.zoom, zoom: c.zoom };
    this.look();
    this.on.resized();
  }

  look() {
    if (!this.box) return;
    this.known = this.size;
    const { width, height } = this.known;
    const { x, y, zoom } = this.camera;
    const box = [x - width / 2 / zoom - this.box.x, y - height / 2 / zoom - this.box.y, width / zoom, height / zoom];
    this.root.setAttribute('viewBox', box.map((v) => v.toFixed(3)).join(' '));
  }

  set(camera, quietly) {
    const zoom = Math.min(MOST, Math.max(LEAST, camera.zoom));
    // never so far away that nothing is left to come back to
    const { width, height } = this.size;
    const b = this.box || { x: 0, y: 0, width: 1, height: 1 };
    const keep = (v, from, to, room) => Math.min(to + room, Math.max(from - room, v));
    this.camera = {
      x: keep(camera.x, b.x, b.x + b.width, width / 2 / zoom - 40 / zoom),
      y: keep(camera.y, b.y, b.y + b.height, height / 2 / zoom - 40 / zoom),
      zoom,
    };
    this.look();
    if (!quietly) this.on.moved();
  }

  // What's free of the stage, and how far its middle is below that of all of it.
  get free() {
    const { width, height } = this.size;
    const { top, bottom } = this.covered;
    const free = Math.max(80, height - top - bottom);
    return { width, height: free, below: top + free / 2 - height / 2 };
  }

  fit(quietly) {
    if (!this.box) return;
    const { width, height, below } = this.free;
    const b = this.box;
    const zoom = Math.min((width - 16) / b.width, (height - 16) / b.height, 1.25);
    this.set({ x: b.x + b.width / 2, y: b.y + b.height / 2 - below / zoom, zoom }, quietly);
  }

  // Zooms with a point of the page staying where it is.
  zoom(by, at) {
    const { width, height } = this.size;
    const p = at || { x: width / 2, y: height / 2 };
    const c = this.camera;
    const zoom = Math.min(MOST, Math.max(LEAST, c.zoom * by));
    const dx = p.x - width / 2;
    const dy = p.y - height / 2;
    this.set({ x: c.x + dx / c.zoom - dx / zoom, y: c.y + dy / c.zoom - dy / zoom, zoom });
  }

  pan(dx, dy) {
    const c = this.camera;
    this.set({ x: c.x - dx / c.zoom, y: c.y - dy / c.zoom, zoom: c.zoom });
  }

  boxOf(id) {
    const p = this.boxes.get(id);
    if (p) return p;
    const l = this.lines.get(id);
    if (!l) return null;
    const all = [l.inner, ...l.label].map((g) => (g === l.inner ? g.parentNode : g).getBBox());
    const x = Math.min(...all.map((b) => b.x));
    const y = Math.min(...all.map((b) => b.y));
    return { x: x + this.box.x, y: y + this.box.y, width: Math.max(...all.map((b) => b.x + b.width)) - x, height: Math.max(...all.map((b) => b.y + b.height)) - y };
  }

  // Has all of these be in view, and moves no further than it has to.
  bring(ids) {
    const all = ids.map((i) => this.boxOf(i)).filter(Boolean);
    if (!all.length) return;
    const x = Math.min(...all.map((b) => b.x)) - 24;
    const y = Math.min(...all.map((b) => b.y)) - 34;
    const right = Math.max(...all.map((b) => b.x + b.width)) + 24;
    const bottom = Math.max(...all.map((b) => b.y + b.height)) + 24;
    const { width, height, below } = this.free;
    const zoom = Math.min(this.camera.zoom, width / (right - x), height / (bottom - y));
    const [w, h] = [width / 2 / zoom, height / 2 / zoom];
    const near = (v, from, to, half) => Math.max(Math.min(v, from + half), to - half);
    this.set({ x: near(this.camera.x, x, right, w), y: near(this.camera.y + below / zoom, y, bottom, h) - below / zoom, zoom });
  }

  // The same once something at the side took some of the room.
  settle(id) {
    if (this.known.width !== this.size.width || this.known.height !== this.size.height) this.resized();
    this.bring([id]);
  }

  // --------------------------------------------------------------- how it looks

  // `seen` says what's dimmed or gone, `ways` which lines mustn't name what they go through.
  filter({ seen, ways }) {
    for (const [id, l] of this.of) {
      const how = seen.get(id);
      for (const g of l) {
        const via = ways.has(id) && (g.getAttribute('data-r') || '').startsWith('via');
        g.classList.toggle('dim', how === 'dim');
        g.classList.toggle('gone', how === 'gone' || via);
      }
    }
    for (const h of this.root.querySelectorAll('[data-hit], [data-into]')) {
      h.classList.toggle('gone', seen.get(h.getAttribute('data-hit') || h.getAttribute('data-into')) === 'gone');
    }
  }

  select(id) {
    this.root.querySelectorAll('.on').forEach((e) => e.classList.remove('on'));
    const e = this.boxes.get(id)?.hit || this.lines.get(id)?.shine;
    if (e) e.classList.add('on');
  }

  // Points out what a step is about, and which way it goes. Nothing takes it all back.
  light(step, dims) {
    this.root.querySelectorAll('.lit, .heads').forEach((e) => (e.classList.contains('heads') ? e.remove() : e.classList.remove('lit', 'backward', 'forward', 'both')));
    this.base.classList.toggle('veil', !!step && dims);
    if (!step) return;
    for (const id of [...step.placements, ...Object.keys(step.edges)]) (this.of.get(id) || []).forEach((g) => g.classList.add('lit'));
    // at the start and the end that's the whole journey, where frames around all would be too much
    if (step.kind !== 'introduction' && step.kind !== 'conclusion') step.placements.forEach((p) => this.boxes.get(p)?.hit.classList.add('lit'));
    for (const [id, way] of Object.entries(step.edges)) {
      const l = this.lines.get(id);
      if (!l) continue;
      l.shine.classList.add('lit', way);
      const heads = svg('g', { class: 'heads' });
      if (way !== 'backward') heads.append(this.head(l.line, true));
      if (way !== 'forward') heads.append(this.head(l.line, false));
      l.at.append(heads);
    }
  }

  // Lights up what goes through a part, as `through` found it, and has a light run along it. Nothing takes it all back.
  trace(found, part) {
    const key = found && this.base ? JSON.stringify([part, [...found.placements], [...found.edges]]) : '';
    if (key && this.traced?.key === key && this.traced.base === this.base) return;
    cancelAnimationFrame(this.traced?.frame);
    this.traced = null;
    this.root.querySelectorAll('.through, .comes, .far, .light, .flare').forEach((e) => (e.matches('.light, .flare') ? e.remove() : e.classList.remove('through', 'comes', 'far')));
    this.base?.classList.toggle('steps-back', !!key);
    if (!key) return;
    const t = { key, base: this.base, turns: turnsOf(found), lines: [], boxes: [], since: performance.now() + 250 };
    const lit = (id, how) => (this.of.get(id) || []).forEach((g) => g.classList.add(how));
    for (const [id, n] of found.placements) {
      lit(id, 'through');
      const b = this.boxes.get(id);
      if (!b) continue;
      b.hit.classList.add('far');
      b.hit.classList.toggle('comes', n < 0);
      t.boxes.push({ ...b, n });
    }
    for (const [id, h] of found.edges) {
      lit(id, 'through');
      const l = this.lines.get(id);
      if (!l) continue;
      l.shine.classList.add('through', 'far');
      l.shine.classList.toggle('comes', h.step < 0);
      if (h.along !== 'still') t.lines.push({ ...h, l, length: l.line.getTotalLength() });
    }
    this.traced = t;
    if (matchMedia('(prefers-reduced-motion: reduce)').matches || !t.lines.length || t.lines.length > MOST_RUNNING) return;
    const run = (now) => {
      if (this.traced !== t) return;
      this.run(t, now - t.since);
      t.frame = requestAnimationFrame(run);
    };
    t.frame = requestAnimationFrame(run);
  }

  // Where the light is by now, and what it came to just before.
  run(t, now) {
    if (now < 0) return;
    const at = now % (t.turns.length * HOP + AWAY);
    const i = Math.floor(at / HOP);
    if (i !== t.i) {
      t.i = i;
      this.root.querySelectorAll('.light').forEach((e) => e.remove());
      t.now = t.lines.filter((x) => x.step === t.turns[i]).flatMap((x) => (x.along === 'both' ? [false, true] : [x.along === 'back']).map((back) => {
        const tail = Math.min(160, Math.max(30, x.length * 0.45));
        const d = x.l.line.getAttribute('d');
        const parts = [[1, 4], [0.6, 7], [0.3, 10]].map(([k, width]) => [tail * k, svg('path', { d, class: 'tail', 'stroke-width': width })]);
        const head = svg('g', { class: 'head-light' }, svg('circle', { r: 17 }), svg('circle', { r: 8.5 }), svg('circle', { r: 4.6 }));
        x.l.at.append(svg('g', { class: 'light' + (x.step < 0 ? ' comes' : '') }, parts.map((p) => p[1]), head));
        return { ...x, back, parts, head };
      }));
      // what was left at the start of a turn, and what was come to at the end of the one before
      const begins = t.turns[i];
      const ended = t.turns[i - 1];
      const middle = begins === undefined ? ended < 0 : begins >= 0 && !(ended >= 0);
      for (const b of t.boxes.filter((x) => (x.n < 0 && x.n === begins) || (x.n > 0 && x.n === ended) || (x.n === 0 && middle))) {
        const r = svg('rect', { class: 'flare' + (b.n < 0 ? ' comes' : ''), x: b.x, y: b.y, width: b.width, height: b.height, rx: b.hit.getAttribute('rx') });
        r.animate([{ strokeWidth: 5, opacity: 0.9 }, { strokeWidth: 26, opacity: 0 }], { duration: FLARE, easing: 'ease-out' }).onfinish = () => r.remove();
        this.frames.before(r);
      }
    }
    let u = (at % HOP) / HOP;
    u = u * u * (3 - 2 * u);
    for (const x of i < t.turns.length ? t.now : []) {
      const far = u * x.length;
      const p = x.l.line.getPointAtLength(x.back ? x.length - far : far);
      x.head.setAttribute('transform', `translate(${p.x} ${p.y})`);
      for (const [tail, e] of x.parts) {
        const long = Math.min(tail, far);
        const from = x.back ? x.length - far : far - long;
        e.setAttribute('stroke-dasharray', `0 ${from} ${long} ${x.length + 10}`);
      }
    }
  }

  // An arrowhead at an end of a line.
  head(line, atEnd) {
    const n = line.getTotalLength();
    const tip = line.getPointAtLength(atEnd ? n : 0);
    const by = line.getPointAtLength(atEnd ? Math.max(0, n - 14) : Math.min(n, 14));
    const turn = (Math.atan2(tip.y - by.y, tip.x - by.x) * 180) / Math.PI;
    return svg('path', { class: 'head', d: 'M2 0L-14 -7.500L-14 7.500Z', transform: `translate(${tip.x} ${tip.y}) rotate(${turn})` });
  }

  // The numbers of steps where they happen. `marks` is a list of a part with its steps.
  badges(marks, now, seen) {
    this.marks.replaceChildren();
    for (const [part, steps] of marks) {
      if (seen.get(part) === 'gone') continue;
      const b = this.boxes.get(part);
      const width = (s) => 14 + s.number.length * 7.5;
      const all = steps.reduce((w, s) => w + width(s) + 4, -4);
      let x, y;
      if (b) [x, y] = [b.x + 8, b.y - 11];
      else {
        const p = this.middle(part);
        if (!p) continue;
        [x, y] = [p.x - all / 2, p.y - 26];
      }
      for (const s of steps) {
        const w = width(s);
        const g = svg('g', { class: 'badge' + (now.has(s.id) ? ' now' : ''), transform: `translate(${x} ${y})`, 'data-step': s.id, role: 'button', 'aria-label': 'Show step ' + s.number });
        const t = svg('text', { x: w / 2, y: 15 });
        t.append(s.number);
        g.append(svg('rect', { width: w, height: 21, rx: 8 }), t);
        this.marks.append(g);
        x += w + 4;
      }
    }
  }

  // Above the name of a line, or in its middle.
  middle(id) {
    const l = this.lines.get(id);
    if (!l) return null;
    if (l.label.length) {
      const b = l.label[0].getBBox();
      return { x: b.x + b.width / 2 + this.box.x, y: b.y + this.box.y };
    }
    const at = l.line.getPointAtLength(l.line.getTotalLength() / 2);
    const m = l.at.transform.baseVal.consolidate().matrix;
    return { x: m.a * at.x + m.c * at.y + m.e + this.box.x, y: m.b * at.x + m.d * at.y + m.f + this.box.y + 14 };
  }

  // ------------------------------------------------------------- mouse and touch

  at(e) {
    const r = this.stage.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  }

  listen() {
    const s = this.stage;
    const framed = window.top !== window;
    s.addEventListener('pointerdown', (e) => {
      if (e.button > 1 || e.target.closest('button')) return;
      this.fingers.set(e.pointerId, this.at(e));
      if (this.fingers.size === 1) this.travelled = 0;
    });
    s.addEventListener('pointermove', (e) => {
      const was = this.fingers.get(e.pointerId);
      if (!was) return;
      const now = this.at(e);
      const others = [...this.fingers].filter(([k]) => k !== e.pointerId).map((f) => f[1]);
      this.fingers.set(e.pointerId, now);
      this.travelled += Math.hypot(now.x - was.x, now.y - was.y);
      if (this.travelled < 5) return;
      if (!s.hasPointerCapture(e.pointerId)) s.setPointerCapture(e.pointerId);
      s.classList.add('moving');
      if (others.length) {
        const o = others[0];
        const far = (p) => Math.hypot(p.x - o.x, p.y - o.y) || 1;
        this.pan((now.x - was.x) / 2, (now.y - was.y) / 2);
        this.zoom(far(now) / far(was), { x: (now.x + o.x) / 2, y: (now.y + o.y) / 2 });
      } else {
        this.pan(now.x - was.x, now.y - was.y);
      }
    });
    const up = (e) => {
      this.fingers.delete(e.pointerId);
      if (!this.fingers.size) s.classList.remove('moving');
    };
    s.addEventListener('pointerup', up);
    s.addEventListener('pointercancel', up);
    s.addEventListener('click', (e) => {
      if (this.travelled >= 5 || e.target.closest('button, a')) return;
      this.act(e.target, false);
    });
    s.addEventListener('dblclick', (e) => {
      const hit = e.target.closest('[data-hit]');
      if (hit && this.travelled < 5) this.on.enter(hit.getAttribute('data-hit'));
    });
    s.addEventListener('wheel', (e) => {
      const near = e.ctrlKey || e.metaKey;
      // in a frame the page around it is scrolled, unless it's asked for
      if (framed && !near) return;
      e.preventDefault();
      const by = e.deltaMode === 1 ? 32 : e.deltaMode === 2 ? 400 : 1;
      if (near) this.zoom(Math.exp((-e.deltaY * by) / 300), this.at(e));
      else if (e.shiftKey && !e.deltaX) this.pan(-e.deltaY * by, 0);
      else this.pan(-e.deltaX * by, -e.deltaY * by);
    }, { passive: false });
    // the browser moves what has the focus into view by itself, which would shift the picture
    s.addEventListener('scroll', () => s.scrollTo(0, 0));
    s.addEventListener('keydown', (e) => {
      if ((e.key === 'Enter' || e.key === ' ') && e.target !== s && !e.target.closest('button')) {
        e.preventDefault();
        e.stopPropagation();
        this.act(e.target, true);
      }
    });
  }

  act(target, byKey) {
    const badge = target.closest('[data-step]');
    const into = target.closest('[data-into]');
    const hit = target.closest('[data-hit]');
    if (badge) this.on.badge(badge.getAttribute('data-step'));
    else if (into) this.on.enter(into.getAttribute('data-into'));
    else this.on.select(hit ? hit.getAttribute('data-hit') : null, byKey);
  }
}
