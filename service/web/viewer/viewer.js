// Looking at what a link shows. The server decides what that is, and sends nothing else. Whatever is in view is written behind the
// `#` of the address, which isn't sent anywhere, so that it can be passed on.

import { Canvas, parsePicture } from './canvas.js';
import { hidden, ofConnection, ofShown, seenOn } from './filters.js';
import { Player, all as allSteps, around, pathsOf, stepOf } from './play.js';
import { through, turnsOf } from './through.js';
import * as beside from './written.js';
import * as dashboards from './dashboards.js';
import { blocks, button, day, el, icon, iconButton, outside, statusWord, stepName, stepWord, ways } from './words.js';

const $ = (id) => document.getElementById(id);
const token = location.pathname.split('/').pop();
const base = location.pathname;
const framed = window.top !== window;
const small = () => matchMedia('(max-width: 760px)').matches;

// ------------------------------------------------------------------ the server

// What was given for the password. It's in the page, and where the browser lets it, in the tab, so that loading it again doesn't
// ask again. There's no cookie, as those don't get into frames.
const place = 'excalipanel-link-' + token.slice(0, 12);
let session = null;
try {
  session = sessionStorage.getItem(place);
} catch { /* a frame may not have a place of its own */ }

function keep(s) {
  session = s;
  try {
    if (s) sessionStorage.setItem(place, s);
    else sessionStorage.removeItem(place);
  } catch { /* then it's asked again */ }
}

const ask = (path, more = {}) => fetch(base + path, {
  // whoever is signed in here sees the same as everybody else
  credentials: 'omit',
  cache: 'no-store',
  ...more,
  headers: { ...(session ? { 'x-excalipanel-link': session } : {}), ...(more.headers || {}) },
});

class Shut extends Error {
  constructor(status, said) {
    super(said.message || 'The server can’t be reached now.');
    this.status = status;
    this.word = said.error;
  }
}

async function asked(path, more) {
  const r = await ask(path, more);
  if (!r.ok) throw new Shut(r.status, await r.json().catch(() => ({})));
  return r;
}

// ------------------------------------------------------------------- the state

let m = null; // what was sent, with maps of it by id
let diagram = null;
let selected = null; // the id of an object or a connection
let player = null;
let onlyNext = false; // whether a click lights up only what's next to it
let everything = false; // whether nothing is dimmed while a flow is told
let record = null; // a contract, channel or document: its kind and id
let side = null; // what's at the side: thing, flows, filters, share, written, record
let shows = false; // whether the tree is shown
let trail = [];
let theme = null;
const focus = new Set();
const hide = new Set();
const opened = new Set();
let seen = new Map();
let busy = 0;

const isDark = () => (theme ? theme === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches);
const say = (text) => { $('said').textContent = text; };

const canvas = new Canvas($('stage'), {
  moved: () => remember(),
  resized: () => {
    cover();
    if (player) canvas.bring(partsOf(player.step));
  },
  select: (part, byKey) => {
    const thing = part && thingOf(part);
    if (player && thing) return;
    choose(thing, !byKey || !!thing);
    if (thing) canvas.settle(part);
    if (byKey && thing) $('side').querySelector('h2')?.focus();
  },
  enter: (part) => {
    const p = diagram.placements.find((x) => x.id === part);
    if (p?.into && !player) go(p.into);
  },
  badge: (step) => move(() => player.jump(step)),
});

function thingOf(part) {
  return diagram.placements.find((p) => p.id === part)?.object || diagram.edges.find((e) => e.id === part)?.connection;
}

function partOf(thing) {
  return (diagram.placements.find((p) => p.object === thing) || diagram.edges.find((e) => e.connection === thing))?.id;
}

function indexed(x) {
  const by = (l) => new Map(l.map((r) => [r.id, r]));
  for (const k of ['environments', 'contracts', 'channels', 'documents']) x[k] ||= [];
  x.byId = { objects: by(x.objects), connections: by(x.connections), diagrams: by(x.diagrams), flows: by(x.flows), domains: by(x.domains), environments: by(x.environments), tag: by(x.tags), technology: by(x.technologies), team: by(x.teams) };
  x.inside = new Map();
  for (const o of x.objects) {
    const at = o.parent || o.domain || o.environment || '';
    if (!x.inside.has(at)) x.inside.set(at, []);
    x.inside.get(at).push(o);
  }
  x.into = new Map();
  for (const d of x.diagrams) {
    const at = d.object || d.domain || '';
    if (!x.into.has(at)) x.into.set(at, []);
    x.into.get(at).push(d);
  }
  // with a single diagram there's nothing to go through
  x.alone = x.diagrams.length < 2 && (x.what === 'diagram' || x.what === 'flow');
  return x;
}

const nameOfConnection = (c) => c.name || `${c.fromName} to ${c.toName}`;
const nameOf = (id) => m.byId.objects.get(id)?.name || m.byId.diagrams.get(id)?.name || (m.byId.connections.get(id) && nameOfConnection(m.byId.connections.get(id))) || '';

function spoken(part) {
  const o = m.byId.objects.get(part.object);
  if (o) return `${o.name}, ${o.word}${o.count > 1 ? `, ${o.count} of it` : ''}${o.status === 'live' ? '' : ', ' + statusWord[o.status]}`;
  const c = m.byId.connections.get(part.connection);
  return c ? `${c.name ? c.name + ', ' : ''}${c.fromName} to ${c.toName}` : '';
}

// ------------------------------------------------------------------ the address

let written = '';
let boards = []; // the dashboards that are to be in links

function hash() {
  const out = [];
  if (diagram) out.push('d=' + diagram.id);
  if (selected) out.push('s=' + selected);
  if (record && side === 'record') out.push(`r=${record.kind}:${record.id}`);
  if (player) out.push('f=' + player.flow, 't=' + player.at);
  const c = canvas.camera;
  if (diagram) out.push(`v=${[c.x, c.y].map((v) => v.toFixed(1)).join(',')},${c.zoom.toFixed(3)}`);
  if (focus.size) out.push('focus=' + [...focus].join(','));
  if (hide.size) out.push('hide=' + [...hide].join(','));
  if (theme) out.push('c=' + theme);
  return out.join('&');
}

let soon = 0;
function remember(now, asNew) {
  if (!m) return;
  clearTimeout(soon);
  const write = () => {
    const h = hash();
    if (h === written) return;
    written = h;
    history[asNew ? 'pushState' : 'replaceState'](null, '', '#' + h);
  };
  if (now) write();
  else soon = setTimeout(write, 250);
}

function wanted() {
  const q = new URLSearchParams(location.hash.slice(1));
  const v = (q.get('v') || '').split(',').map(Number);
  const known = (f) => {
    const [kind, id] = f.split(':');
    if (kind === 'status') return Object.hasOwn(statusWord, id);
    return ['tag', 'technology', 'team'].includes(kind) && m.byId[kind].has(id);
  };
  const list = (k) => (q.get(k) || '').split(',').filter((f) => f && known(f));
  return {
    diagram: m.byId.diagrams.get(q.get('d')),
    thing: q.get('s'),
    record: (q.get('r') || '').split(':'),
    flow: m.byId.flows.get(q.get('f')),
    step: q.get('t'),
    camera: v.length === 3 && v.every(Number.isFinite) && v[2] > 0 ? { x: v[0], y: v[1], zoom: v[2] } : null,
    focus: list('focus'),
    hide: list('hide'),
    theme: ['dark', 'light'].includes(q.get('c')) ? q.get('c') : null,
  };
}

// ------------------------------------------------------------------ what's shown

async function begin() {
  try {
    const r = await asked('/model');
    m = indexed(await r.json());
  } catch (e) {
    return shut(e);
  }
  document.title = m.title;
  $('message').hidden = true;
  document.querySelectorAll('header, main').forEach((e) => { e.hidden = false; });
  document.body.classList.remove('waiting');
  frameIt();
  await take(true);
  listen();
  tiles();
}

// The dashboards are beside the landscape, so they're asked for by themselves. Without any there's nothing of them to see.
async function tiles() {
  if (m.label || !['landscape', 'domain', 'object'].includes(m.what)) return;
  try {
    boards = (await (await asked('/dashboards')).json()).dashboards;
    render();
  } catch {
    boards = [];
  }
}

// Goes to what the address says, or to where the link begins.
async function take(first) {
  const w = wanted();
  theme = w.theme || theme;
  paintTheme();
  focus.clear();
  hide.clear();
  w.focus.forEach((f) => focus.add(f));
  w.hide.forEach((f) => hide.add(f));
  const none = !location.hash.slice(1);
  const flow = w.flow || (none && m.byId.flows.get(m.start.flow));
  const to = (flow && m.byId.diagrams.get(flow.diagram)) || w.diagram || m.byId.diagrams.get(m.start.diagram);
  player = null;
  selected = null;
  if (first && !m.alone && !small() && !framed) shows = true;
  await open(to, w.camera);
  if (flow) {
    player = Player.begin(m.byId.flows, flow.id);
    if (player && w.step && w.step !== player.at) player.jump(w.step);
    side = small() || framed ? null : 'flows';
  }
  const thing = w.thing || (none && !flow ? m.start.object : null);
  if (thing && (m.byId.objects.has(thing) || m.byId.connections.has(thing))) choose(thing, true);
  if (beside.find(m, ...w.record)) [record, side] = [{ kind: w.record[0], id: w.record[1] }, 'record'];
  render();
  // now that it's known how much room there is
  if (w.camera) canvas.set(w.camera, true);
  else canvas.fit(true);
  if (player && !w.camera) canvas.bring(partsOf(player.step));
  written = hash();
}

// Shows a diagram. Without one there's still what's written about the object.
async function open(d, camera) {
  if (!d) {
    diagram = null;
    canvas.clear();
    return;
  }
  const mine = ++busy;
  let picture;
  try {
    picture = parsePicture(await (await asked(`/diagrams/${encodeURIComponent(d.id)}${isDark() ? '?dark' : ''}`)).text());
  } catch (e) {
    if (mine === busy) shut(e);
    return;
  }
  // somebody went elsewhere meanwhile
  if (mine !== busy || !m) return;
  const same = diagram?.id === d.id;
  diagram = d;
  canvas.show(picture, d, spoken);
  if (camera) canvas.set(camera, true);
  else if (same) canvas.look();
  else canvas.fit(true);
}

async function go(id, thing) {
  const d = m.byId.diagrams.get(id);
  if (!d) return;
  if (diagram && diagram.id !== id) {
    remember(true);
    trail.push(diagram.id);
  }
  player = null;
  selected = null;
  await open(d);
  if (thing) choose(thing, true);
  render();
  written = '';
  remember(true, true);
  say(`Diagram ${d.name}`);
}

function choose(thing, shown) {
  selected = thing || null;
  if (shown) side = thing ? 'thing' : side === 'thing' ? null : side;
  render();
  remember();
}

// Everything around the picture, made anew. It's little enough for that.
function render() {
  if (!m) return;
  const at = document.activeElement?.getAttribute?.('data-keep');
  $('title').textContent = m.title;
  const label = m.label && (m.label.kind === 'version' ? `Version “${m.label.name}”, kept on ${day(m.label.time)}` : `Proposal “${m.label.name}”, not how things are`);
  $('label').hidden = !label;
  $('label').textContent = label || '';
  $('label').className = 'label ' + (m.label?.kind || '');
  tools();
  way();
  zoomButtons();
  document.querySelector('main').className = `${shows ? 'with-tree' : ''} ${side ? 'with-side' : ''}`;
  tree();
  sideOf();
  bar();
  cover();
  if (diagram) {
    const s = seenOn(diagram, m.byId.objects, m.byId.connections, focus, hide);
    // what a step needs is seen, whatever is filtered
    if (player) partsOf(player.step).forEach((p) => s.seen.get(p) === 'gone' && s.seen.delete(p));
    seen = s.seen;
    canvas.filter(s);
    canvas.select(selected && partOf(selected));
    canvas.light(player?.step, !everything);
    const lit = !player && selected && partOf(selected);
    canvas.trace(lit ? through(diagram, m.byId.connections, lit, onlyNext) : null, lit);
    const flow = player && m.byId.flows.get(player.flow);
    canvas.badges(flow ? flow.marks.map(([p, l]) => [p, l.map((i) => stepOf(flow.steps, i))]) : [], onNow(), seen);
  }
  $('note').hidden = !!diagram;
  if (!diagram) $('note').textContent = 'There’s no diagram of this. What’s written about it is at the side.';
  if (at) document.querySelector(`[data-keep="${CSS.escape(at)}"]`)?.focus({ preventScroll: true });
}

// What lies over the picture. On a small screen that's also what's at the side.
function cover() {
  const [top, low, sheet] = ['way', 'bar', 'side'].map((i) => $(i).offsetHeight);
  canvas.covered = { top: top ? top + 14 : 0, bottom: Math.max(low ? low + 16 : 0, small() ? sheet : 0) };
}

const partsOf = (s) => (s ? [...s.placements, ...Object.keys(s.edges)] : []);

// The step it's at, and those that start where several do at once.
function onNow() {
  const s = player?.step;
  return new Set(s ? [s.id, ...pathsOf(s).map((p) => p.steps[0]?.id).filter(Boolean)] : []);
}

function paintTheme() {
  document.documentElement.dataset.theme = isDark() ? 'dark' : 'light';
}

function toggle(what) {
  side = side === what ? null : what;
  if (side && small()) shows = false;
  render();
}

function tools() {
  $('left').replaceChildren(...(m.alone ? [] : [iconButton(shows ? 'Hide what’s in it' : 'Show what’s in it', 'menu', { 'data-keep': 'menu', 'aria-expanded': String(shows), 'aria-controls': 'tree', onclick: () => {
    shows = !shows;
    if (shows && small()) side = null;
    render();
  } })]));
  const one = (label, name, what) => el('button', { type: 'button', class: 'tool' + (side === what ? ' on' : ''), 'aria-pressed': String(side === what), title: label, 'aria-label': label, 'data-keep': what, onclick: () => toggle(what) }, icon(name), el('span', {}, label));
  const here = m.flows.length;
  const wrote = beside.allOf(m);
  $('tools').replaceChildren(
    ...(here ? [one('Flows', 'flow', 'flows')] : []),
    ...(wrote ? [one('Documents', 'document', 'written')] : []),
    ...(boards.length ? [dashboards.tool(boards, goTo)] : []),
    one(focus.size + hide.size ? `Filters (${focus.size + hide.size})` : 'Filters', 'filter', 'filters'),
    one('Share', 'link', 'share'),
    iconButton(isDark() ? 'Light' : 'Dark', 'moon', { 'data-keep': 'theme', onclick: async () => {
      theme = isDark() ? 'light' : 'dark';
      paintTheme();
      const c = canvas.camera;
      if (diagram) await open(diagram, c);
      render();
      remember();
    } }),
    ...(framed ? [el('a', { class: 'tool', target: '_blank', rel: 'noopener', href: base, onclick: (e) => { e.currentTarget.href = base + '#' + hash(); } }, icon('share'), el('span', {}, 'Open in a tab'))] : []),
  );
}

// Where the diagram is in the model, each step leading there.
function way() {
  const out = [];
  if (diagram && !m.alone) {
    const above = [];
    let o = m.byId.objects.get(diagram.object);
    let domain = diagram.domain || o?.domain;
    for (let i = 0; o && i < 5; i++) {
      above.unshift({ name: o.name, to: (m.into.get(o.id) || [])[0] });
      o = m.byId.objects.get(o.parent);
    }
    const d = m.byId.domains.get(domain);
    if (d) above.unshift({ name: d.name, to: (m.into.get(d.id) || [])[0] });
    for (const a of above) out.push(a.to && a.to.id !== diagram.id ? button(a.name, { onclick: () => go(a.to.id) }) : el('span', {}, a.name), icon('next', 12));
    if (trail.length) out.unshift(iconButton('Back', 'back', { 'data-keep': 'back', onclick: () => history.back() }));
    out.push(el('strong', {}, diagram.name));
  } else if (diagram && diagram.name !== m.title) {
    out.push(el('strong', {}, diagram.name));
  }
  $('way').replaceChildren(...out);
}

function zoomButtons() {
  $('zoom').hidden = !diagram;
  if ($('zoom').childElementCount) return;
  $('zoom').append(
    iconButton('Smaller', 'minus', { onclick: () => canvas.zoom(1 / 1.25) }),
    iconButton('Larger', 'plus', { onclick: () => canvas.zoom(1.25) }),
    iconButton('All of it', 'fit', { onclick: () => canvas.fit() }),
  );
}

// --------------------------------------------------------------------- the tree

let sought = '';

function tree() {
  const t = $('tree');
  t.hidden = !shows || m.alone;
  if (t.hidden) return t.replaceChildren();
  if (!t.childElementCount) {
    const input = el('input', { type: 'search', placeholder: 'Search', 'aria-label': 'Search what this link shows', id: 'search', autocomplete: 'off', oninput: (e) => { sought = e.target.value; list(); } });
    t.append(input, el('div', { id: 'list' }));
  }
  $('search').value = sought;
  const list = () => $('list').replaceChildren(...(sought.trim() ? found(sought.trim().toLowerCase()) : treeOf()));
  list();
}

function diagramRow(d) {
  return el('li', {}, el('div', { class: 'row' }, el('span', { class: 'fold' }), button(d.name, { class: 'item' + (diagram?.id === d.id && !selected ? ' on' : ''), 'aria-current': diagram?.id === d.id ? 'true' : undefined, 'data-keep': 'd' + d.id, onclick: () => { if (small()) shows = false; go(d.id); } }, icon('diagram', 15), el('span', {}, d.name))));
}

function objectRow(o) {
  const inside = m.inside.get(o.id) || [];
  const into = m.into.get(o.id) || [];
  const more = inside.length + into.length > 0;
  const isOpen = opened.has(o.id);
  const fold = more
    ? el('button', { type: 'button', class: 'fold' + (isOpen ? ' open' : ''), 'aria-expanded': String(isOpen), 'aria-label': `What's in ${o.name}`, 'data-keep': 'x' + o.id, onclick: () => { if (!opened.delete(o.id)) opened.add(o.id); tree(); document.querySelector(`[data-keep="${CSS.escape('x' + o.id)}"]`)?.focus(); } }, icon('next', 12))
    : el('span', { class: 'fold' });
  return el('li', {},
    el('div', { class: 'row' }, fold, button(o.name, { class: 'item' + (selected === o.id ? ' on' : ''), title: o.word, 'data-keep': 'o' + o.id, onclick: () => { if (small()) shows = false; goTo(o.id); } }, icon(o.kind, 15), el('span', {}, o.name))),
    more && isOpen ? el('ul', {}, into.map(diagramRow), inside.map(objectRow)) : null);
}

function treeOf() {
  // those that are on a diagram but from elsewhere are only there
  const top = (l) => (l || []).filter((o) => o.whole);
  const rest = [...m.inside].filter(([at]) => at && !m.byId.domains.has(at) && !m.byId.environments.has(at) && !m.byId.objects.has(at)).flatMap((x) => x[1]);
  const out = m.domains.map((d) => el('section', {}, m.domains.length > 1 || m.what !== 'domain' ? el('h2', {}, d.name) : null, el('ul', {}, (m.into.get(d.id) || []).map(diagramRow), top(m.inside.get(d.id)).map(objectRow))));
  // what runs where, after what there is
  for (const e of m.environments) {
    const nodes = top(m.inside.get(e.id));
    if (nodes.length) out.push(el('section', {}, el('h2', {}, e.name), el('ul', {}, nodes.map(objectRow))));
  }
  const loose = top([...(m.inside.get('') || []), ...rest]);
  const free = m.into.get('') || [];
  // a diagram of the whole landscape comes before all else
  if (loose.length || free.length) out[loose.length ? 'push' : 'unshift'](el('ul', {}, free.map(diagramRow), loose.map(objectRow)));
  return out;
}

// Only what was sent is searched, so nothing else can be found.
function found(words) {
  const fits = (...texts) => words.split(/\s+/).every((w) => texts.some((t) => t.toLowerCase().includes(w)));
  const row = (name, about, i, act) => el('li', {}, button(name, { class: 'item two', onclick: () => { if (small()) shows = false; act(); } }, icon(i, 15), el('span', {}, name, el('small', {}, about))));
  const out = [
    ...m.diagrams.filter((d) => fits(d.name)).map((d) => row(d.name, m.byId.environments.get(d.environment)?.name || 'Diagram', 'diagram', () => go(d.id))),
    ...m.objects.filter((o) => o.whole && fits(o.name, o.caption)).map((o) => row(o.name, o.word, o.kind, () => goTo(o.id))),
    ...m.flows.filter((f) => fits(f.name)).map((f) => row(f.name, 'Flow', 'flow', () => tell(f.id))),
    ...m.connections.filter((c) => c.name && fits(c.name)).map((c) => row(c.name, `${c.fromName} to ${c.toName}`, 'into', () => goTo(c.id))),
    ...m.documents.filter((d) => fits(d.name)).map((d) => row(d.name, 'Document', 'document', () => openRecord('document', d.id))),
    ...m.contracts.filter((c) => fits(c.name, c.kind)).map((c) => row(c.name, 'Contract', 'contract', () => openRecord('contract', c.id))),
    ...m.channels.filter((c) => fits(c.name, c.topic)).map((c) => row(c.name, 'Channel', 'channel', () => openRecord('channel', c.id))),
  ];
  return out.length ? [el('ul', {}, out.slice(0, 80)), out.length > 80 ? el('p', { class: 'weak' }, `${out.length - 80} more. Search for something longer.`) : ''] : [el('p', { class: 'weak' }, 'Nothing here is called that.')];
}

const shownOn = (thing) => m.diagrams.filter((d) => d.placements.some((p) => p.object === thing) || d.edges.some((e) => e.connection === thing));

// Selects something, on this diagram or else on the first that has it.
async function goTo(thing) {
  const on = shownOn(thing);
  if (diagram && !on.includes(diagram) && on.length) await go(on[0].id, thing);
  else choose(thing, true);
  const part = diagram && partOf(thing);
  if (part) canvas.settle(part);
}

// ---------------------------------------------------- contracts, channels, documents

function openRecord(kind, id) {
  if (!beside.find(m, kind, id)) return;
  record = { kind, id };
  side = 'record';
  render();
  remember();
  $('side').querySelector('h2')?.focus();
}

// The bytes of an attached file. It's asked for like all else, with what was given for the password.
const bytes = async (id) => (await asked(`/files/${encodeURIComponent(id)}`)).blob();

async function save(f) {
  try {
    const url = URL.createObjectURL(await bytes(f.id));
    const a = el('a', { href: url, download: f.name });
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 30000);
  } catch (e) {
    say(e.message);
  }
}

ways.go = (kind, id) => {
  if (kind === 'object') goTo(id);
  else if (kind === 'diagram') go(id);
  else openRecord(kind, id);
};
// Pictures that were asked for already. What has an id never becomes something else.
const pictures = new Map();

ways.file = (id, name) => {
  const f = m.documents.flatMap((d) => d.files || []).find((x) => x.id === id);
  if (!f) return document.createTextNode(name);
  if (!f.picture) return button(`Save ${name}`, { class: 'link', onclick: () => save(f) }, name);
  const at = el('img', { alt: name, class: 'attached' });
  if (!pictures.has(id)) {
    pictures.set(id, bytes(id).then((b) => new Promise((done) => {
      const show = new FileReader();
      show.onloadend = () => done(show.result || '');
      show.readAsDataURL(b);
    })));
    pictures.get(id).catch(() => pictures.delete(id));
  }
  pictures.get(id).then((url) => { if (/^data:image\/(png|jpeg|gif|webp|bmp);/.test(url)) at.src = url; }).catch(() => {});
  return at;
};

const writtenAbout = (id) => {
  const l = beside.about(m, id);
  return l.length ? part('Written next to it', el('ul', {}, l.map(([k, x, how]) => beside.row(k, x, [beside.kindWord[k], how].filter(Boolean).join(', '), openRecord)))) : null;
};

const writtenList = () => beside.list(m, openRecord);
const recordPart = () => [button('All of them', { class: 'link', onclick: () => { side = 'written'; render(); } }, 'All of them'), ...beside.show(m, record.kind, beside.find(m, record.kind, record.id), { nameOf, goTo, go, asked, save })];

// --------------------------------------------------------------------- the side

function sideOf() {
  const s = $('side');
  if (side === 'thing' && !(selected && (m.byId.objects.has(selected) || m.byId.connections.has(selected)))) side = null;
  if (side === 'record' && !(record && beside.find(m, record.kind, record.id))) side = null;
  s.hidden = !side;
  document.querySelector('main').classList.toggle('with-side', !!side);
  if (!side) return s.replaceChildren();
  const scrolled = s.dataset.of === side + (side === 'record' ? record.id : selected) ? s.querySelector('.inner')?.scrollTop : 0;
  const make = { thing, flows: flowList, filters, share, written: writtenList, record: recordPart }[side];
  const inner = el('div', { class: 'inner' }, make());
  s.replaceChildren(iconButton('Close', 'close', { class: 'close', onclick: () => { side = null; if (selected) choose(null, true); else render(); $('stage').focus({ preventScroll: true }); } }), inner);
  s.dataset.of = side + (side === 'record' ? record.id : selected);
  inner.scrollTop = scrolled || 0;
}

const heading = (text) => el('h2', { tabindex: -1 }, text);
const part = (title, ...what) => (what.flat(9).filter(Boolean).length ? el('section', {}, el('h3', {}, title), what) : null);

function pills(l, kind) {
  return l.length ? el('div', { class: 'pills' }, l.map((i) => {
    const f = m.byId[kind].get(i);
    const p = el('span', { class: 'pill' }, el('i'), f.name);
    if (f.color) p.firstChild.style.background = f.color;
    return p;
  })) : null;
}

const linkList = (l) => (l.length ? el('ul', { class: 'plain' }, l.map((x) => el('li', {}, outside(x.url, x.name || x.url)))) : null);
const chooser = (id, name, more) => el('li', {}, button(name, { class: 'link', onclick: () => goTo(id) }, name), more ? el('small', {}, more) : null);

function thing() {
  const o = m.byId.objects.get(selected);
  if (o) return about(o);
  const c = m.byId.connections.get(selected);
  const end = (id, name) => (id ? button(name, { class: 'link', onclick: () => goTo(id) }, name) : name || 'something that isn’t shown');
  const arrow = { outgoing: ' to ', both: ' to and from ', none: ' with ' }[c.direction];
  return [
    heading(c.name || 'Connection'),
    el('p', { class: 'weak' }, 'Connection', c.relation ? ` · ${c.relation}` : '', c.status === 'live' ? '' : ` · ${statusWord[c.status]}`),
    el('p', {}, end(c.from, c.fromName), arrow, end(c.to, c.toName), c.viaName ? [', through ', end(c.via, c.viaName)] : ''),
    followed(c.id),
    el('div', { class: 'text' }, blocks(c.description)),
    part('Links', linkList(c.links)),
    part('Technologies', pills(c.technologies, 'technology')),
    part('Tags', pills(c.tags, 'tag')),
    elsewhere(c),
    tellsOf(c.id),
  ];
}

// How far what goes through it is followed, and which colour is what.
function followed(id) {
  const at = diagram && !player && partOf(id);
  if (!at) return null;
  const all = through(diagram, m.byId.connections, at, onlyNext);
  const turns = turnsOf(all);
  if (!all.edges.size) return el('p', { class: 'weak' }, 'Nothing goes through it on this diagram.');
  const one = (label, next) => button(label, { class: 'mini' + (onlyNext === next ? ' on' : ''), 'aria-pressed': String(onlyNext === next), 'data-keep': 'far' + next, onclick: () => { onlyNext = next; render(); } }, label);
  const key = (is, how, text) => (is ? el('span', {}, el('i', { class: how }), text) : null);
  return el('div', { class: 'key' }, one('All the way', false), one('What’s next to it', true), key(turns.some((n) => n < 0), 'comes', 'Comes to it'), key(turns.some((n) => n > 0), 'goes', 'Goes on from it'));
}

const elsewhere = (x) => (x.whole ? null : el('p', { class: 'weak' }, 'It’s not a part of what this link is for, so there’s only what the diagram says about it.'));

function about(o) {
  // into an instance is into what it's an instance of. What runs where isn't inside of it
  const into = (m.into.get(o.of || o.id) || []).filter((d) => d.level !== 'deployment');
  const p = m.byId.objects.get(o.parent);
  const of = m.byId.objects.get(o.of);
  // where it runs, as far as this link shows it
  const runs = m.objects.filter((x) => x.of === o.id && (x.whole || shownOn(x.id).length));
  const where = (x) => [m.byId.environments.get(x.environment)?.name, m.byId.objects.get(x.parent)?.name].filter(Boolean).join(', ') + (x.count > 1 ? ` ×${x.count}` : '');
  const links = m.connections.filter((c) => c.from === o.id || c.to === o.id);
  const row = (c) => {
    const out = c.from === o.id;
    return chooser(c.id, out ? `to ${c.toName || '…'}` : `from ${c.fromName || '…'}`, c.name);
  };
  return [
    heading(o.name),
    el('p', { class: 'weak' }, o.word, o.status === 'live' || o.kind === 'group' ? '' : ` · ${statusWord[o.status]}`, p ? [' in ', button(p.name, { class: 'link', onclick: () => goTo(p.id) }, p.name)] : ''),
    of ? el('p', {}, 'An instance of ', button(of.name, { class: 'link', onclick: () => goTo(of.id) }, of.name)) : null,
    o.count > 1 ? el('p', { class: 'weak' }, `There are ${o.count} of it.`) : null,
    into.filter((d) => d !== diagram).map((d) => button('Go into it', { class: 'first wide', onclick: () => go(d.id) }, icon('into'), into.length > 1 ? d.name : 'Go into it')),
    o.caption ? el('p', { class: 'caption' }, o.caption) : null,
    followed(o.id),
    el('div', { class: 'text' }, blocks(o.description)),
    part('Links', linkList(o.links)),
    part('Technologies', pills(o.technologies, 'technology')),
    part('Tags', pills(o.tags, 'tag')),
    part('Teams', pills(o.teams, 'team')),
    runs.length ? part('Runs on', el('ul', { class: 'plain' }, runs.map((x) => el('li', {}, button(where(x), { class: 'link', onclick: () => goTo(x.id) }, where(x)))))) : null,
    elsewhere(o),
    links.length ? part(`Connections (${links.length})`, el('ul', { class: 'plain' }, links.slice(0, 60).map(row)), links.length > 60 ? el('p', { class: 'weak' }, `and ${links.length - 60} more`) : null) : null,
    writtenAbout(o.id),
    tellsOf(o.id),
    m.alone || !shownOn(o.id).length ? null : part('On diagrams', el('ul', { class: 'plain' }, shownOn(o.id).map((d) => el('li', {}, button(d.name, { class: 'link', onclick: () => go(d.id, o.id) }, d.name))))),
  ];
}

// The flows with a step about something.
function tellsOf(id) {
  const l = m.flows.filter((f) => {
    const d = m.byId.diagrams.get(f.diagram);
    const at = new Set(d.placements.filter((p) => p.object === id).map((p) => p.id));
    // also those that only go along a line of it
    const parts = new Set([...at, ...d.edges.filter((e) => e.connection === id || at.has(e.from) || at.has(e.to)).map((e) => e.id)]);
    return f.marks.some(([p]) => parts.has(p));
  });
  return l.length ? part('Flows that tell of it', el('ul', { class: 'plain' }, l.map((f) => el('li', {}, button(f.name, { class: 'link', onclick: () => tell(f.id) }, f.name))))) : null;
}

// -------------------------------------------------------------------- the flows

function flowList() {
  if (player) return stepList();
  const row = (f) => el('li', {}, button(f.name, { class: 'item two', 'data-keep': 'f' + f.id, disabled: !f.steps.length, onclick: () => tell(f.id) }, icon('play', 15), el('span', {}, f.name, el('small', {}, f.steps.length ? `${allSteps(f.steps).length} steps` : 'No steps yet'))));
  const here = m.flows.filter((f) => f.diagram === diagram?.id);
  const others = m.flows.filter((f) => f.diagram !== diagram?.id);
  return [
    heading('Flows'),
    here.length ? el('ul', {}, here.map(row)) : el('p', { class: 'weak' }, 'There’s none on this diagram.'),
    others.length ? part('On other diagrams', el('ul', {}, others.map(row))) : null,
  ];
}

function stepList() {
  const f = m.byId.flows.get(player.flow);
  const rows = (l) => l.map((s) => el('li', {},
    button(stepName(s), { class: 'step' + (s.id === player.at ? ' on' : ''), 'aria-current': s.id === player.at ? 'step' : undefined, 'data-keep': 's' + s.id, onclick: () => move(() => player.jump(s.id)) }, el('b', {}, s.number), el('span', {}, stepName(s))),
    pathsOf(s).map((p) => el('div', { class: 'path' }, el('small', {}, `${p.number}  ${p.name || 'Path without a name'}`), el('ol', {}, rows(p.steps))))));
  return [heading(f.name), el('div', { class: 'text' }, blocks(f.description)), el('ol', { class: 'steps' }, rows(f.steps)), button('All flows', { class: 'link', onclick: () => stop(true) }, 'All flows')];
}

async function tell(id) {
  const f = m.byId.flows.get(id);
  if (f.diagram !== diagram?.id) await go(f.diagram);
  selected = null;
  player = Player.begin(m.byId.flows, id);
  side = small() || framed ? null : 'flows';
  render();
  canvas.bring(partsOf(player?.step));
  remember();
  tellStep();
}

function stop(list) {
  player = null;
  side = list ? 'flows' : side === 'flows' ? null : side;
  render();
  remember();
}

function tellStep() {
  const s = player?.step;
  if (s) say(`Step ${s.number}, ${stepWord(s)}. ${stepName(s)}`);
}

// Moves in the flow that's told. Another flow can be on another diagram.
async function move(how) {
  if (!player || !how()) return;
  const d = m.byId.flows.get(player.flow).diagram;
  if (d !== diagram.id) {
    const p = player;
    await open(m.byId.diagrams.get(d));
    player = p;
  }
  render();
  canvas.bring(partsOf(player.step));
  remember();
  tellStep();
  $('side').querySelector('.step.on')?.scrollIntoView({ block: 'nearest' });
}

const TROUBLE = {
  unset: 'What this step is about wasn’t chosen yet.',
  elsewhere: 'What this step is about isn’t shown by this link.',
  moved: 'The connection of this step goes between others now.',
  itself: 'This flow would lead to itself.',
};

function bar() {
  const b = $('bar');
  b.hidden = !player;
  if (!player) return b.replaceChildren();
  const s = player.step;
  const f = m.byId.flows.get(player.flow);
  const out = [el('div', { class: 'row' },
    iconButton('Previous step (Left)', 'back', { 'data-keep': 'previous', disabled: !player.hasPrevious(), onclick: () => move(() => player.previous()) }),
    iconButton('Next step (Right)', 'next', { 'data-keep': 'next', disabled: !player.hasNext(), onclick: () => move(() => player.next()) }),
    el('div', { class: 'told' }, el('small', {}, `${f.name} · ${s.number} · ${stepWord(s)}`), el('strong', {}, stepName(s))),
    iconButton(everything ? 'Dim what the step isn’t about' : 'Show everything', 'eye', { 'data-keep': 'eye', 'aria-pressed': String(everything), class: everything ? 'on' : '', onclick: () => { everything = !everything; render(); } }),
    iconButton('Stop (Escape)', 'close', { onclick: () => stop() }))];
  if (s.title && s.who.length) out.push(el('p', { class: 'weak' }, s.who.join(' to '), s.along ? `: ${s.along}` : ''));
  if (s.trouble) out.push(el('p', { class: 'bad' }, TROUBLE[s.trouble]));
  if (s.detail.length) out.push(el('div', { class: 'text detail' }, blocks(s.detail)));
  if (pathsOf(s).length) {
    const parallel = s.kind === 'parallel';
    out.push(el('p', { class: 'weak' }, parallel ? 'These happen at once. Look at them one by one:' : 'One of these is taken:'));
    out.push(el('div', { class: 'row wrap' }, s.paths.map((p) => {
      const was = parallel ? player.hasSeen(p.id) : player.chosen(s.id) === p.id;
      return button(p.name, { class: 'choice' + (was ? ' on' : ''), 'aria-pressed': String(was), 'data-keep': 'p' + p.id, onclick: () => move(() => player.take(p.id)) }, el('b', {}, p.number), ' ', p.name || 'Path without a name');
    })));
  }
  if (s.kind === 'subflow') {
    const { flow, why } = player.leadsTo();
    if (flow) out.push(el('p', {}, `“${flow.name}” has ${allSteps(flow.steps).length} steps.`), el('div', { class: 'row' }, button('Follow it', { class: 'first', 'data-keep': 'follow', onclick: () => move(() => player.follow()) }, 'Follow it'), button('Skip it', { disabled: !player.hasNext(), onclick: () => move(() => player.next()) })));
    else if (why === 'within') out.push(el('p', { class: 'weak' }, 'It’s being told already, so it can only be skipped.'));
    else if (why === 'empty') out.push(el('p', { class: 'weak' }, 'It has no steps yet, so it can only be skipped.'));
  }
  const within = player.parallel();
  const from = player.from && m.byId.flows.get(player.from);
  if (within || from) {
    const on = within && around(f.steps, s.id).filter((a) => a.step.id === within.id).pop();
    out.push(el('div', { class: 'row wrap' },
      on ? el('small', {}, `${on.path.number}  ${on.path.name}`) : null,
      within ? button('Go on after these paths', { onclick: () => move(() => player.rejoin()) }) : null,
      from ? button(`Return to “${from.name}”`, { onclick: () => move(() => player.comeBack()) }) : null));
  }
  b.replaceChildren(...out);
}

// ------------------------------------------------------------------- the filters

function filters() {
  const things = new Map();
  const count = (set) => set.forEach((f) => things.set(f, (things.get(f) || 0) + 1));
  const on = diagram ? [diagram.placements.map((p) => p.object), diagram.edges.map((e) => e.connection)] : [[], []];
  on[0].forEach((i) => m.byId.objects.has(i) && count(ofShown(m.byId.objects.get(i), m.byId.objects)));
  on[1].forEach((i) => m.byId.connections.has(i) && count(ofConnection(m.byId.connections.get(i))));
  const turn = (mine, other, f) => {
    other.delete(f);
    if (!mine.delete(f)) mine.add(f);
    render();
    remember(true);
  };
  const row = (f, name, color) => {
    const dot = el('i', { class: 'dot' });
    if (color) dot.style.background = color;
    return el('li', { class: 'facet' }, dot, el('span', {}, name, ' ', el('small', {}, String(things.get(f) || 0))),
      button('Focus', { class: 'mini' + (focus.has(f) ? ' on' : ''), 'aria-pressed': String(focus.has(f)), 'aria-label': `Focus ${name}`, 'data-keep': 'focus' + f, onclick: () => turn(focus, hide, f) }, 'Focus'),
      button('Hide', { class: 'mini' + (hide.has(f) ? ' on' : ''), 'aria-pressed': String(hide.has(f)), 'aria-label': `Hide ${name}`, 'data-keep': 'hide' + f, onclick: () => turn(hide, focus, f) }, 'Hide'));
  };
  const l = (kind, all) => el('ul', { class: 'plain' }, all.map((x) => row(`${kind}:${x.id}`, x.name, x.color)));
  const groups = [...new Set(m.tags.map((t) => t.group))];
  const some = focus.size + hide.size > 0;
  const away = hidden(m.byId.objects, hide).size;
  return [
    heading('Filters'),
    el('p', { class: 'weak' }, 'Point out or leave out what has something in common. It changes nothing for others. The numbers are for this diagram.'),
    some ? button('Clear all', { 'data-keep': 'clear', onclick: () => { focus.clear(); hide.clear(); render(); remember(); } }) : null,
    away ? el('p', { class: 'weak' }, `${away} objects are left out, here and on other diagrams.`) : null,
    groups.map((g) => part(g || 'Tags', l('tag', m.tags.filter((t) => t.group === g)))),
    m.technologies.length ? part('Technologies', l('technology', m.technologies)) : null,
    part('Status', l('status', Object.entries(statusWord).map(([id, name]) => ({ id, name })))),
    m.teams.length ? part('Teams', l('team', m.teams)) : null,
  ];
}

// ----------------------------------------------------------------------- sharing

function copied(field, b) {
  field.select();
  const done = () => { b.textContent = 'Copied'; };
  // some frames don't let anything be copied. Then it's selected, at least
  navigator.clipboard?.writeText(field.value).then(done, () => { b.textContent = 'Press Ctrl+C'; });
}

const SIZES = { wide: ['100%', '480'], small: ['480', '320'], medium: ['640', '420'], large: ['960', '600'] };

function share() {
  const whole = `${location.origin}${base}#${hash()}`;
  const field = el('input', { readonly: true, value: whole, 'aria-label': 'Address', onfocus: (e) => e.target.select() });
  const out = [heading('Share'), el('p', { class: 'weak' }, 'This address opens what you see now. Whoever gets it sees what you do, so only give it to those it’s for.'),
    el('div', { class: 'row' }, field, button('Copy', { class: 'first', onclick: (e) => copied(field, e.currentTarget) }, 'Copy'))];
  if (m.embeds) {
    const code = el('textarea', { readonly: true, rows: 6, 'aria-label': 'Code', spellcheck: 'false', onfocus: (e) => e.target.select() });
    const select = el('select', { 'aria-label': 'Size', onchange: () => write() }, [['wide', 'As wide as there’s room'], ['small', 'Small, 480 × 320'], ['medium', 'Medium, 640 × 420'], ['large', 'Large, 960 × 600']].map(([v, n]) => el('option', { value: v }, n)));
    const write = () => {
      const [w, h] = SIZES[select.value];
      const f = el('iframe', { src: whole.replace('/view/', '/embed/'), title: m.title, width: w, height: h, loading: 'lazy', referrerpolicy: 'no-referrer', sandbox: 'allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox' });
      f.style.border = '0';
      code.value = f.outerHTML;
    };
    write();
    out.push(part('In another page', el('p', { class: 'weak' }, 'Only the pages that were allowed for this link can show it.'), select, code, button('Copy', { class: 'first', onclick: (e) => copied(code, e.currentTarget) }, 'Copy')));
  } else {
    out.push(part('In another page', el('p', { class: 'weak' }, 'This link can’t be put into other pages. Whoever made it can allow that.')));
  }
  return out;
}

// ----------------------------------------------------------------- when it's over

// Takes everything away that was shown, and says why.
function shut(e) {
  busy++;
  if (!(e instanceof Shut) && !(e instanceof TypeError)) console.error(e);
  const had = m;
  if (!(e instanceof Shut) || e.status >= 500) {
    // the server is away. What's shown can stay, as nobody took it back
    if (had) return offline(true);
    return message('The server can’t be reached now', 'Try it again later.', button('Try again', { class: 'first', onclick: () => location.reload() }));
  }
  stream?.abort();
  stream = null;
  m = diagram = player = selected = null;
  trail = [];
  document.title = 'Excalipanel';
  canvas.clear();
  document.querySelectorAll('header, main').forEach((x) => { x.hidden = true; });
  ['tree', 'side', 'way', 'tools', 'left', 'bar', 'title', 'label', 'said', 'zoom'].forEach((i) => $(i).replaceChildren());
  if (e.word === 'sso') return signIn(!!session);
  if (e.word === 'password') {
    // whoever said who they are just now hasn't been asked for it yet
    const again = !!session && !signedIn;
    signedIn = false;
    return password(again ? 'Enter the password again. It was changed, or it’s been a while.' : '');
  }
  message('Nothing to see here', e.message);
}

function message(title, text, ...more) {
  document.body.classList.add('waiting');
  $('message').hidden = false;
  $('message').replaceChildren(el('h1', {}, title), el('p', {}, text), ...more);
}

// ------------------------------------------------------- saying who one is

let signedIn = false;
const kept = place + '-view';

/** What was in view is kept while somebody is away to sign in, as the address comes back with something else. */
function leave() {
  try {
    sessionStorage.setItem(kept, location.hash);
  } catch { /* then it begins with what comes first */ }
  location.href = base + '/sso';
}

function signIn(again) {
  keep(null);
  const go = framed
    ? el('a', { href: base + location.hash, target: '_blank', rel: 'noopener', class: 'button first' }, 'Open it in a tab')
    : button('Sign in', { class: 'first', onclick: leave }, 'Sign in');
  message('Sign in to look at this', (again ? 'It’s been a while, or it isn’t shared with everybody any more. ' : '')
    + 'Whoever shares it wants to know who looks. You get no account by it, and see only this.' + (framed ? ' That can’t be done inside of another page.' : ''), el('p', {}, go));
}

/** Somebody comes back from signing in. What's in the address says where to get the session, once. */
async function comeBack() {
  const code = new URLSearchParams(location.hash.slice(1)).get('sso');
  if (!code) return;
  let hash = '';
  try {
    hash = sessionStorage.getItem(kept) || '';
    sessionStorage.removeItem(kept);
  } catch { /* as before */ }
  history.replaceState(null, '', base + hash);
  const r = await asked('/sso', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ code }) });
  keep((await r.json()).session);
  signedIn = true;
}

function password(why) {
  const field = el('input', { type: 'password', name: 'password', autocomplete: 'off', maxlength: 200, 'aria-label': 'Password', 'aria-describedby': 'why' });
  const said = el('p', { id: 'why', role: 'alert', class: 'bad' }, why);
  // not a form, as a frame may not send any
  const send = async () => {
    if (!field.value || enter.disabled) return field.focus();
    enter.disabled = true;
    said.textContent = '';
    try {
      const r = await asked('/password', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ password: field.value }) });
      keep((await r.json()).session);
      field.value = '';
      await begin();
    } catch (x) {
      field.value = '';
      said.textContent = x instanceof Shut ? x.message : 'The server can’t be reached now. Try it again later.';
      enter.disabled = false;
      field.focus();
    }
  };
  const enter = button('Look at it', { class: 'first', onclick: send }, 'Look at it');
  field.addEventListener('keydown', (e) => { if (e.key === 'Enter') send(); });
  const form = el('div', {}, el('div', { class: 'row' }, field, enter), said);
  message('This link needs a password', 'Whoever gave you the link knows it.', form,
    ...(framed ? [el('p', {}, el('a', { href: base + location.hash, target: '_blank', rel: 'noopener' }, 'Open it in a tab instead'))] : []));
  if (!framed) field.focus();
}

// ------------------------------------------------------------------ what's new

let stream = null;
let wait = 1000;

function offline(is) {
  $('note').hidden = !is && !!diagram;
  if (is) $('note').textContent = 'Not connected. What’s here can be out of date.';
}

// Listens for changes. The events only say that there's something new, and it's fetched like the first time.
async function listen() {
  stream?.abort();
  const mine = stream = new AbortController();
  try {
    const r = await asked('/events', { signal: mine.signal });
    offline(false);
    wait = 1000;
    const reader = r.body.pipeThrough(new TextDecoderStream()).getReader();
    let rest = '';
    let name = '';
    for (;;) {
      const { value, done } = await reader.read();
      if (done) break;
      rest += value;
      let end;
      while ((end = rest.indexOf('\n')) >= 0) {
        const line = rest.slice(0, end).trim();
        rest = rest.slice(end + 1);
        if (line.startsWith('event:')) name = line.slice(6).trim();
        else if (line.startsWith('data:')) await told(name, JSON.parse(line.slice(5)));
      }
    }
  } catch (e) {
    if (mine.signal.aborted) return;
    if (e instanceof Shut && e.status < 500 && e.status !== 429) return shut(e);
  }
  if (mine !== stream || mine.signal.aborted || !m) return;
  offline(true);
  setTimeout(() => mine === stream && m && listen(), wait);
  wait = Math.min(wait * 2, 30000);
}

async function told(name, data) {
  if (name === 'closed') return refresh();
  if ((name === 'ready' || name === 'changed') && m && data.print !== m.print) return refresh();
}

// Gets all of it again, and stays where it is.
async function refresh() {
  let x;
  try {
    x = indexed(await (await asked('/model')).json());
  } catch (e) {
    return shut(e);
  }
  if (!m) return;
  m = x;
  document.title = m.title;
  for (const l of [focus, hide]) for (const f of [...l]) if (!f.startsWith('status:') && !m.byId[f.split(':')[0]].has(f.split(':')[1])) l.delete(f);
  if (player) {
    player.flows = m.byId.flows;
    if (!player.isValid()) player = null;
  }
  if (record && !beside.find(m, record.kind, record.id)) record = null;
  if (selected && !m.byId.objects.has(selected) && !m.byId.connections.has(selected)) selected = null;
  trail = trail.filter((d) => m.byId.diagrams.has(d));
  const d = m.byId.diagrams.get(diagram?.id) || m.byId.diagrams.get(m.start.diagram);
  const gone = diagram && d?.id !== diagram.id;
  await open(d, gone ? null : diagram && canvas.camera);
  render();
  tiles();
  if (gone) say('The diagram was deleted. This is another one.');
}

// -------------------------------------------------------------------- the frame

function frameIt() {
  if (framed) document.body.classList.add('framed');
}

addEventListener('popstate', () => {
  if (!m || location.hash.slice(1) === written) return;
  trail.pop();
  take(false);
});

// what a browser kept of the page from before isn't shown again without asking
addEventListener('pageshow', (e) => { if (e.persisted) location.reload(); });
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', async () => {
  if (theme || !m) return paintTheme();
  paintTheme();
  if (diagram) await open(diagram, canvas.camera);
  render();
});

addEventListener('keydown', (e) => {
  if (!m || e.ctrlKey || e.metaKey || e.altKey) return;
  const typing = e.target.closest?.('input, textarea, select');
  if (e.key === 'Escape') {
    if (typing) return typing.blur();
    if (player) stop();
    else if (selected || side) { side = null; choose(null, true); }
    return;
  }
  if (typing) return;
  const onStage = e.target === $('stage') || e.target === document.body || $('stage').contains(e.target);
  const does = {
    '+': () => canvas.zoom(1.25), '=': () => canvas.zoom(1.25), '-': () => canvas.zoom(1 / 1.25), 0: () => canvas.fit(),
    '/': () => { if (!m.alone) { shows = true; render(); $('search').focus(); } },
  };
  if (player && !e.target.closest?.('pre')) Object.assign(does, { ArrowRight: () => move(() => player.next()), ArrowLeft: () => move(() => player.previous()) });
  else if (onStage) Object.assign(does, { ArrowRight: () => canvas.pan(-60, 0), ArrowLeft: () => canvas.pan(60, 0), ArrowDown: () => canvas.pan(0, -60), ArrowUp: () => canvas.pan(0, 60) });
  const f = does[e.key];
  if (f) {
    e.preventDefault();
    f();
  }
});

paintTheme();
comeBack().catch(() => {}).then(begin);
