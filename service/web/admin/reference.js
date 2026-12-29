// What programs can ask for, to be read by people: made from the description that the server has of itself. It's used by app.js, and uses what's
// in there.
'use strict';

const KEYS = { read: 'A key that reads', write: 'A key that changes things', admin: 'A key for admins' };

/** What a value is, in a few words, with a way to look at what it's made of. */
function typeOf(s, all) {
  if (s === true || !s) return ['anything'];
  if (s.$ref) {
    const name = s.$ref.split('/').pop();
    const words = wordsOf(all[name]);
    return words ? [words.join(', ')] : [h('a', { href: '#type-' + name }, name)];
  }
  const some = s.anyOf || s.oneOf;
  if (some) return some.filter(x => x.type !== 'null').flatMap((x, i) => [i ? ' or ' : '', ...typeOf(x, all)]);
  if (s.enum) return [s.enum.join(', ')];
  if (s.const !== undefined) return [String(s.const)];
  const t = [s.type].flat().filter(x => x && x !== 'null')[0];
  if (t === 'array') return ['list of ', ...typeOf(s.items, all)];
  if (t === 'object') return typeof s.additionalProperties === 'object' ? ['names with ', ...typeOf(s.additionalProperties, all)] : ['object'];
  return [{ string: 'text', integer: 'whole number', number: 'number', boolean: 'yes or no' }[t] || 'anything'];
}

function wordsOf(s) {
  if (!s || s.properties) return null;
  if (s.const !== undefined) return [s.const];
  if (s.enum) return s.enum;
  const l = (s.oneOf || []).map(wordsOf);
  return l.length && l.every(Boolean) ? l.flat() : null;
}

function fieldTable(rows, all) {
  return h('table', {}, h('tbody', {}, rows.map(([name, s, needed, about]) => h('tr', {}, h('th', { scope: 'row' }, h('code', {}, name), needed && h('span', { class: 'weak' }, ' needed')),
    h('td', {}, typeOf(s, all)), h('td', { class: 'weak' }, about || s.description || '')))));
}

const fieldsOf = s => Object.entries(s.properties || {}).map(([k, v]) => [k, v, (s.required || []).includes(k)]);

async function reference() {
  const r = await fetch('/api/v1/openapi.json');
  if (!r.ok) throw new Error('The description can’t be loaded.');
  const d = await r.json(), all = d.components.schemas;
  const ops = Object.entries(d.paths).flatMap(([path, m]) => Object.entries(m).map(([method, o]) => ({ path, method: method.toUpperCase(), ...o }))).sort((a, b) => (a.operationId < b.operationId ? -1 : 1));
  const groups = [...new Set(ops.map(o => o.tags[0]))];
  const spoken = g => { const t = g.replace(/([A-Z])/g, ' $1').toLowerCase(); return t[0].toUpperCase() + t.slice(1); };

  const detail = o => {
    const own = o.parameters.filter(p => p.name), body = o.requestBody && Object.entries(o.requestBody.content)[0];
    const good = Object.values(o.responses).find(a => a.content && a.description), gives = good && Object.entries(good.content)[0];
    const show = s => { const t = s.$ref && all[s.$ref.split('/').pop()]; return t && t.properties ? fieldTable(fieldsOf(t), all) : h('p', {}, typeOf(s, all)); };
    return [h('p', { class: 'weak' }, `${KEYS[o['x-needs']]}. Counts as ${{ read: 'looking', write: 'changing', import: 'an import', export: 'an export' }[o['x-counts-as']]}.`),
      own.length > 0 && [h('h4', {}, 'In the address'), fieldTable(own.map(p => [p.name, p.schema, p.required, p.description]), all)],
      body && [h('h4', {}, body[0] === 'application/json' ? 'What’s sent' : `What’s sent: ${body[0]}`), show(body[1].schema)],
      h('h4', {}, 'What comes back'), !gives ? h('p', {}, 'Nothing, once it’s done.') : gives[1].schema ? h('p', {}, typeOf(gives[1].schema, all)) : h('p', {}, 'A file: ' + Object.keys(good.content).join(', '))];
  };
  const rows = ops.map(o => {
    const inside = h('div', { class: 'inside' });
    const e = h('details', { id: o.operationId, class: 'operation', ontoggle: () => { if (e.open && !inside.childNodes.length) inside.append(...detail(o).flat(9).filter(Boolean)); } },
      h('summary', {}, h('span', { class: 'method is-' + o.method.toLowerCase() }, o.method), ' ', h('code', {}, o.path), ' ', h('span', {}, o.summary)), inside);
    e.words = [o.operationId, o.path, o.summary, o.method].join(' ').toLowerCase();
    e.group = o.tags[0];
    return e;
  });
  const types = Object.entries(all).filter(([, s]) => !wordsOf(s)).map(([name, s]) => h('details', { id: 'type-' + name, class: 'operation' }, h('summary', {}, h('code', {}, name), ' ', h('span', {}, s.description || '')),
    h('div', { class: 'inside' }, s.properties && fieldTable(fieldsOf(s), all),
      // one of several, such as the kinds of steps of a flow
      (s.oneOf || s.anyOf || []).map((x, i) => [h('p', { class: 'weak' }, x.description || (i ? 'Or' : s.properties ? 'And one of these' : 'One of these')), x.properties ? fieldTable(fieldsOf(x), all) : h('p', {}, typeOf(x, all))]),
      !s.properties && !s.oneOf && !s.anyOf && h('p', {}, typeOf(s, all)))));
  const parts = groups.map(g => h('section', { 'aria-label': spoken(g) }, h('h2', {}, spoken(g)), rows.filter(e => e.group === g)));
  const none = nothing('Nothing fits.');
  none.hidden = true;
  const find = h('input', { type: 'search', placeholder: 'Such as connections, or export', oninput: () => {
    const words = find.value.toLowerCase().split(/\s+/).filter(Boolean);
    for (const e of rows) e.hidden = !words.every(w => e.words.includes(w));
    for (const p of parts) p.hidden = ![...p.querySelectorAll('.operation')].some(e => !e.hidden);
    none.hidden = parts.some(p => !p.hidden);
    typesPart.hidden = words.length > 0;
  } });
  const typesPart = section('What things are made of', types);
  show('API', h('h1', {}, 'What programs can ask for'),
    h('p', {}, `Version ${d.info.version} of the API, with ${ops.length} operations. All addresses are after `, h('code', {}, location.origin + '/api/v1'), ', and a key goes into the header ', h('code', {}, 'Authorization: Bearer exk_…'), '.'),
    h('p', {}, h('a', { href: '/api/v1/openapi.json' }, 'The same for programs'), ', as OpenAPI 3.1. ', h('a', { href: HOME + '/blob/main/docs/architecture/api.md', rel: 'noreferrer' }, 'How it works'), ', with examples.'),
    field('Find an operation', find), none, parts, typesPart);
  const open = () => {
    const e = document.getElementById(decodeURIComponent(location.hash.slice(1)));
    if (e && e.tagName === 'DETAILS') {
      if (e.closest('section').hidden || e.hidden) { find.value = ''; find.dispatchEvent(new Event('input')); }
      e.open = true;
      e.scrollIntoView();
    }
  };
  window.onhashchange = open;
  open();
}
