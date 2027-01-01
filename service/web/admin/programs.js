// The page for what other programs may do: keys, and how much they ask for. It's used by app.js, and uses what's in there.
'use strict';

const LEVELS = [['read', 'Reads'], ['write', 'Reads and changes'], ['admin', 'Also looks after people and landscapes'], ['report', 'Only tells of releases and what runs']];

/** Shows a secret once, to be copied before the dialog is closed. */
function showOnce(title, secret, what) {
  const d = ask(title, [h('p', {}, h('strong', {}, `Copy ${what} now. `), 'It’s shown this once, and nobody can look it up later.'), toCopy(what[0].toUpperCase() + what.slice(1), secret)], 'I have it', async () => {});
  // there's nothing to cancel any more
  [...d.querySelectorAll('button')].pop().remove();
}

async function programsPage({ o, to }) {
  const keysOn = o.settings.integrations;
  const [keys, landscapes, usage, hooks, sent] = await Promise.all([get(to + '/keys'), get(to + '/landscapes'), get(to + '/usage?days=30'), get(to + '/webhooks'), get(to + '/webhook-events')]);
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
    section('Keys', h('div', { class: 'head' }, h('p', { class: 'weak' }, 'With a key another program reads or changes landscapes over the API. ', h('a', { href: '/reference' }, 'What it can ask for')), add),
      !keysOn && h('p', { class: 'nothing' }, 'Keys don’t work, as other programs aren’t let in. That’s in the settings.'),
      keys.length === 0 ? nothing('No keys yet.') : h('ul', { class: 'list' }, keys.map(row))),
    usagePart(usage, keys),
    ...webhooksPart({ to, keysOn, landscapes, nameOf, ...hooks, sent }),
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

const FAMILIES = {
  object: 'Objects', connection: 'Connections', domain: 'Domains', diagram: 'Diagrams', 'diagram-group': 'Groups of diagrams', flow: 'Flows', tag: 'Tags', 'tag-group': 'Groups of tags',
  technology: 'Technologies', version: 'Versions', proposal: 'Proposals', review: 'Reviews', release: 'Releases',
  decision: 'Decisions', comment: 'Comments', task: 'Tasks', violation: 'Broken rules',
};
/** Who a webhook is for. The address of the last three is a secret. */
const FORMS = { signed: 'A program', slack: 'A channel in Slack', teams: 'A channel in Teams', discord: 'A channel in Discord' };
const WHERE = {
  signed: 'It has to begin with https, and be reachable from the internet.', slack: 'The address of an incoming webhook, which begins with https:' + '//hooks.slack.com/services/.',
  teams: 'The address that a workflow for webhooks shows once it’s saved. It’s at logic.azure.com or powerplatform.com.', discord: 'The address of a webhook from the settings of the channel, which begins with https:' + '//discord.com/api/webhooks/.',
};
const HOW = { created: 'new', changed: 'changed', deleted: 'deleted' };
/** What's chosen of a kind if it isn't all of it, such as `object.created`. */
const someOf = (w, f) => w.events.filter(e => e.startsWith(f + '.'));
const howOf = some => some.map(e => HOW[e.split('.')[1]]).join(' and ') + ' ones';
const eventsOf = w => Object.keys(FAMILIES).filter(f => w.events.includes(f) || someOf(w, f).length).map(f => FAMILIES[f] + (w.events.includes(f) ? '' : ` (${howOf(someOf(w, f))})`)).join(', ');
const WHY = { answered: 'it answered with an error', 'no-address': 'its address isn’t found, or isn’t one on the internet', 'no-connection': 'nobody answers there', 'too-slow': 'it takes too long to answer' };
const OFF = { failing: 'nothing got through for hours', gone: 'it answered that nothing more is wanted', 'secret-gone': 'the server can’t make its secret any more. Change the secret, and turn it on again' };
const SENT = { waiting: ['Waits', ''], delivered: ['Arrived', 'good'], failed: ['Given up', 'bad'], stopped: ['Not sent', ''] };

function webhooksPart({ to, keysOn, landscapes, nameOf, webhooks, families, sent }) {
  /** Asks for all of a webhook. `w` is how it is, or nothing for a new one. */
  const edit = (w, done) => {
    const form = pick(Object.entries(FORMS), w ? w.form : 'signed', { disabled: !!w });
    const name = h('input', { required: true, maxLength: 120, value: w ? w.name : '', placeholder: 'Such as Service catalog' });
    const secret = w && w.form !== 'signed';
    const url = h('input', { required: !secret, type: 'url', maxLength: 2000, value: w && !secret ? w.url : '', placeholder: secret ? w.url + '/…' : 'https:' + '//' });
    const about = h('p', { class: 'weak' });
    const texts = check('Also what people wrote in comments and tasks', !!(w && w.texts), 'Without it there’s only where that is. For a channel it’s the same with reviews and with what proposals are about. What’s only for some is never told.');
    const tell = () => { about.textContent = secret ? 'It’s kept encrypted and not shown again. Leave it empty if it stays the same.' : WHERE[form.value]; };
    form.onchange = tell;
    tell();
    const kinds = families.map(f => {
      const some = w ? someOf(w, f) : [];
      const c = check(FAMILIES[f], w ? w.events.includes(f) || some.length > 0 : ['object', 'connection'].includes(f), some.length > 0 && `Only ${howOf(some)}`);
      // what a program chose finer than this page can isn't lost
      c.read = () => c.input.checked ? some.length ? some : [f] : [];
      return c;
    });
    const where = pick([['all', 'All, also new ones'], ['some', 'Only these']], w && w.landscapes ? 'some' : 'all');
    const which = landscapes.map(l => Object.assign(check(l.name, !!(w && w.landscapes && w.landscapes.includes(l.id))), { landscape: l.id }));
    const list = h('div', { class: 'card', role: 'group', 'aria-label': 'Landscapes' }, which);
    const fit = () => { list.hidden = where.value === 'all'; };
    where.onchange = fit;
    fit();
    ask(w ? `Change ${w.name}` : 'New webhook', [
      field('What it’s for', name), field('Who it’s for', form), field('Where it’s sent', url), about,
      h('fieldset', {}, h('legend', {}, 'What it’s told of'), h('div', { class: 'choices' }, kinds)), texts, field('In which landscapes', where), list,
      h('p', { class: 'weak' }, 'Whoever is there gets to know what these are called and what’s written about them.'),
    ], w ? 'Change it' : 'Make it', async () => {
      const [events, chosen] = [kinds.flatMap(k => k.read()), which.filter(c => c.input.checked).map(c => c.landscape)];
      if (!events.length) throw new Error('Choose what it’s told of.');
      if (where.value === 'some' && !chosen.length) throw new Error('Choose a landscape, or all of them.');
      const v = { name: name.value, events, texts: texts.input.checked, landscapes: where.value === 'all' ? null : chosen };
      if (!w) v.form = form.value;
      if (url.value) v.url = url.value;
      await done(v);
    });
  };

  const add = act('New webhook…', { disabled: !keysOn }, () => edit(null, async v => {
    const n = await api('POST', to + '/webhooks', v);
    await render();
    // nobody at the other end of a chat looks at a signature
    if (v.form === 'signed') setTimeout(() => showOnce(`${v.name} is ready`, n.secret, 'the secret'));
    else say(`${v.name} is ready. Send a test to see that it arrives`);
  }));

  const row = w => {
    const at = `${to}/webhooks/${w.id}`;
    const change = async v => { await api('PATCH', at, v); await render(); };
    const state = !w.active ? mark('Off', w.offWhy && 'bad') : w.failing ? mark('Failing', 'bad') : null;
    const told = !w.active ? w.offWhy && `The server turned it off, as ${OFF[w.offWhy]}.` : w.failing && `Nothing gets through, as ${WHY[w.why]}. The first time was ${within(when(w.failing))}. It’s tried again for hours, and then turned off.`;
    const times = [`Made by ${w.madeBy || 'somebody'} ${within(when(w.created))}`, w.worked ? `got through ${within(when(w.worked))}` : 'nothing got through yet', w.waiting > 0 && many(w.waiting, 'event') + ' to send', w.oldEnds > Date.now() && `signed with both secrets until ${day(w.oldEnds)}`].filter(Boolean).join(', ');
    return h('li', {}, h('div', { class: 'what' }, h('span', {}, w.name), h('p', {}, w.form === 'signed' ? h('code', {}, w.url) : [FORMS[w.form] + ', at ', h('code', {}, w.url + '/…')]), h('p', { class: 'weak' }, `${eventsOf(w)} in ${w.landscapes ? w.landscapes.map(nameOf).join(', ') || 'no landscape any more' : 'all landscapes'}`),
      h('p', { class: 'weak' }, times), told && h('p', { class: 'bad' }, told)), state,
    act(w.active ? 'Turn off' : 'Turn on', { 'aria-label': `Turn ${w.name} ${w.active ? 'off' : 'on'}` }, () => w.active
      ? ask(`Turn ${w.name} off?`, h('p', {}, 'What isn’t sent yet isn’t sent any more, and it’s never told what happens until it’s on again.'), 'Turn off', () => change({ active: false }))
      : change({ active: true })),
    act('Send a test', { 'aria-label': `Send a test to ${w.name}`, disabled: !keysOn }, async () => {
      const r = await api('POST', at + '/test');
      // a workflow answers before it writes anything
      say(r.arrived ? (w.form === 'teams' ? `The workflow of ${w.name} took the test. If it isn’t in the channel, its run history says why` : `The test arrived at ${w.name}`) : `The test didn’t arrive, as ${WHY[r.why] || 'something went wrong'}${r.status ? ` (${r.status})` : ''}`);
    }),
    act('Change…', { 'aria-label': `Change ${w.name}` }, () => edit(w, change)),
    w.form === 'signed' && act('Change the secret…', { 'aria-label': `Change the secret of ${w.name}` }, () => {
      const hours = pick([['0', 'Nothing is signed with it any more'], ['24', 'It’s also signed with it for another day'], ['168', 'It’s also signed with it for another week']], '24');
      ask(`Change the secret of ${w.name}?`, [h('p', {}, 'Whoever gets the events needs the new one to check them.'), field('What happens to the one before', hours)], 'Change it', async () => {
        const n = await api('POST', at + '/secret', { hours: Number(hours.value) });
        await render();
        setTimeout(() => showOnce(`${w.name} has a new secret`, n.secret, 'the secret'));
      });
    }),
    act('Delete…', { class: 'danger', 'aria-label': `Delete ${w.name}` }, () => ask(`Delete ${w.name}?`, h('p', {}, 'Nothing is sent there any more, and what was sent isn’t listed any more.'), 'Delete', async () => { await api('DELETE', at); await render(); }, true)));
  };

  return [
    section('Webhooks', h('div', { class: 'head' }, h('p', { class: 'weak' }, 'With a webhook another program, or a channel in Slack, Teams or Discord, is told as soon as something is changed.'), add),
      !keysOn && h('p', { class: 'nothing' }, 'Nothing is sent, as other programs aren’t let in. That’s in the settings.'),
      webhooks.length === 0 ? nothing('No webhooks yet.') : h('ul', { class: 'list' }, webhooks.map(row))),
    webhooks.length > 0 && sentPart({ to, nameOf, webhooks, sent }),
  ];
}

/** What was sent in the last 30 days. It's loaded piece by piece, for all of them or for some. */
function sentPart({ to, nameOf, webhooks, sent }) {
  const hookOf = id => webhooks.find(w => w.id === id) || { name: 'A webhook that’s gone' };
  const hook = pick([['', 'All webhooks'], ...webhooks.map(w => [w.id, w.name])], '', { 'aria-label': 'Webhook' });
  const state = pick([['', 'All events'], ...Object.entries(SENT).map(([k, v]) => [k, v[0]])], '', { 'aria-label': 'What became of it' });
  const body = h('tbody', {});
  const table = h('table', {}, h('thead', {}, h('tr', {}, ['Event', 'About', 'Webhook', 'When', 'What became of it', ''].map(t => h('th', {}, t)))), body);
  const none = nothing('Nothing was sent.');
  const more = act('Show more', {}, () => load(more.next));
  const row = e => {
    const w = hookOf(e.webhook);
    const about = [e.status ? `Answer ${e.status}` : WHY[e.why], e.tries > 1 && `tried ${e.tries} times`, e.state === 'waiting' && e.next && e.next > Date.now() && `again ${clock(e.next)}`].filter(Boolean).join(', ');
    return h('tr', {}, h('td', {}, h('code', {}, e.type)), h('td', { 'data-of': 'About' }, h('div', {}, h('div', {}, e.name || e.record), h('p', { class: 'weak' }, nameOf(e.landscape)))), h('td', { 'data-of': 'Webhook' }, w.name),
      h('td', { 'data-of': 'When' }, h('span', { title: new Date(e.time).toLocaleString('en') }, when(e.time))), h('td', { 'data-of': 'What became of it' }, h('div', {}, mark(...SENT[e.state]), about && h('p', { class: 'weak' }, about[0].toUpperCase() + about.slice(1)))),
      h('td', { class: 'end' }, e.state !== 'waiting' && w.active && act('Send again', { 'aria-label': `Send ${e.type} of ${e.name || e.record} again` }, async () => {
        await api('POST', `${to}/webhooks/${e.webhook}/events/${e.id}/resend`);
        await load();
        say('It’s sent again, as the same event');
      })));
  };
  const show = (v, after) => {
    if (!after) body.replaceChildren();
    body.append(...v.events.map(row));
    more.next = v.next;
    more.hidden = !v.next;
    table.hidden = body.children.length === 0;
    none.hidden = !table.hidden;
  };
  const load = async after => {
    const q = new URLSearchParams(Object.entries({ webhook: hook.value, state: state.value, before: after }).filter(x => x[1]));
    show(await get(`${to}/webhook-events?${q}`), after);
  };
  hook.onchange = state.onchange = () => load().catch(failed);
  show(sent);
  return section('Sent in the last 30 days', h('div', { class: 'row' }, hook, state, act('Look again', {}, () => load())), table, none, h('div', {}, more));
}

const clock = t => new Date(t).toLocaleString('en', { weekday: 'short', hour: 'numeric', minute: '2-digit' });
