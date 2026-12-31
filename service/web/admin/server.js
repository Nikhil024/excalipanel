// Pages about where an organization is reached, where its data is, what it pays, its year, and the server itself. Used by app.js, and uses what's in there.
'use strict';

const linesOf = t => t.value.split(/[\s,;]+/).filter(Boolean);
const moment = t => new Date(t).toLocaleString('en', { day: 'numeric', month: 'short', year: 'numeric', hour: 'numeric', minute: '2-digit' });

/** What everybody has to know of an update that's coming. */
function plannedNote() {
  const p = about.planned;
  return p && h('div', { class: 'note', role: 'note' }, h('p', {}, h('strong', {}, `This server is updated on ${moment(p.starts)}.`), ` It takes about ${many(p.minutes, 'minute')}. What you change in the app meanwhile is kept there, and sent after that.`),
    h('details', {}, h('summary', {}, `What’s new in ${p.version}`), h('p', { class: 'text' }, p.about)));
}

// ------------------------------------------------------------------------------------- how it's reached

async function doorsPage({ o, to }) {
  const v = await get(to + '/doors');
  const row = x => {
    const at = `${to}/hosts/${x.id}`;
    return h('div', { class: 'card' }, h('div', { class: 'head' }, h('h3', {}, x.proven ? h('a', { href: x.address }, x.host) : x.host), h('div', { class: 'row' }, x.missing ? mark('Its record is missing', 'bad') : x.proven ? mark('In use', 'good') : mark('Not proven yet'),
      act('Remove…', { class: 'danger', 'aria-label': `Remove ${x.host}` }, () => ask(`Remove ${x.host}?`, h('p', {}, 'Links that begin with this name don’t work any more, and whoever is signed in there has to sign in again.'), 'Remove', async () => { await api('DELETE', at); await render(); }, true)))),
    (!x.proven || x.missing) && [h('p', {}, x.missing ? 'Put this TXT record back, or the name stops working soon:' : 'Have whoever runs your DNS add two records. This one shows that the name is yours:'), toCopy('A TXT record with the name', x.record), toCopy('And this content', x.value),
      !x.proven && toCopy('And a CNAME for ' + x.host + ', which leads to', v.server),
      h('div', { class: 'row' }, act('Look for it', { class: 'main' }, async () => { const n = await api('POST', at + '/check', {}); await render(); say(n.proven && !n.missing ? `${x.host} is yours` : 'The record isn’t there yet. It can take some hours until a new one is seen.', !n.proven); }), x.checked && h('span', { class: 'weak' }, `Looked for it ${within(when(x.checked))}`))]);
  };
  const name = h('input', { required: true, placeholder: 'diagrams.example.com' });
  const r = v.rules, text = (l, p) => h('textarea', { value: l.join('\n'), spellcheck: false, placeholder: p });
  const allow = text(r.allow, '203.0.113.0/24'), deny = text(r.deny, ''), inC = text(r.allowCountries, 'DE'), outC = text(r.denyCountries, '');
  const you = v.you.address ? `You come from ${v.you.address}${v.you.country ? `, in ${v.you.country}` : ''}.` : 'This server isn’t told where you come from, so whoever runs it has to look at how its proxy is set up first.';
  return [
    section('A name of your own', h('p', { class: 'weak' }, 'Your pages, links and the API are there, and nothing of others is. People still sign in at ' + v.server + ', and come back by themselves.'), v.hosts.map(row),
      form(async () => { await api('POST', to + '/hosts', { host: name.value }); await render(); }, h('div', { class: 'row ends' }, h('div', { class: 'grows' }, field('Another name', name)), h('button', {}, 'Add')))),
    section('From where it can be opened', h('p', {}, 'Without any of these, from everywhere. It counts for everything: pages, the app, programs, and links that others have. ', h('strong', {}, you)),
      form(async () => { await api('PUT', to + '/doors', { allow: linesOf(allow), deny: linesOf(deny), allowCountries: linesOf(inC), denyCountries: linesOf(outC) }); await render(); say('Saved'); },
        h('div', { class: 'two' }, field('Only from these addresses and networks', allow, 'One on each line'), field('Never from these', deny, 'Also if they’re within the others')),
        v.knowsCountries ? h('div', { class: 'two' }, field('Also from these countries', inC, 'Two letters each'), field('Never from these countries', outC, 'Whoever’s country isn’t known is kept out then too')) : h('p', { class: 'weak' }, 'Countries can be chosen once whoever runs the server gives it a file that tells which address is where.'),
        h('div', {}, h('button', {}, 'Save'))),
      h('p', { class: 'weak' }, 'You can’t keep yourself out. If everybody is out after all, whoever runs the server can lift it.')),
  ];
}

// ------------------------------------------------------------------------------------- where data is

function othersTable(l) {
  return h('table', { class: 'log' }, h('thead', {}, h('tr', {}, ['Who', 'What they get', 'Why', 'Chosen by'].map(t => h('th', { scope: 'col' }, t)))),
    h('tbody', {}, l.map(x => h('tr', {}, h('td', { 'data-of': 'Who' }, h('strong', {}, x.who)), h('td', { 'data-of': 'What they get' }, x.what), h('td', { 'data-of': 'Why' }, x.why), h('td', { 'data-of': 'Chosen by' }, x.chosen)))));
}

function placePart(v) {
  const r = v.rehearsal;
  return [
    section('Where it is', h('p', {}, v.place ? [h('strong', {}, v.place), '. That’s what whoever runs the server says. The program can’t know.'] : 'Whoever runs the server hasn’t said where it stands.', v.dedicated && ' It’s for one organization only.'),
      h('table', { class: 'log' }, h('thead', {}, h('tr', {}, ['What', 'Where', 'For how long'].map(t => h('th', { scope: 'col' }, t)))), h('tbody', {}, v.stored.map(s => h('tr', {}, h('td', { 'data-of': 'What' }, s.what), h('td', { 'data-of': 'Where' }, h('div', {}, s.where, s.folder && [' ', h('code', {}, s.folder)])), h('td', { 'data-of': 'For how long' }, s.kept))))),
      h('p', {}, 'Encrypted: ', v.database ? v.database.encryption : v.encryption ? v.encryption : 'no. Whoever has the disk can read it.'),
      h('p', {}, v.backups.count ? `${many(v.backups.count, 'backup')}, the last one ${within(when(v.backups.last))}. ` : 'There’s no backup yet. ',
        r ? (r.worked ? `Everything was got back from one ${within(when(r.time))}, only to see that it works.` : h('span', { class: 'bad' }, `Getting everything back was tried ${within(when(r.time))}, and it didn’t work.`)) : 'None was tried out yet.')),
    section('Who else gets something', h('p', { class: 'weak' }, 'Worked out from what’s set now. Nobody else is sent anything by this server. Whoever runs it can read everything that it keeps, as with any server.'), othersTable(v.others)),
  ];
}

async function dataPage({ to }) {
  return placePart(await get(to + '/whereabouts'));
}

// -------------------------------------------------------------------------------------------- bills

const money = (n, c) => new Intl.NumberFormat('en', { style: 'currency', currency: c }).format(n / 100);

async function billsPage({ o, to, isAdmin }) {
  const v = await get(to + '/bills'), c = v.offer.currency, admin = v.mayChange;
  const plan = v.offer.plans.find(p => p.key === v.plan);
  const states = { trial: `You’re trying it out until ${day(v.trialEnds)}. Everybody can do everything until then.`, paid: `Paid until ${day(v.paidUntil)}. After that it goes on by itself.`, ending: `Paid until ${day(v.paidUntil)}, and then it ends.`,
    failing: 'The last payment didn’t work. It’s tried again each day for two weeks, and everything goes on until then.', over: 'It’s over. Everything is still there, and can be looked at and exported, but not changed.' };
  const choose = () => {
    const which = pick(v.offer.plans.map(p => [p.key, `${p.name}: ${money(p.editor, c)} for an editor, ${money(p.admin, c)} for an admin`]), v.plan || v.offer.plans[0].key);
    const n = (value, min) => h('input', { type: 'number', min, required: true, value: String(value) });
    const editors = n(Math.max(v.used.editors, v.seats.editors), 0), admins = n(Math.max(v.used.admins, v.seats.admins, 1), 1);
    const sum = h('p', { 'aria-live': 'polite' });
    const count = () => { const p = v.offer.plans.find(x => x.key === which.value); sum.textContent = `${money(p.editor * editors.value + p.admin * admins.value, c)} for 30 days. ${p.landscapes ? `Room for ${many(p.landscapes, 'landscape')}.` : 'As many landscapes as you like.'}`; };
    for (const e of [which, editors, admins]) e.oninput = count;
    count();
    ask('Choose a plan', [field('Plan', which), h('div', { class: 'row' }, field('Editors', editors), field('Admins', admins)), h('p', { class: 'weak' }, 'Whoever only looks costs nothing. More than now begins at once, less with the next 30 days.'), sum], 'Choose it', async () => { await api('PUT', to + '/bills/plan', { plan: which.value, editors: Number(editors.value), admins: Number(admins.value) }); await render(); say('That’s your plan now'); });
  };
  const card = () => { const which = pick([['works', 'A card that works'], ['declined', 'A card that’s declined']], 'works'); ask('How do you pay?', [h('p', {}, 'This is play money, to try it out. Nobody is charged anything.'), field('Card', which)], 'Use it', async () => { await api('PUT', to + '/bills/card', { card: which.value }); await render(); }); };
  const people = async () => {
    const all = (await get(to + '/members')).filter(m => m.role !== 'admin');
    const boxes = all.map(m => { const w = pick([['', 'Doesn’t see them'], ['look', 'Looks at them'], ['manage', 'Looks after them']], v.managers.includes(m.user) ? 'manage' : v.billers.includes(m.user) ? 'look' : ''); return Object.assign(field(m.name, w), { user: m.user, w }); });
    ask('Who else sees bills?', [h('p', {}, 'Whoever looks after them can also choose the plan and how it’s paid. What they may do with landscapes stays the same, and admins do all of this anyway.'), h('div', { class: 'choices card' }, boxes)], 'Save', async () => { await api('PUT', to + '/bills/people', { people: boxes.filter(b => b.w.value).map(b => b.user), managers: boxes.filter(b => b.w.value === 'manage').map(b => b.user) }); await render(); });
  };
  return [
    v.till === 'sandbox' && h('div', { class: 'note' }, h('p', {}, 'This server takes play money only. Nobody is charged anything.')),
    section(plan ? plan.name : 'No plan yet', h('p', { class: v.state === 'over' || v.state === 'failing' ? 'bad' : '' }, states[v.state]), h('p', {}, v.state === 'trial' ? `${many(v.used.editors, 'editor')} and ${many(v.used.admins, 'admin')} now.` : `${v.used.editors} of ${many(v.seats.editors, 'seat')} for editors and ${v.used.admins} of ${v.seats.admins} for admins are taken.`),
      v.next && h('p', {}, `From ${day(v.paidUntil)} on: ${many(v.next.editors, 'editor')} and ${many(v.next.admins, 'admin')}.`),
      admin && h('div', { class: 'row' }, act(v.hasCard ? 'Change how you pay…' : 'Say how you pay…', { class: v.hasCard ? '' : 'main' }, card), act(plan ? 'Change the plan…' : 'Choose a plan…', { class: v.hasCard ? 'main' : '' }, choose),
        plan && (v.ends ? act('Go on after all', {}, async () => { await api('POST', to + '/bills/plan/keep', {}); await render(); }) : act('End it…', { class: 'danger' }, () => ask('End the plan?', h('p', {}, `It goes on until ${day(v.paidUntil)}, which is paid. After that everything can still be looked at and exported.`), 'End it', async () => { await api('DELETE', to + '/bills/plan'); await render(); }, true))), v.mayName && act('Who else sees bills…', {}, people))),
    section('Invoices', v.invoices.length === 0 ? nothing('None yet.') : h('table', {}, h('thead', {}, h('tr', {}, ['Number', 'When', 'What for', 'Total'].map(t => h('th', { scope: 'col' }, t)))),
      h('tbody', {}, v.invoices.map(i => h('tr', {}, h('td', {}, String(i.number)), h('td', {}, day(i.time)), h('td', {}, i.lines.map(l => h('div', {}, l.count > 1 ? `${l.what}, ${l.count} × ${money(l.each, i.currency)}` : l.what))), h('td', { class: 'end' }, money(i.total, i.currency))))))),
  ];
}

// --------------------------------------------------------------------------------------------- a year

async function yearPage({ o, to }) {
  const now = new Date().getFullYear(), year = Number(new URLSearchParams(location.search).get('of')) || now;
  const v = await get(`${to}/recap?year=${year}`);
  const both = n => `${many(n.changes, 'change')} to diagrams and flows, and they were looked at ${many(n.views, 'time')}`;
  const more = v.landscapes.length > 0;
  return [
    section(v.over ? `${year} in ${o.name}` : `${year} so far`, !more ? nothing('Nothing was looked at or changed that you may see.') : [h('p', {}, `${both(v.all)}.`), h('p', {}, h('strong', {}, `${many(v.yours.changes, 'of these changes was yours', 'of these changes were yours')}, and you looked ${many(v.yours.views, 'time')}.`))],
      h('p', {}, h('a', { href: `?of=${year - 1}` }, String(year - 1)), year < now && [' · ', h('a', { href: `?of=${year + 1}` }, String(year + 1))])),
    more && section('By landscape', h('ul', { class: 'list' }, v.landscapes.map(l => h('li', {}, h('div', { class: 'what' }, h('a', { href: '/landscapes/' + l.id }, l.name)), h('span', { class: 'weak' }, `${many(l.changes, 'change')}, ${many(l.views, 'look')}`))))),
    h('p', { class: 'weak' }, v.since && `It’s only counted since ${day(new Date(v.since).getTime())}. `, 'What was yours is known since 90 days before you turned this on. Only you see this, and only what you may look at is counted. You can turn it off under your name.'),
  ];
}

// ------------------------------------------------------------------------------------------ the server

const KINDS = { 'account.made': 'Made an account', 'account.password-reset': 'Gave somebody a new password to choose', 'account.turned-off': 'Turned an account off', 'account.turned-on': 'Turned an account on', 'account.taken-over': 'Gave those of the identity provider accounts', 'restore.rehearsed': 'Got everything back from a backup, to try it', 'version.started': 'Began to run another version', 'version.went-back': 'Went back to a copy', 'release.announced': 'Announced an update', 'release.reminded': 'Reminded of an update', 'release.done': 'The update was done', 'release.called-off': 'Called an update off' };

function recordText(e) {
  const d = e.details;
  switch (e.kind) {
    case 'restore.rehearsed': return e.worked ? `${d.backup}: ${many(d.landscapes, 'landscape')}, ${many(d.changes, 'change')}, ${many(d.people, 'person', 'people')}` : `${d.backup}: ${d.why}`;
    case 'version.started': return [d.version, d.before && `before: ${d.before}`, d.backup && `copy from before: ${d.backup}`].filter(Boolean).join(', ');
    case 'version.went-back': return `To ${d.to}. What was there is in ${d.putAside}`;
    case 'account.taken-over': return many(d.accounts, 'account');
    case 'account.made': case 'account.password-reset': case 'account.turned-off': case 'account.turned-on': return d.email;
    default: return [d.version, d.hoursOfNotice !== undefined && `${d.hoursOfNotice} hours before`, d.told && `${many(d.told, 'mail')}`, d.urgent].filter(Boolean).join(', ');
  }
}

async function operations() {
  if (!about.operator) return gone();
  const v = await get('/operations'), open = v.releases.find(r => !r.ended);
  const plan = () => {
    const version = h('input', { required: true, maxLength: 60 }), what = h('textarea', { required: true, maxLength: 4000 }), urgent = h('input', { maxLength: 1000 });
    const start = new Date(Date.now() + (v.notice + 1) * 3600000);
    start.setMinutes(0, 0, 0);
    const local = new Date(start - start.getTimezoneOffset() * 60000).toISOString().slice(0, 16);
    const begins = h('input', { type: 'datetime-local', required: true, value: local }), takes = h('input', { type: 'number', min: 1, max: 1440, value: '10', required: true });
    ask('Announce an update', [field('Version', version), h('div', { class: 'row' }, field('When', begins), field('Minutes', takes)), field('What changes, for everybody', what), field(`Why it can’t wait for ${v.notice} hours, if it can’t`, urgent)], 'Announce it', async () => { await api('POST', '/releases', { version: version.value, starts: new Date(begins.value).getTime(), minutes: Number(takes.value), about: what.value, urgent: urgent.value }); await start_(); say('Everybody is told'); });
  };
  const start_ = async () => { about = await get('/about'); await render(); };
  show('This server', h('h1', {}, 'This server'),
    section('Updates', open ? h('div', { class: 'card' }, h('div', { class: 'head' }, h('h3', {}, `${open.version}, on ${moment(open.starts)}`), h('div', { class: 'row' }, open.starts <= Date.now() && act('It’s done', { class: 'main' }, async () => { await api('POST', `/releases/${open.id}/done`, {}); await start_(); }),
      act('Call it off…', { class: 'danger' }, () => ask('Call it off?', h('p', {}, 'Whoever was told of it is told that too.'), 'Call it off', async () => { await api('DELETE', '/releases/' + open.id); await start_(); }, true)))), h('p', { class: 'text' }, open.about), h('p', { class: 'weak' }, `About ${many(open.minutes, 'minute')}. Announced ${within(when(open.created))}.`))
      : [h('p', {}, `None is planned. People are told ${v.notice} hours before, on their pages, and admins by mail as well.`), h('div', {}, act('Announce an update…', { class: 'main' }, plan))]),
    about.accounts && await accountsPart(),
    placePart(v.place),
    h('div', { class: 'row' }, v.place.backups.count > 0 && act('Try the last backup out now', {}, async () => { const r = await api('POST', '/operations/rehearsal', {}); await render(); say(`All of it can be got back: ${many(r.landscapes, 'landscape')}, ${many(r.people, 'person', 'people')}`); }), h('a', { class: 'button', href: '/api/operations/evidence' }, 'Download what there is to show')),
    section('What was done', h('table', { class: 'log' }, h('thead', {}, h('tr', {}, ['When', 'What', 'Outcome'].map(t => h('th', { scope: 'col' }, t)))), h('tbody', {}, v.record.map(e => h('tr', {}, h('td', { 'data-of': 'When' }, h('time', { dateTime: new Date(e.time).toISOString() }, moment(e.time))), h('td', { 'data-of': 'What' }, h('div', {}, KINDS[e.kind] || e.kind, h('p', { class: 'weak' }, recordText(e)))), h('td', { 'data-of': 'Outcome' }, e.worked ? mark('Done') : mark('Failed', 'bad')))))),
      h('p', { class: 'weak' }, 'Nothing in here can be changed or deleted.')));
}
