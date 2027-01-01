// Contracts, channels and documents, as they're shown at the side. What's in a contract is only asked for when it's looked at.

import { blocks, button, el, icon, outside } from './words.js';

const KINDS = { contract: 'contracts', channel: 'channels', document: 'documents' };
export const kindWord = { contract: 'Contract', channel: 'Channel', document: 'Document' };

export const allOf = (m) => Object.values(KINDS).reduce((n, k) => n + m[k].length, 0);
export const find = (m, kind, id) => (KINDS[kind] ? m[KINDS[kind]].find((x) => x.id === id) : undefined);

// Every record with an object or a diagram.
export function about(m, id) {
  const has = (l) => l.includes(id);
  return [
    ...m.contracts.filter((c) => has(c.providers) || has(c.consumers)).map((c) => ['contract', c, has(c.providers) ? 'offers' : 'uses']),
    ...m.channels.filter((c) => has(c.producers) || has(c.consumers) || c.object === id).map((c) => ['channel', c, has(c.producers) ? 'puts something in' : has(c.consumers) ? 'takes something out' : 'stands for it']),
    ...m.documents.filter((d) => has(d.objects) || has(d.diagrams)).map((d) => ['document', d, '']),
  ];
}

const words = { contract: (c) => [c.kind, c.version].filter(Boolean).join(' '), channel: (c) => [c.broker, c.topic].filter(Boolean).join(' · '), document: () => 'Document' };

export function row(kind, x, more, open) {
  return el('li', {}, button(x.name, { class: 'item two', 'data-keep': 'w' + x.id, onclick: () => open(kind, x.id) }, icon(kind, 15), el('span', {}, x.name, el('small', {}, more || words[kind](x)))));
}

export function list(m, open) {
  const part = (title, kind) => (m[KINDS[kind]].length ? el('section', {}, el('h3', {}, title), el('ul', {}, m[KINDS[kind]].map((x) => row(kind, x, '', open)))) : null);
  return [el('h2', { tabindex: -1 }, 'Written next to it'), part('Documents', 'document'), part('Contracts', 'contract'), part('Channels', 'channel')];
}

// What was opened of a contract stays open while everything around it is made anew.
let kept = { of: '', what: null };

const small = (t) => (t ? el('small', {}, t) : null);

function fields(l) {
  return el('ul', { class: 'fields' }, l.map((f) => el('li', {},
    el('code', {}, f.name || 'without a name'), ' ', small([f.type || f.kind, f.required || f.needed ? 'needed' : ''].filter(Boolean).join(', ')), f.description || f.about ? el('p', { class: 'weak' }, f.description || f.about) : null,
    f.fields?.length ? fields(f.fields) : null)));
}

function outline(o) {
  if (o.trouble) return el('p', { class: 'bad' }, `It can’t be read: ${o.trouble}`);
  const fold = (title, ...what) => el('details', {}, el('summary', {}, title), el('div', { class: 'inside' }, what));
  const operation = (i) => fold([i.verb ? el('b', {}, i.verb + ' ') : '', el('span', { class: i.deprecated ? 'old' : '' }, i.name), i.summary ? small(' ' + i.summary) : null],
    i.description ? el('p', {}, i.description) : null, (i.parts || []).map((p) => el('section', {}, el('h3', {}, p.name, ' ', small(p.type)), p.description ? el('p', {}, p.description) : null, p.fields ? fields(p.fields) : null)));
  return [
    el('p', { class: 'weak' }, [o.language, o.title, o.version].filter(Boolean).join(' · ')),
    (o.groups || []).map((g) => el('section', {}, g.name ? el('h3', {}, g.name) : null, (g.operations || []).map(operation))),
    o.types?.length ? el('section', {}, el('h3', {}, 'Types'), o.types.map((t) => fold([t.name, small(' ' + [t.sort, t.is].filter(Boolean).join(', '))], t.description ? el('p', {}, t.description) : null, t.fields ? fields(t.fields) : null, t.values ? fields(t.values) : null))) : null,
  ];
}

// `use` has `nameOf`, `open` for records, `goTo` for objects, `go` for diagrams, `asked` for the server and `save` for a file.
export function show(m, kind, x, use) {
  const one = (id) => el('li', {}, button(use.nameOf(id), { class: 'link', onclick: () => use.goTo(id) }, use.nameOf(id)));
  const part = (title, l) => (l?.length ? el('section', {}, el('h3', {}, title), el('ul', { class: 'plain' }, l)) : null);
  const top = [el('h2', { tabindex: -1 }, x.name), el('p', { class: 'weak' }, kindWord[kind], kind === 'document' ? '' : ` · ${words[kind](x)}`)];
  if (kind === 'document') {
    return [
      ...top, el('div', { class: 'text' }, blocks(x.text)),
      part('Files', (x.files || []).map((f) => el('li', {}, button(`Save ${f.name}`, { class: 'link', onclick: () => use.save(f) }, f.name), small(' ' + f.size)))),
      part('About', x.objects.map(one)),
      part('Diagrams', x.diagrams.map((d) => el('li', {}, button(use.nameOf(d), { class: 'link', onclick: () => use.go(d) }, use.nameOf(d))))),
    ];
  }
  if (kind === 'channel') {
    return [
      ...top, el('div', { class: 'text' }, blocks(x.description)), part('Puts something in', x.producers.map(one)), part('Takes something out', x.consumers.map(one)), part('Stands for it', x.object ? [one(x.object)] : []),
      x.fields.length ? el('section', {}, el('h3', {}, 'A message'), fields(x.fields)) : null,
    ];
  }
  const of = `${m.print} ${x.id}`;
  const had = kept.of === of;
  const inside = had ? kept.what : el('div', { class: 'contract', 'aria-live': 'polite' }, x.has ? el('p', { class: 'weak' }, 'Loading…') : null);
  kept = { of, what: inside };
  if (x.has && !had) {
    use.asked(`/contracts/${encodeURIComponent(x.id)}`).then((r) => r.json()).then((o) => inside.replaceChildren(...[outline(o)].flat(9).filter(Boolean)))
      .catch((e) => { kept.of = ''; inside.replaceChildren(el('p', { class: 'bad' }, e.message)); });
  }
  return [...top, el('div', { class: 'text' }, blocks(x.description)), part('Servers', x.servers.map((s) => el('li', {}, outside(s.url, s.url), small(' ' + (s.about || ''))))), part('Offered by', x.providers.map(one)), part('Used by', x.consumers.map(one)), inside];
}
