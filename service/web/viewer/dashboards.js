// Dashboards that somebody ticked for links. The server only sends what's in the link: numbers of it, and notes. They're laid over the diagram, and a
// line can be looked at point by point, or as a table.

import { blocks, button, el, icon, iconButton, svg } from './words.js';

const MEASURES = { objects: 'Objects', connections: 'Connections', findings: 'Findings' };
const TONES = { fine: ['Fine', 'M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0-18 0M8 12.200l3 3 5.500-6'], look: ['Worth a look', 'M12 2.500l9.500 9.500-9.500 9.500L2.500 12zM12 8v5M12 16v.500'], bad: ['Bad', 'M12 3l10 17H2zM12 9v5M12 16.500v.500'] };

const number = (n) => (n === null || n === undefined ? '–' : new Intl.NumberFormat('en', { maximumFractionDigits: 2 }).format(n).replaceAll(',', ' '));
const day = (t) => new Date(t).toLocaleDateString('en', { day: 'numeric', month: 'short' });

function mark(tone) {
  const t = TONES[tone];
  if (!t) return null;
  const s = svg('svg', { viewBox: '0 0 24 24', width: 18, height: 18, 'aria-hidden': 'true', class: `icon tone-${tone}` });
  s.append(svg('path', { d: t[1] }));
  return s;
}

// One line from nought, with what it was where it's pointed at.
function line(title, past) {
  if (past.length < 2) return el('p', { class: 'weak' }, 'There’s a line once it was noted on two days.');
  const [w, h, l, b] = [320, 90, 30, 14];
  const top = Math.max(...past.map((p) => p[1]), 1);
  const [from, to] = [past[0][0], past.at(-1)[0]];
  const x = (t) => l + ((w - l - 6) * (t - from)) / Math.max(to - from, 1);
  const y = (n) => 6 + (h - b - 6) * (1 - n / top);
  const text = (at, t, a) => { const e = svg('text', { x: at[0], y: at[1], 'text-anchor': a }); e.textContent = t; return e; };
  const dot = svg('circle', { r: 4, cx: x(to), cy: y(past.at(-1)[1]), class: 'dot' });
  const rule = svg('line', { y1: 6, y2: h - b, x1: -9, x2: -9, class: 'rule' });
  const s = svg('svg', { viewBox: `0 0 ${w} ${h}`, class: 'line', role: 'img', 'aria-label': `${title}: from ${number(past[0][1])} on ${day(from)} to ${number(past.at(-1)[1])} on ${day(to)}` },
    svg('line', { x1: l, x2: w - 6, y1: h - b, y2: h - b, class: 'grid' }), svg('line', { x1: l, x2: w - 6, y1: 6, y2: 6, class: 'grid' }), rule,
    svg('polyline', { points: past.map((p) => `${x(p[0])},${y(p[1])}`).join(' ') }), dot,
    text([l - 5, 9], number(top), 'end'), text([l - 5, h - b + 3], '0', 'end'), text([l, h - 2], day(from), 'start'), text([w - 6, h - 2], day(to), 'end'));
  const told = el('p', { class: 'weak told' }, ' ');
  s.addEventListener('pointermove', (e) => {
    const r = s.getBoundingClientRect();
    const at = ((e.clientX - r.left) / r.width) * w;
    const p = past.reduce((a, c) => (Math.abs(x(c[0]) - at) < Math.abs(x(a[0]) - at) ? c : a));
    for (const [k, v] of [['cx', x(p[0])], ['cy', y(p[1])]]) dot.setAttribute(k, v);
    rule.setAttribute('x1', x(p[0]));
    rule.setAttribute('x2', x(p[0]));
    told.textContent = `${day(p[0])}: ${number(p[1])}`;
  });
  const table = el('details', {}, el('summary', {}, 'As a table'), el('table', {}, past.slice().reverse().map((p) => el('tr', {}, el('th', { scope: 'row' }, day(p[0])), el('td', {}, number(p[1]))))));
  return [s, told, table];
}

function tile(t, goTo) {
  const s = t.said;
  const title = t.title || (s.kind === 'note' ? '' : MEASURES[s.measure] + (s.domain ? ` · ${s.domain}` : ''));
  const inside = () => {
    if (s.kind === 'note') return el('div', { class: 'text' }, blocks(s.text));
    if (t.show === 'line') return [el('p', { class: 'number' }, number(s.number)), line(title, s.past || [])];
    if (t.show === 'list') {
      return s.lines.length ? [el('ul', { class: 'lines' }, s.lines.map((l) => el('li', {}, mark(l.tone), l.object ? button(l.text, { class: 'link', onclick: () => goTo(l.object) }, l.text) : el('span', {}, l.text), el('small', {}, l.about)))), s.all > s.lines.length ? el('small', {}, `${s.all - s.lines.length} more`) : null] : el('p', { class: 'weak' }, 'Nothing');
    }
    if (t.show === 'status' && TONES[s.tone]) return el('p', { class: 'status' }, mark(s.tone), el('span', {}, TONES[s.tone][0], el('small', {}, number(s.number))));
    return el('p', { class: 'number' }, number(s.number));
  };
  const e = el('section', { class: 'tile', 'aria-label': title || 'Note' }, title ? el('h3', {}, title) : null, inside());
  e.style.gridColumn = `${t.x + 1} / span ${t.w}`;
  e.style.gridRow = `${t.y + 1} / span ${t.h}`;
  return e;
}

// Opens them over the page. `goTo` leads to an object.
export function show(all, goTo) {
  const d = el('dialog', { class: 'dashboards', 'aria-label': 'Dashboards' });
  const open = (i) => {
    const grid = el('div', { class: 'grid' }, all[i].tiles.map((t) => tile(t, (o) => { d.close(); goTo(o); })));
    const tabs = all.length > 1 ? el('div', { class: 'row' }, all.map((b, k) => button(b.name, { class: k === i ? 'on' : '', 'aria-pressed': String(k === i), onclick: () => open(k) }, b.name))) : el('h2', {}, all[0].name);
    d.replaceChildren(el('div', { class: 'head' }, tabs, iconButton('Close', 'close', { onclick: () => d.close() })), grid);
  };
  open(0);
  d.addEventListener('close', () => d.remove());
  document.body.append(d);
  d.showModal();
}

export const tool = (all, goTo) => el('button', { type: 'button', class: 'tool', title: 'Dashboards', 'aria-label': 'Dashboards', 'data-keep': 'dashboards', onclick: () => show(all, goTo) }, icon('dashboard'), el('span', {}, 'Dashboards'));
