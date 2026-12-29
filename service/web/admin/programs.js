// The page for what other programs may do: keys, and how much they ask for. It's used by app.js, and uses what's in there.
'use strict';

const LEVELS = [['read', 'Reads'], ['write', 'Reads and changes'], ['admin', 'Also looks after people and landscapes']];

/** Shows a secret once, to be copied before the dialog is closed. */
function showOnce(title, secret, what) {
  const d = ask(title, [h('p', {}, h('strong', {}, `Copy ${what} now. `), 'It’s shown this once, and nobody can look it up later.'), toCopy(what[0].toUpperCase() + what.slice(1), secret)], 'I have it', async () => {});
  // there's nothing to cancel any more
  [...d.querySelectorAll('button')].pop().remove();
}

async function programsPage({ o, to }) {
  const keysOn = o.settings.integrations;
  const [keys, landscapes, usage] = await Promise.all([get(to + '/keys'), get(to + '/landscapes'), get(to + '/usage?days=30')]);
  const nameOf = id => (landscapes.find(l => l.id === id) || { name: 'A landscape that’s gone' }).name;
  const alive = k => !k.revoked && !(k.ends && k.ends < Date.now());

  const add = act('New key…', { disabled: !keysOn }, () => {
    const name = h('input', { required: true, maxLength: 120, placeholder: 'Such as Nightly sync' });
    const level = pick(LEVELS, 'read');
    const days = pick([['30', '30 days'], ['90', '90 days'], ['365', 'A year'], ['', 'No end']], '90');
    const where = pick([['all', 'All, also new ones'], ['some', 'Only these']], landscapes.length ? 'some' : 'all');
    const some = landscapes.map(l => Object.assign(check(l.name, false), { landscape: l.id }));
    const list = h('div', { class: 'card', role: 'group', 'aria-label': 'Landscapes' }, some);
    const fit = () => { list.hidden = where.value === 'all'; };
    where.onchange = fit;
    fit();
    ask('New key', [field('What it’s for', name, 'It’s the name on what the key changes.'), field('What it does', level), field('In which landscapes', where), list, field('Works for', days)], 'Make it', async () => {
      const chosen = some.filter(c => c.input.checked).map(c => c.landscape);
      if (where.value === 'some' && !chosen.length) throw new Error('Choose a landscape, or all of them.');
      const k = await api('POST', to + '/keys', { name: name.value, level: level.value, landscapes: where.value === 'all' ? null : chosen, days: days.value ? Number(days.value) : null });
      await render();
      setTimeout(() => showOnce(`${name.value} is ready`, k.key, 'the key'));
    });
  });

  const row = k => {
    const at = `${to}/keys/${k.id}`;
    const about = [LEVELS.find(l => l[0] === k.level)[1], k.landscapes ? 'in ' + (k.landscapes.map(nameOf).join(', ') || 'no landscape any more') : 'in all landscapes'].join(' ');
    const times = [`Made by ${k.madeBy || 'somebody'} ${within(when(k.created))}`, k.used ? `used ${within(when(k.used))}` : 'never used', alive(k) && k.ends && `works until ${day(k.ends)}`, k.oldEnds > Date.now() && `the one before it works until ${day(k.oldEnds)}`].filter(Boolean).join(', ');
    return h('li', {}, h('div', { class: 'what' }, h('span', {}, k.name, ' ', !k.person && h('code', {}, k.start + '…')), h('p', { class: 'weak' }, k.person ? `An assistant that ${k.person} let in. ${about}` : about), h('p', { class: 'weak' }, times)),
      k.revoked ? mark('Revoked') : alive(k) ? null : mark('Ended'),
      alive(k) && !k.person && act('Change the secret…', { 'aria-label': `Change the secret of ${k.name}` }, () => {
        const hours = pick([['0', 'Nothing, it stops at once'], ['24', 'It works for another day'], ['168', 'It works for another week']], '24');
        ask(`Change the secret of ${k.name}?`, [h('p', {}, 'You get a new one, for all places that use it.'), field('What happens to the one before', hours)], 'Change it', async () => {
          const n = await api('POST', at + '/rotate', { hours: Number(hours.value) });
          await render();
          setTimeout(() => showOnce(`${k.name} has a new secret`, n.key, 'the key'));
        });
      }),
      !k.revoked && act('Revoke…', { class: 'danger', 'aria-label': `Revoke ${k.name}` }, () => ask(`Revoke ${k.name}?`, h('p', {}, 'What uses it stops working at once, and for good. What it changed stays.'), 'Revoke', async () => { await api('DELETE', at); await render(); }, true)));
  };

  return [
    section('Keys', h('div', { class: 'head' }, h('p', { class: 'weak' }, 'With a key another program reads or changes landscapes over the API. ', h('a', { href: '/api/v1/openapi.json' }, 'What it can ask for')), add),
      !keysOn && h('p', { class: 'nothing' }, 'Keys don’t work, as other programs aren’t let in. That’s in the settings.'),
      keys.length === 0 ? nothing('No keys yet.') : h('ul', { class: 'list' }, keys.map(row))),
    usagePart(usage, keys),
  ];
}

function usagePart({ days, limits }, keys) {
  const kinds = [['read', 'Looked'], ['write', 'Changed'], ['import', 'Imported'], ['export', 'Exported']];
  const by = new Map();
  for (const d of days) {
    const k = by.get(d.key) || by.set(d.key, { all: {}, refused: 0 }).get(d.key);
    k.all[d.meter] = (k.all[d.meter] || 0) + d.count;
    k.refused += d.refused;
  }
  const name = id => (keys.find(k => k.id === id) || { name: 'A key that’s gone' }).name;
  return section('Used in the last 30 days', by.size === 0 ? nothing('Nothing was asked for.') : h('table', {}, h('thead', {}, h('tr', {}, h('th', {}, 'Key'), kinds.map(k => h('th', { class: 'number' }, k[1])), h('th', { class: 'number' }, 'Too much'))),
    h('tbody', {}, [...by].map(([id, u]) => h('tr', {}, h('th', { scope: 'row' }, name(id)), kinds.map(k => h('td', { class: 'number' }, String(u.all[k[0]] || 0))), h('td', { class: 'number' }, String(u.refused)))))),
  h('p', { class: 'weak' }, `All keys together can look ${limits.read} times in a minute, change something ${limits.write} times, import ${limits.import} times and export ${limits.export} times. What’s more than that is refused.`));
}
