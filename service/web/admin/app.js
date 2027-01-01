// The pages for signed-in people. Whatever comes from the server is only ever put in as text, and what somebody may do is decided
// there: what's left out here is only left out so that nobody tries in vain.
'use strict';

const HOME = 'https://github.com/Nikhil024/excalipanel';
const DAY = 86400000;
let about = {}, me = null;

// ------------------------------------------------------------------------------------- making things

/** An element. What's in `props` is set as a property, or as an attribute if there's a dash in it. */
function h(tag, props, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (k.includes('-') || k === 'for' || k === 'role' || k === 'list') e.setAttribute(k, v);
    else e[k === 'class' ? 'className' : k] = v;
  }
  e.append(...children.flat(9).filter(c => c !== null && c !== undefined && c !== false));
  return e;
}

let ids = 0;
function field(label, input, hint) {
  input.id = input.id || 'f' + ++ids;
  const h1 = hint && h('p', { class: 'weak', id: input.id + '-hint' }, hint);
  if (hint) input.setAttribute('aria-describedby', input.id + '-hint');
  return h('div', { class: 'field' }, h('label', { for: input.id }, label), input, h1);
}

function check(label, on, hint, change) {
  const i = h('input', { type: 'checkbox', checked: on, id: 'f' + ++ids, onchange: change && (() => change(i.checked)) });
  if (hint) i.setAttribute('aria-describedby', i.id + '-hint');
  const e = h('div', { class: 'check' }, i, h('div', {}, h('label', { for: i.id }, label), hint && h('p', { class: 'weak', id: i.id + '-hint' }, hint)));
  e.input = i;
  return e;
}

function pick(options, value, props) {
  return h('select', props || {}, options.map(([v, text]) => h('option', { value: v, selected: v === value }, text)));
}

const nothing = (...t) => h('p', { class: 'nothing' }, ...t);
const mark = (text, how) => h('span', { class: 'mark' + (how ? ' is-' + how : '') }, text);
const section = (title, ...inside) => h('section', { 'aria-label': title }, h('h2', {}, title), ...inside);

let hush;
function say(text, bad) {
  const box = document.getElementById('said');
  box.replaceChildren(h('p', { class: bad ? 'bad' : '' }, text));
  // a dialog is above everything else, so it has to be said in there
  const open = document.querySelector('dialog[open]');
  (open || document.body).append(box);
  clearTimeout(hush);
  hush = setTimeout(() => box.replaceChildren(), bad ? 9000 : 4000);
}

function day(t) {
  return new Date(t).toLocaleDateString('en', { day: 'numeric', month: 'short', year: 'numeric' });
}
function when(t) {
  if (!t) return 'Never';
  const ago = Date.now() - t;
  if (ago < 0) return day(t);
  if (ago < 3600000) return ago < 120000 ? 'Just now' : Math.floor(ago / 60000) + ' minutes ago';
  if (ago < DAY) return ago < 7200000 ? '1 hour ago' : Math.floor(ago / 3600000) + ' hours ago';
  return ago < 7 * DAY ? (ago < 2 * DAY ? 'Yesterday' : Math.floor(ago / DAY) + ' days ago') : day(t);
}
const many = (n, one, more) => n + ' ' + (n === 1 ? one : more || one + 's');

// --------------------------------------------------------------------------------------- the server

async function api(method, path, body) {
  const headers = { 'X-Excalipanel': '1' };
  if (body !== undefined) headers['Content-Type'] = 'application/json';
  let r;
  try {
    r = await fetch('/api' + path, { method, headers, body: body === undefined ? undefined : JSON.stringify(body) });
  } catch {
    throw new Error('The server can’t be reached. Look at your connection, and try again.');
  }
  const v = r.status === 204 ? null : await r.json().catch(() => null);
  if (r.ok) return v;
  throw Object.assign(new Error((v && v.message) || 'That didn’t work. Load the page again.'), { status: r.status, word: v && v.error, signIn: v && v.signIn });
}
const get = path => api('GET', path);

/** The button that was used last, to go back to it once a dialog is gone. */
let used = null;

/** A button that does something once, and says what came of it. */
function act(text, props, f) {
  const b = h('button', { type: 'button', ...props, onclick: async () => {
    if (b.disabled) return;
    used = b;
    b.disabled = true;
    try {
      await f();
    } catch (e) {
      failed(e);
    }
    b.disabled = false;
  } }, text);
  return b;
}

function failed(e) {
  if (e.status === 401) return signIn();
  if (!(e instanceof Error) || e.status === undefined && !/server/.test(e.message)) console.error(e);
  say(e.message, true);
}

function form(f, ...inside) {
  return h('form', { onsubmit: async e => {
    e.preventDefault();
    const b = e.submitter;
    if (b) b.disabled = true;
    try {
      await f(e);
    } catch (x) {
      failed(x);
    }
    if (b) b.disabled = false;
  } }, ...inside);
}

/** Something that has to be answered first. `f` does it, and the dialog stays open if that goes wrong. */
function ask(title, inside, button, f, danger) {
  const d = h('dialog', { 'aria-label': title });
  const close = () => { d.close(); };
  const from = used;
  d.append(form(async e => { if (await f(e) !== false) close(); },
    h('h2', {}, title), ...[inside].flat(),
    h('div', { class: 'row' }, h('button', { class: danger ? 'danger' : 'main' }, button), h('button', { type: 'button', onclick: close }, 'Cancel'))));
  d.addEventListener('close', () => { document.body.append(document.getElementById('said')); d.remove(); if (from && from.isConnected) from.focus(); });
  document.body.append(d);
  d.showModal();
  return d;
}

async function copyText(t) {
  try {
    await navigator.clipboard.writeText(t);
    say('Copied');
  } catch {
    say('Your browser doesn’t allow that. Select it and copy it by hand.', true);
  }
}

function toCopy(label, text) {
  const i = h('input', { readOnly: true, value: text, onfocus: () => i.select() });
  return h('div', { class: 'row ends' }, h('div', { class: 'grows' }, field(label, i)), act('Copy', {}, () => copyText(text)));
}

/** Keys of AI services that the app was to remember in this browser. Whoever uses it after this is somebody else. */
function forgetKeys() {
  try {
    for (const k of Object.keys(localStorage)) if (k.startsWith('excalipanel-key ')) localStorage.removeItem(k);
  } catch { /* nothing is kept here then */ }
}

// ------------------------------------------------------------------------------------ in the app

/** The object that an address is about, such as those in the table of objects have. It goes along to wherever the landscape is opened. */
const objectHere = () => { const o = location.pathname.startsWith('/landscapes/') && new URLSearchParams(location.search).get('object'); return o && /^[\w-]{1,64}$/.test(o) ? o : ''; };
const inApp = l => `excalipanel://open?server=${encodeURIComponent(about.address || location.origin)}&landscape=${encodeURIComponent(l)}` + (objectHere() && '&object=' + objectHere());

/** Browsers don't tell whether there's an app for a link, so what to do without one is said once it's clicked. */
function openButton(l, name, main) {
  return h('a', { class: 'button' + (main ? ' main' : ''), href: inApp(l), 'aria-label': `Open ${name} in the app`, onclick: e => {
    const old = document.getElementById('no-app');
    if (old) old.remove();
    const where = e.currentTarget.closest('li, .card, main > section') || document.getElementById('main');
    where.append(withoutApp(l, location.pathname === '/landscapes/' + l));
  } }, 'Open in the app');
}

/** Only there if the server has what it takes, and for whoever may change it. */
const editButton = (l, name) => about.editor && l.access === 'edit' && h('a', { class: 'button', href: '/edit/' + l.id + (objectHere() && '?object=' + objectHere()), 'aria-label': `Edit ${name} in the browser` }, 'Edit in the browser');

function withoutApp(l, isHere) {
  return h('div', { class: 'note', id: 'no-app' },
    h('p', {}, 'Nothing happened? Excalipanel isn’t on this computer yet, or it’s too old to know such links.'),
    h('p', {}, h('a', { href: HOME, rel: 'noreferrer' }, 'Get it for Windows or Linux'), ', then come back and open the landscape once more.'),
    !isHere && h('p', { class: 'weak' }, 'On a phone, open this page on your computer instead: ', h('a', { href: '/landscapes/' + l }, 'the page of this landscape')));
}

// ---------------------------------------------------------------------------------- what's given

const ROLES = [['viewer', 'Viewer'], ['editor', 'Editor'], ['admin', 'Admin']];
const roleName = r => (ROLES.find(x => x[0] === r) || [r, r])[1];
const ROLE_ABOUT = 'Viewers look and comment. Editors also change what they’re given to edit. Admins do everything, in all landscapes.';
const ACCESS = [['none', 'Nothing'], ['view', 'View'], ['edit', 'Edit']];

/** What somebody may do with landscapes: with all of them, and with some of them something else. */
function given(landscapes, everywhere, grants) {
  const all = pick([['none', 'Nothing'], ['view', 'View'], ['edit', 'Edit']], everywhere);
  const own = landscapes.map(l => [l.id, pick([['', 'The same'], ...ACCESS], grants[l.id] || '', { 'aria-label': `Access to ${l.name}` }), l.name]);
  const e = h('fieldset', {},
    field('All landscapes, also later ones', all),
    landscapes.length > 0 && h('details', { open: Object.keys(grants).length > 0 }, h('summary', {}, 'Something else for some of them'),
      h('ul', { class: 'given' }, own.map(([, s, name]) => h('li', {}, h('span', {}, name), s)))));
  e.read = () => {
    const g = {}, gone = {};
    for (const [id, s] of own) if (s.value) g[id] = s.value; else if (grants[id]) gone[id] = null;
    return { everywhere: all.value, grants: g, all: { ...gone, ...g } };
  };
  return e;
}

/** What somebody has by their teams, where that's more than what they have by themselves. */
function byTeams(p, teamName) {
  const worth = { none: 0, view: 1, edit: p.role === 'viewer' ? 1 : 2 };
  return Object.entries(p.byTeams || {}).flatMap(([landscape, all]) => {
    const own = worth[(p.grants || {})[landscape] || p.everywhere] || 0;
    const best = all.reduce((a, b) => (worth[b.access] > worth[a.access] ? b : a));
    return p.role !== 'admin' && worth[best.access] > own ? [{ landscape, access: worth[best.access] > 1 ? 'edit' : 'view', team: teamName(best.team) || 'a team' }] : [];
  });
}

const teamGiven = (by, landscapes) => h('div', {}, h('h3', {}, 'More by teams'), h('p', { class: 'weak' }, 'The most counts. It’s theirs for as long as they’re in the team.'),
  h('ul', { class: 'given' }, by.map(b => h('li', {}, h('span', {}, (landscapes.find(l => l.id === b.landscape) || {}).name || 'A landscape'), h('span', {}, `${b.access === 'edit' ? 'Edit' : 'View'}, by ${b.team}`)))));

const REASONS = { admin: () => 'as an admin', own: () => 'given to them', everywhere: () => 'as in all landscapes', landscape: () => 'as in the landscape', team: r => `by ${r.name}` };

/** Who may do what with a landscape or a board, and why. `change` has the teams changed, and there's none for who may only look at this. */
function accessPart(title, v, teams, setTeam, more) {
  const word = a => ({ edit: 'Edit', view: 'View', none: 'Nothing' })[a];
  const rest = teams.filter(t => !v.teams.some(x => x.team === t.id));
  const add = pick([['', 'Add a team…'], ...rest.map(t => [t.id, t.name])], '', { 'aria-label': 'Add a team', onchange: () => setTeam(add.value, 'view').catch(failed) });
  return h('section', { 'aria-label': title }, h('h2', {}, title), more,
    h('h3', {}, 'Teams'), v.teams.length === 0 && h('p', { class: 'weak' }, 'No team was given anything here.'),
    h('ul', { class: 'given' }, v.teams.map(t => h('li', {}, h('span', {}, t.name, h('span', { class: 'weak' }, ` (${many(t.people, 'person', 'people')})`)),
      (s => { s.onchange = () => setTeam(t.team, s.value === 'none' ? null : s.value).catch(failed); return s; })(pick([['view', 'View'], ['edit', 'Edit'], ['none', 'Nothing more']], t.access, { 'aria-label': `What ${t.name} may do` }))))),
    rest.length > 0 && h('div', { class: 'row' }, add),
    h('h3', {}, 'People'), h('table', {}, h('thead', {}, h('tr', {}, ['Name', 'May', 'Why'].map(x => h('th', { scope: 'col' }, x)))),
      h('tbody', {}, v.people.filter(p => p.access !== 'none' || p.why.some(r => r.by === 'own')).map(p => h('tr', {}, h('td', {}, p.name), h('td', { 'data-of': 'May' }, word(p.access)), h('td', { 'data-of': 'Why' }, p.why.map(r => REASONS[r.by](r) + (p.why.length > 1 ? ` (${word(r.access || 'edit').toLowerCase()})` : '')).join(', ')))))));
}

// --------------------------------------------------------------------------------------- the frame

function frame() {
  const at = location.pathname;
  const link = (to, text) => h('a', { href: to, 'aria-current': at === to ? 'page' : null }, text);
  document.getElementById('top').replaceChildren(h('div', { class: 'bar' },
    h('a', { class: 'home', href: '/' }, h('img', { src: '/admin/icon.svg', alt: '' }), 'Excalipanel'),
    h('nav', { 'aria-label': 'You' }, about.operator && [link('/operations', 'This server'), link('/proposals', 'Proposed technologies')], link('/account', me.name || me.email),
      act('Sign out', { class: 'plain' }, async () => { forgetKeys(); await api('POST', '/sign-out'); location.href = '/'; }))));
}

function show(title, ...inside) {
  document.title = title ? `${title} · Excalipanel` : 'Excalipanel';
  const m = document.getElementById('main');
  m.className = '';
  m.replaceChildren(...[plannedNote(), ...inside.flat(9)].filter(Boolean));
}

function alone(title, ...inside) {
  document.title = title + ' · Excalipanel';
  const m = document.getElementById('main');
  m.className = 'alone';
  m.replaceChildren(h('h1', {}, title), ...inside.flat(9).filter(Boolean));
}

/** Something that isn't known yet. It's put in once it is. */
function soon(p) {
  const at = h('div', {});
  p.then(e => at.replaceChildren(e));
  return at;
}

const signInAt = other => '/sign-in?' + (other ? 'other=1&' : '') + 'next=' + encodeURIComponent(location.pathname + location.search);

function signIn() {
  document.getElementById('top').replaceChildren();
  if (!about.provider && !about.sso && !about.accounts) {
    return alone('Nobody can sign in here yet', h('p', {}, 'Whoever runs this server has to say first who people sign in with. How that’s done is in its README.'));
  }
  const invited = location.pathname.startsWith('/invitations/'), asked = location.pathname.startsWith('/assistants/');
  alone(invited ? 'You’re invited' : 'Excalipanel',
    h('p', {}, asked ? 'An assistant wants to work with your landscapes. Sign in, and then decide what it may do.' : invited && about.accounts ? 'If you have an account here, sign in with the address that the invitation was sent to. If not, make one below. Then you can accept it.' : invited ? 'Sign in with the address that the invitation was sent to. Then you can accept it.' : 'Architecture diagrams that a team works on together. Sign in to get to your organizations.'),
    about.sso || about.accounts ? chooseHow() : h('p', {}, h('a', { class: 'button main', href: signInAt() }, `Sign in with ${about.provider}`)),
    invited && about.accounts && soon(invitedPart()),
    (about.provider || about.sso) && h('p', { class: 'weak' }, (about.accounts ? 'With the other ways no account is made here. ' : 'No account is made here. ') + (about.sso ? 'Whoever knows you there' : about.provider) + ' tells this server your name and your mail address, and nothing else.'));
}

/** Somebody is in an organization, but has to say so once more by its single sign-on. */
const signInTo = o => `${o.signIn}?next=${encodeURIComponent('/o/' + o.id)}`;

// ---------------------------------------------------------------------------------- the first page

async function home() {
  const orgs = me.organizations;
  const [invitations, joinable, recents] = await Promise.all([get('/invitations'), get('/joinable'), get('/recents')]);
  const more = await Promise.all(orgs.filter(o => !o.signIn).map(async o => ({ o, landscapes: await get(`/organizations/${o.id}/landscapes`), news: await get(`/organizations/${o.id}/news`), steps: await get(`/organizations/${o.id}/first-steps`) })));
  const news = more.flatMap(x => x.news).sort((a, b) => b.time - a.time).slice(0, 10);
  const isNew = more.find(x => x.steps.length > 0 && x.landscapes.length > 0) || (more.length === 1 && more[0].steps.length > 0 && more[0]);
  show('', h('h1', {}, `Hello ${me.name}`),
    me.alone && h('div', { class: 'note' }, h('p', {}, `You came in by single sign-on, which counts only for ${orgs.map(o => o.name).join(', ') || 'one organization'}.`), about.provider && h('p', {}, h('a', { href: '/sign-in?with=provider' }, `Sign in with ${about.provider}`), ' to get to your others.')),
    invitations.map(i => h('div', { class: 'note' }, h('p', {}, `${i.by} invites you to ${i.organization}, as ${roleName(i.role).toLowerCase()}.`),
      act('Accept', { class: 'main' }, async () => { const r = await api('POST', '/invitations/' + i.id); location.href = '/o/' + r.organization; }))),
    joinable.map(joinNote),
    isNew && !more.some(x => x.steps.length === 0 && x.landscapes.length > 0) && firstSteps(isNew),
    h('section', { 'aria-label': 'Organizations' }, h('div', { class: 'head' }, h('h2', {}, 'Your organizations'), me.canAddOrganizations && act('New organization…', {}, newOrganization)),
      orgs.length === 0 && nothing(me.canAddOrganizations ? 'You aren’t in an organization yet. Make one, or have somebody invite you.' : 'You aren’t in an organization yet. Have somebody invite you to theirs.'),
      more.map(({ o, landscapes }) => h('div', { class: 'card' },
        h('div', { class: 'head' }, h('h3', {}, h('a', { href: '/o/' + o.id }, o.name)), h('span', { class: 'weak' }, roleName(o.role))),
        landscapeList(landscapes.slice(0, 5), o, true),
        landscapes.length > 5 && h('p', {}, h('a', { href: '/o/' + o.id }, `All ${landscapes.length} landscapes`)))),
      orgs.filter(o => o.signIn).map(o => h('div', { class: 'card' }, h('div', { class: 'head' }, h('h3', {}, o.name), h('span', { class: 'weak' }, roleName(o.role))), h('p', {}, 'Nobody gets in here without the single sign-on of this organization.'), h('p', {}, h('a', { class: 'button main', href: signInTo(o) }, 'Sign in to it'))))),
    orgs.length > 0 && h('div', { class: 'two' },
      section('Opened last', recents.length === 0 ? nothing('What you open in the app is listed here.') : h('ul', { class: 'list' }, recents.slice(0, 8).map(r =>
        h('li', {}, h('div', { class: 'what' }, h('a', { href: '/landscapes/' + r.landscape }, r.name), h('p', { class: 'weak' }, `${r.within} / ${r.place}`)), h('span', { class: 'weak' }, when(r.time)))))),
      section('What’s new', newsList(news))));
}

function newsList(news) {
  if (news.length === 0) return nothing('Nothing was changed yet.');
  return h('ul', { class: 'list' }, news.map(n => h('li', {}, h('div', { class: 'what' }, h('span', {}, n.label || n.subject || 'A change'),
    h('p', { class: 'weak' }, `${n.author || 'The server'} in ${n.within}`)), h('span', { class: 'weak' }, when(n.time)))));
}

function joinNote(j) {
  const to = '/joinable/' + j.organization;
  if (j.state === 'asked') {
    return h('div', { class: 'note' }, h('p', {}, `You’ve asked to join ${j.name}. An admin there has to look at it.`),
      act('Take it back', {}, async () => { await api('DELETE', to); await render(); }));
  }
  if (j.state === 'declined') return h('div', { class: 'note' }, h('p', {}, `An admin of ${j.name} turned your request down.` + (j.reason ? ` They wrote: ${j.reason}` : '')));
  if (j.mode === 'join') {
    return h('div', { class: 'note' }, h('p', {}, `${j.name} lets everybody with an address of your company in.`),
      act(`Join ${j.name}`, { class: 'main' }, async () => { await api('POST', to, {}); location.href = '/o/' + j.organization; }));
  }
  return h('div', { class: 'note' }, h('p', {}, `${j.name} is an organization of people with an address of your company.`), act('Ask to join…', { class: 'main' }, () => {
    const words = h('textarea', { maxLength: 500 });
    ask(`Ask to join ${j.name}`, [h('p', {}, 'Its admins see your name and your mail address.'), field('What for? They read this too', words)], 'Ask', async () => { await api('POST', to, { words: words.value }); await render(); say('Asked. You’re in as soon as an admin lets you in.'); });
  }));
}

function firstSteps({ o, landscapes, steps }) {
  const l = landscapes[0];
  const texts = {
    app: ['Get the desktop app. ', h('a', { href: HOME, rel: 'noreferrer' }, 'Excalipanel for Windows and Linux'), ' opens the landscapes and changes them. This page is only for organizing.'],
    open: l ? ['Open a landscape in it: ', h('a', { href: '/landscapes/' + l.id }, l.name), '. The app has you sign in once, with this browser.'] : [o.role === 'admin' ? 'Make a landscape here, or publish a file of yours from the app.' : 'Open a landscape in it. There’s none for you yet: ask an admin for one.'],
    change: ['Change something. Others see it right away, and it can be undone.'],
  };
  return h('section', { class: 'note', 'aria-label': 'First steps' }, h('h2', {}, `First steps in ${o.name}`),
    h('ol', { class: 'steps' }, steps.map(s => h('li', { class: s.done ? 'done' : '' }, h('span', {}, texts[s.step], s.done && h('span', { class: 'hidden' }, ' (done)'))))),
    act('Don’t show this again', { class: 'plain' }, async () => { await api('DELETE', `/organizations/${o.id}/first-steps`); await render(); }));
}

function newOrganization() {
  const name = h('input', { required: true, maxLength: 120 });
  ask('New organization', [field('Name', name, 'Such as your company. You’re its admin, and invite others after this.')], 'Make it', async () => {
    const o = await api('POST', '/organizations', { name: name.value });
    location.href = '/o/' + o.id;
  });
}

// ------------------------------------------------------------------------------- an organization

const PARTS = [['', 'Landscapes'], ['boards', 'Boards'], ['people', 'People'], ['teams', 'Teams'], ['technologies', 'Technologies'], ['invitations', 'Invitations'], ['requests', 'Requests'], ['programs', 'Programs'], ['sign-in', 'Single sign-on'], ['access', 'Access'], ['audit', 'Audit log'], ['data', 'Data'], ['bills', 'Bills'], ['year', 'Your year'], ['settings', 'Settings']];

async function organization(id, part) {
  const o = me.organizations.find(x => x.id === id);
  if (!o || !PARTS.some(p => p[0] === part)) return gone();
  if (o.signIn) return alone(o.name, h('p', {}, 'Nobody gets in here without the single sign-on of this organization.'), h('p', {}, h('a', { class: 'button main', href: `${o.signIn}?next=${encodeURIComponent(location.pathname)}` }, 'Sign in to it')));
  const isAdmin = o.role === 'admin';
  const invites = isAdmin || o.role === 'editor' && o.settings.editorsInvite;
  const waiting = isAdmin ? (await get(`/organizations/${id}/requests`)).filter(r => !r.settled).length : 0;
  // only there if there's anything to it: whoever was named for bills finds out by asking
  const bills = about.plans && (isAdmin || await get(`/organizations/${id}/bills`).then(() => true, () => false));
  const there = { bills, year: o.settings.recap && me.preferences.recap === true };
  const parts = PARTS.filter(([p]) => p in there ? there[p] : isAdmin || !['requests', 'programs', 'sign-in', 'access', 'audit', 'data', 'settings'].includes(p) && (p !== 'invitations' || invites));
  if (!parts.some(p => p[0] === part)) return gone();
  const to = `/organizations/${id}`;
  const page = await { '': landscapesPage, boards: boardsPage, people: peoplePage, teams: teamsPage, technologies: technologiesPage, invitations: invitationsPage, requests: requestsPage, programs: programsPage, 'sign-in': signInPage, access: doorsPage, audit: auditPage, data: dataPage, bills: billsPage, year: yearPage, settings: settingsPage }[part]({ o, to, isAdmin });
  show(`${parts.find(p => p[0] === part)[1]} of ${o.name}`, h('h1', {}, o.name),
    h('nav', { class: 'tabs', 'aria-label': o.name }, parts.map(([p, name]) => h('a', { href: `/o/${id}` + (p && '/' + p), 'aria-current': p === part ? 'page' : null }, name,
      p === 'requests' && waiting > 0 && h('span', { class: 'count' }, String(waiting), h('span', { class: 'hidden' }, ' waiting'))))),
    page);
}

function gone() {
  alone('There’s nothing here', h('p', {}, 'This page isn’t there, or it isn’t for you. If you should see it, ask an admin.'), h('p', {}, h('a', { class: 'button', href: '/' }, 'To the first page')));
}

function landscapeList(landscapes, o, short) {
  if (landscapes.length === 0) {
    return nothing(o.role === 'admin' ? 'No landscapes yet. Make an empty one, or publish a file from the app.' : 'There are no landscapes for you yet. An admin can give you some.');
  }
  const isAdmin = o.role === 'admin' && !short;
  return h('ul', { class: 'list' }, landscapes.map(l => h('li', {},
    h('div', { class: 'what' }, h('a', { href: '/landscapes/' + l.id }, l.name), h('p', { class: 'weak' }, `${l.access === 'edit' ? 'You can edit it' : 'You can look at it'}. Changed ${within(when(l.changed))}`)),
    isAdmin && act('Duplicate…', { 'aria-label': `Duplicate ${l.name}` }, () => duplicate(l)),
    isAdmin && act('Copy…', { 'aria-label': `Copy ${l.name} to another organization` }, () => copyTo(l, o)),
    isAdmin && act('Delete…', { class: 'danger', 'aria-label': `Delete ${l.name}` }, () => ask(`Delete ${l.name}?`,
      h('p', {}, 'Nobody can open it any more, and no board in it. For 30 days whoever runs the server can still get it back.'), 'Delete', async () => { await api('DELETE', '/landscapes/' + l.id); await render(); }, true)),
    editButton(l, l.name), openButton(l.id, l.name))));
}

async function landscapesPage({ o, to, isAdmin }) {
  const landscapes = await get(to + '/landscapes');
  const use = h('div', {});
  const range = pick([['today', 'Today'], ['yesterday', 'Yesterday'], ['week', 'The last 7 days'], ['month', 'The last 30 days'], ['all', 'All the time']], 'month', { 'aria-label': 'Time' });
  const one = pick([['', 'All landscapes'], ...landscapes.map(l => [l.id, l.name])], '', { 'aria-label': 'Landscape' });
  const load = async () => {
    const a = await get(`${to}/activity?range=${range.value}&most=6` + (one.value ? '&landscape=' + one.value : ''));
    const list = (title, all, count, line) => h('div', { class: 'given' }, h('h3', {}, title), all.length === 0 ? nothing('Nothing in this time.') : h('ul', { class: 'list' }, all.map(u =>
      h('li', {}, h('div', { class: 'what' }, h('a', { href: '/landscapes/' + u.landscape }, u.name), h('p', { class: 'weak' }, `${u.within} / ${u.place}`), h('p', { class: 'weak' }, line(u))), h('strong', {}, String(count(u)))))));
    use.replaceChildren(h('div', { class: 'two' },
      list('Opened', a.viewed, u => u.views, u => u.viewers > 0 ? 'By ' + many(u.viewers, 'person', 'people') : ''),
      list('Changed', a.changed, u => u.changes, u => u.changedBy.length ? 'By ' + u.changedBy.slice(0, 4).map(b => b.name).join(', ') + (u.changedBy.length > 4 ? ' and others' : '') : '')));
  };
  range.onchange = one.onchange = () => load().catch(failed);
  await load();
  return [
    h('section', { 'aria-label': 'Landscapes' }, h('div', { class: 'head' }, h('h2', {}, 'Landscapes'), isAdmin && act('New landscape…', {}, () => {
      const name = h('input', { required: true, maxLength: 120 });
      ask('New landscape', [field('Name', name), h('p', { class: 'weak' }, 'It’s empty at first. To begin with a file of yours, publish that from the app instead.')], 'Make it', async () => {
        await api('POST', to + '/landscapes', { request: newId(), name: name.value });
        await render();
      });
    })), landscapeList(landscapes, o)),
    landscapes.length > 0 && h('section', { 'aria-label': 'Used most' }, h('div', { class: 'head' }, h('h2', {}, 'Used most'), h('div', { class: 'row' }, one, range)), use,
      h('p', { class: 'weak' }, 'Who changed and opened something is kept for 90 days, and after that only how often.' + (isAdmin ? '' : ' Admins also see who opened it.'))),
  ];
}

const newId = () => Array.from(crypto.getRandomValues(new Uint8Array(16)), b => b.toString(16).padStart(2, '0')).join('');
const COPIED = { objects: 'object', connections: 'connection', diagrams: 'diagram', flows: 'flow', technologies: ['technology', 'technologies'], tags: 'tag', decisions: 'decision', images: 'image' };
const LEFT = {
  people: 'Names of people', history: 'The history', versions: 'Versions', proposals: 'Proposals', teams: 'Teams', owners: 'Who owns what', locks: 'Locks', handles: 'Names that apps and imports use',
  links: 'Links that let somebody in, or only work on one computer', texts: 'Mail addresses, keys and such links in texts',
};

function duplicate(l) {
  const name = h('input', { value: `${l.name} copy`, required: true, maxLength: 120 }), request = newId();
  ask(`Duplicate ${l.name}?`, [h('p', {}, 'Another landscape in this organization, with all that’s in this one now. Its history, versions, proposals, comments and boards stay behind. The same people can see it.'), field('Name of the new one', name)], 'Duplicate it', async () => {
    const r = await api('POST', `/landscapes/${l.id}/duplicate`, { request, name: name.value });
    location.href = '/landscapes/' + r.id;
  });
}

function copyTo(l, o) {
  const others = me.organizations.filter(x => x.role === 'admin' && x.id !== o.id);
  if (others.length === 0) return say('For this you have to be an admin of another organization too.', true);
  const where = pick(others.map(x => [x.id, x.name]), others[0].id);
  const name = h('input', { value: l.name, required: true, maxLength: 120 });
  const request = newId();
  ask(`Copy ${l.name}`, [h('p', {}, 'The copy has nothing to do with this one after that. What’s changed in one doesn’t show in the other.'), field('To', where), field('Name of the copy', name)], 'Look at what’s copied', async () => {
    const what = { to: where.value, request, name: name.value };
    const p = await api('POST', `/landscapes/${l.id}/copy/preview`, what);
    const has = Object.keys(COPIED).filter(k => p.has[k] > 0).map(k => many(p.has[k], ...[COPIED[k]].flat())).join(', ');
    ask(`Copy ${l.name} to ${p.organization}?`, [
      h('p', {}, `Copied: ${has || 'nothing, as it’s empty'}.`),
      h('div', {}, h('h3', {}, 'Stays behind'), h('ul', {}, Object.keys(LEFT).filter(k => p.leftOut[k]).map(k => h('li', {}, `${LEFT[k]}: ${p.leftOut[k]}`)), h('li', {}, 'Comments, links to it, boards in it, and who may see it'))),
      h('p', {}, `${many(p.seenBy, 'person', 'people')} in ${p.organization} will see it at once. Look at names and drawings yourself: only what looks like an address or a key is found.`),
      h('details', {}, h('summary', {}, 'The new ids'), h('p', { class: 'weak' }, 'For those who refer to things by their ids elsewhere.'),
        h('ul', { class: 'given' }, p.ids.map(i => h('li', {}, h('span', {}, `${i.name || '(no name)'}, ${i.kind}`), h('span', {}, h('code', {}, i.from), ' → ', h('code', {}, i.to))))), p.more > 0 && h('p', {}, `And ${p.more} more.`)),
    ], 'Copy it', async () => {
      await api('POST', `/landscapes/${l.id}/copy`, { ...what, seq: p.seq });
      location.href = '/o/' + where.value;
    });
  });
}

// ------------------------------------------------------------------------------------------- people

async function peoplePage({ o, to, isAdmin }) {
  const [teams, landscapes] = await Promise.all([get(to + '/teams'), get(to + '/landscapes')]);
  const teamName = id => (teams.find(t => t.id === id) || {}).name;
  const box = h('div', {});
  const search = h('input', { type: 'search', oninput: () => { clearTimeout(search.wait); search.wait = setTimeout(() => load().catch(failed), 200); } });
  const again = { onchange: () => load().catch(failed) };
  const ofRole = pick([['', 'Any role'], ...ROLES], '', again), ofTeam = pick([['', 'Any team'], ['-', 'In no team'], ...teams.map(t => [t.id, t.name])], '', again);
  const mayOn = pick([['', 'Any landscape'], ...landscapes.map(l => [l.id, `Can edit ${l.name}`])], '', again), gone = pick([['', 'Whenever'], ['30', 'Not for 30 days'], ['90', 'Not for 90 days']], '', again);
  const edits = (p, l) => p.role === 'admin' || p.role === 'editor' && ((p.grants && p.grants[l]) || p.everywhere) === 'edit';
  const fits = p => (!ofRole.value || p.role === ofRole.value) && (!ofTeam.value || (ofTeam.value === '-' ? p.teams.length === 0 : p.teams.includes(ofTeam.value)))
    && (!isAdmin || !mayOn.value || edits(p, mayOn.value) || p.role === 'editor' && ((p.byTeams || {})[mayOn.value] || []).some(b => b.access === 'edit')) && (!isAdmin || !gone.value || (p.seen || 0) < Date.now() - gone.value * DAY);
  const change = async (p, what) => { await api('PATCH', `${to}/members/${p.user}`, what); say(`${p.name} was changed`); };
  const load = async () => {
    const people = (await get(`${to}/people?q=${encodeURIComponent(search.value)}`)).filter(fits);
    const row = p => {
      const role = isAdmin && pick(ROLES, p.role, { 'aria-label': `Role of ${p.name}`, onchange: async () => {
        try { await change(p, { role: role.value }); p.role = role.value; } catch (e) { role.value = p.role; failed(e); }
        load().catch(failed);
      } });
      const some = p.grants && Object.keys(p.grants).length, by = byTeams(p, teamName);
      const may = p.role === 'admin' ? 'Everything' : (p.everywhere === 'none' ? 'No landscapes' : `${p.role === 'viewer' || p.everywhere === 'view' ? 'View' : 'Edit'} all`) + (some ? `, ${some} different` : '') + (by.length ? `, ${many(by.length, 'more')} by teams`.replace('mores', 'more') : '');
      return h('tr', {},
        h('td', {}, h('div', {}, h('strong', {}, p.name + (p.user === me.user ? ' (you)' : '')), p.email && h('p', { class: 'weak' }, p.email))),
        h('td', { 'data-of': 'Role' }, isAdmin ? role : roleName(p.role)),
        h('td', { 'data-of': 'Teams' }, p.teams.map(teamName).filter(Boolean).join(', ') || h('span', { class: 'weak' }, 'None')),
        isAdmin && h('td', { 'data-of': 'Landscapes' }, p.role === 'admin' ? may : act(may, { class: 'plain', 'aria-label': `${may}. Change what ${p.name} may do` }, () => {
          const g = given(landscapes, p.everywhere, p.grants);
          ask(`What ${p.name} may do`, [p.role === 'viewer' && h('p', {}, 'As a viewer they only look at things, whatever is chosen here.'), g, by.length > 0 && teamGiven(by, landscapes)].filter(Boolean), 'Save', async () => {
            const v = g.read();
            await change(p, { everywhere: v.everywhere, grants: v.all });
            await load();
          });
        })),
        isAdmin && h('td', { 'data-of': 'Last here' }, when(p.seen)),
        h('td', { class: 'end' }, isAdmin && p.user !== me.user && act('Remove…', { class: 'danger', 'aria-label': `Remove ${p.name}` }, () => removePerson(p)),
          p.user === me.user && act('Leave…', { class: 'danger' }, () => ask(`Leave ${o.name}?`, h('p', {}, 'You don’t see its landscapes any more after that. Somebody has to invite you to get back in.'), 'Leave', async () => {
            await api('DELETE', `${to}/members/${me.user}`);
            location.href = '/';
          }, true))));
    };
    box.replaceChildren(people.length === 0 ? nothing('Nobody fits.') : h('table', {},
      h('thead', {}, h('tr', {}, ['Name', 'Role', 'Teams', ...(isAdmin ? ['Landscapes', 'Last here'] : []), ''].map(t => h('th', { scope: 'col' }, t || h('span', { class: 'hidden' }, 'Remove'))))),
      h('tbody', {}, people.map(row))));
  };
  const removePerson = async p => {
    const locks = await get(`${to}/removal?user=${p.user}`);
    ask(`Remove ${p.name}?`, [h('p', {}, 'They lose everything they have open here at once. What they did stays under their name.'), lockList(locks)], 'Remove', async () => {
      await api('DELETE', `${to}/members/${p.user}`);
      await load();
    }, true);
  };
  await load();
  return h('section', { 'aria-label': 'People' }, h('div', { class: 'row ends' }, h('div', { class: 'grows' }, field(isAdmin ? 'Search by name or address' : 'Search by name', search)),
    isAdmin && h('a', { class: 'button main', href: `/o/${o.id}/invitations` }, 'Invite people')),
    h('div', { class: 'row ends' }, field('Role', ofRole), teams.length > 0 && field('Team', ofTeam), isAdmin && landscapes.length > 0 && field('Landscape', mayOn), isAdmin && field('Last here', gone)), box, isAdmin && h('p', { class: 'weak' }, ROLE_ABOUT));
}

const THEN = { 'admins-only': 'only admins can change it', 'other-teams': 'others who own it still can', open: 'everybody who edits can change it' };

/** What becomes of locks. Nothing if there are none. */
function lockList(locks) {
  if (locks.length === 0) return h('p', { class: 'weak' }, 'No locked object is concerned.');
  return h('div', {}, h('h3', {}, 'Locked objects after that'), h('ul', { class: 'given' }, locks.flatMap(l => l.objects.map(x => h('li', {}, h('span', {}, h('strong', {}, x.name), ` in ${l.name}`), h('span', { class: x.then === 'open' ? 'bad' : 'weak' }, THEN[x.then]))))));
}

// -------------------------------------------------------------------------------------- invitations

async function invitationsPage({ o, to, isAdmin }) {
  const [all, landscapes] = await Promise.all([get(to + '/invitations'), get(to + '/landscapes')]);
  const emails = h('textarea', { required: true, spellcheck: false });
  const role = pick(ROLES.filter(r => isAdmin || r[0] !== 'admin'), 'viewer');
  const g = given(landscapes, 'view', {});
  const came = h('div', {});
  const invite = form(async () => {
    const v = g.read();
    const list = emails.value.split(/[\s,;]+/).filter(Boolean);
    const done = await api('POST', to + '/invitations', { emails: list, role: role.value, everywhere: v.everywhere, grants: v.grants });
    const why = { member: 'is in already', 'bad-address': 'isn’t a mail address', 'too-many': 'was invited too often today' };
    const hand = done.filter(d => d.address), not = done.filter(d => d.outcome !== 'invited'), ok = done.length - not.length;
    await render();
    const place = document.getElementById('came');
    place.replaceChildren(...[ok > 0 && h('p', {}, hand.length ? `${many(ok, 'invitation')} made. This server sends no mail, so pass these on yourself. Each only works for its address.` : `${many(ok, 'invitation')} on the way.`),
      not.length > 0 && h('ul', {}, not.map(d => h('li', { class: 'bad' }, `${d.email} ${why[d.outcome]}`))), ...hand.map(d => toCopy('For ' + d.email, d.address))].filter(Boolean));
    place.className = 'note';
    place.focus();
  },
  field('Mail addresses', emails, 'Several with spaces, commas or on lines of their own. 50 at most.'), field('Role', role, isAdmin ? ROLE_ABOUT : ROLE_ABOUT.split(' Admins')[0]), g,
  h('div', {}, h('button', { class: 'main' }, 'Invite')));
  const state = { pending: ['Waiting', ''], expired: ['Ran out', 'bad'], used: ['Accepted', 'good'], revoked: ['Withdrawn', ''] };
  const row = i => {
    const open = i.state === 'pending' || i.state === 'expired';
    const mail = { waiting: 'The mail is on its way.', failed: 'The mail couldn’t be sent.', sent: '' }[i.mail] || '';
    return h('li', {}, h('div', { class: 'what' }, h('span', {}, i.email), h('p', { class: 'weak' }, `${roleName(i.role)}, invited by ${i.by} ${within(when(i.told))}. ${i.state === 'pending' ? 'Good until ' + day(i.ends) + '. ' : ''}${mail}`)),
      i.state !== 'pending' && mark(...state[i.state]),
      open && about.mail && act('Send again', { 'aria-label': `Send the invitation of ${i.email} again` }, async () => { await api('POST', `${to}/invitations/${i.id}/again`, {}); await render(); say('It’s on its way again'); }),
      open && act('Get its address', { 'aria-label': `Get the address of the invitation of ${i.email}` }, async () => {
        const r = await api('POST', `${to}/invitations/${i.id}/again`, { byHand: true });
        ask(`Invitation of ${i.email}`, [h('p', {}, 'Pass this on. It only works for them, and once.'), toCopy('Address', r.address)], 'Done', () => render());
      }),
      open && act('Withdraw', { class: 'danger', 'aria-label': `Withdraw the invitation of ${i.email}` }, async () => { await api('DELETE', `${to}/invitations/${i.id}`); await render(); say('Withdrawn'); }));
  };
  const open = all.filter(i => i.state === 'pending' || i.state === 'expired'), old = all.filter(i => !open.includes(i));
  return [h('div', { id: 'came', tabIndex: -1, role: 'status' }), h('section', { 'aria-label': 'Invite people' }, h('h2', {}, `Invite people to ${o.name}`), h('div', { class: 'card' }, invite)),
    section('Waiting', open.length === 0 ? nothing('No invitation is waiting.') : h('ul', { class: 'list' }, open.map(row))),
    old.length > 0 && h('details', {}, h('summary', {}, `Settled (${old.length})`), h('ul', { class: 'list' }, old.map(row)), h('p', { class: 'weak' }, 'They’re forgotten after 90 days.'))];
}

async function invitation(token) {
  const i = await get('/invitations/' + encodeURIComponent(token));
  if (i.state === 'pending') {
    return alone(`Join ${i.organization}?`, h('p', {}, `${i.by} invites you as ${roleName(i.role).toLowerCase()}. You’re signed in as ${me.email}.`), h('p', {}, act('Accept', { class: 'main' }, async () => {
      const r = await api('POST', '/invitations/' + encodeURIComponent(token));
      location.href = '/o/' + r.organization;
    })));
  }
  alone({ expired: 'This invitation has run out', used: 'This invitation was used', revoked: 'This invitation was withdrawn', 'other-address': 'This is for another address' }[i.state] || 'There’s no such invitation',
    h('p', {}, i.message), h('p', {}, i.state === 'other-address' ? h('a', { class: 'button main', href: signInAt(true) }, 'Sign in with another account') : h('a', { class: 'button', href: '/' }, 'To the first page')));
}

// ----------------------------------------------------------------------------------------- requests

async function requestsPage({ to }) {
  const [all, landscapes] = await Promise.all([get(to + '/requests'), get(to + '/landscapes')]);
  const settle = (r, what) => api('POST', `${to}/requests/${r.id}`, what);
  const row = r => h('li', {}, h('div', { class: 'what' }, h('span', {}, r.name), h('p', { class: 'weak' }, `${r.email}, asked ${within(when(r.created))}`), r.words && h('p', {}, r.words), r.reason && h('p', { class: 'weak' }, 'Reason: ' + r.reason)),
    r.settled ? mark(r.outcome === 'accepted' ? 'Let in' : 'Turned down', r.outcome === 'accepted' ? 'good' : '') : [
      act('Let in…', { class: 'main', 'aria-label': `Let ${r.name} in` }, () => {
        const role = pick(ROLES.slice(0, 2), 'viewer'), g = given(landscapes, 'view', {});
        ask(`Let ${r.name} in`, [field('Role', role, ROLE_ABOUT.split(' Admins')[0]), g], 'Let in', async () => { const v = g.read(); await settle(r, { accept: true, role: role.value, everywhere: v.everywhere, grants: v.grants }); await render(); });
      }),
      act('Turn down…', { 'aria-label': `Turn ${r.name} down` }, () => {
        const reason = h('textarea', { maxLength: 500 });
        ask(`Turn ${r.name} down?`, [field('Why? They read this. It can be empty', reason)], 'Turn down', async () => { await settle(r, { accept: false, reason: reason.value }); await render(); }, true);
      })]);
  const open = all.filter(r => !r.settled), old = all.filter(r => r.settled);
  return [section('Who would like to join', open.length === 0 ? nothing('Nobody is waiting. People with an address of your company can ask once its domain is in the settings.') : h('ul', { class: 'list' }, open.map(row))),
    old.length > 0 && h('details', {}, h('summary', {}, `Decided (${old.length})`), h('ul', { class: 'list' }, old.map(row)))];
}

// -------------------------------------------------------------------------------------------- teams

async function teamsPage({ o, to, isAdmin }) {
  const [teams, people, landscapes] = await Promise.all([get(to + '/teams'), get(to + '/people'), isAdmin ? get(to + '/landscapes') : []]);
  const found = h('div', {});
  const search = h('input', { type: 'search', oninput: () => { clearTimeout(search.wait); search.wait = setTimeout(() => find().catch(failed), 250); } });
  const find = async () => {
    if (!search.value.trim()) return found.replaceChildren();
    const all = await get(`${to}/owners?q=${encodeURIComponent(search.value)}`);
    found.replaceChildren(all.length === 0 ? nothing('Nothing is called that in the landscapes that you see.') : h('ul', { class: 'list' }, all.slice(0, 20).map(x => h('li', {},
      h('div', { class: 'what' }, h('span', {}, x.name), h('p', { class: 'weak' }, x.in)), x.locked && mark('Locked'), h('span', {}, x.teams.map(t => t.name).join(', ') || h('span', { class: 'weak' }, 'Nobody owns it'))))));
  };
  const looks = t => {
    const name = h('input', { required: true, maxLength: 120, value: t.name || '' }), color = h('input', { type: 'color', value: t.color || '#1971c2' }), description = h('textarea', { value: t.description || '', maxLength: 2000 });
    return [[field('Name', name), field('Color', color), field('What they look after, and how to reach them', description, 'Everybody in the organization reads this.')], () => ({ name: name.value, color: color.value, description: description.value })];
  };
  /** What everybody in a team may do, for as long as they're in it. */
  const access = t => {
    const own = landscapes.map(l => [l.id, pick([['none', 'Nothing more'], ['view', 'View'], ['edit', 'Edit']], (t.grants || {})[l.id] || 'none', { 'aria-label': `What ${t.name} may do with ${l.name}` }), l.name]);
    ask(`What ${t.name} may do`, [h('p', {}, 'Everybody in the team has this, for as long as they’re in it. Whoever may do more by themselves still may, and viewers only look.'),
      own.length ? h('ul', { class: 'given' }, own.map(([, s, name]) => h('li', {}, h('span', {}, name), s))) : nothing('There are no landscapes yet.')], 'Save', async () => {
      const grants = {};
      for (const [id, s] of own) if (s.value !== ((t.grants || {})[id] || 'none')) grants[id] = s.value === 'none' ? null : s.value;
      await api('PATCH', `${to}/teams/${t.id}`, { grants });
      await render();
    });
  };
  const card = t => {
    const at = `${to}/teams/${t.id}`, owns = h('div', {});
    const who = m => h('li', {}, h('div', { class: 'what' }, h('span', {}, m.name), h('p', { class: 'weak' }, roleName(m.role) + (m.email ? ', ' + m.email : ''))),
      isAdmin && act('Take out…', { class: 'danger', 'aria-label': `Take ${m.name} out of ${t.name}` }, async () => {
        const locks = await get(`${to}/removal?team=${t.id}&user=${m.user}`);
        ask(`Take ${m.name} out of ${t.name}?`, [h('p', {}, 'They stay in the organization, and lose what only this team can change, and what they may only do because they’re in it.'), lockList(locks)], 'Take out', async () => { await api('DELETE', `${at}/members/${m.user}`); await render(); }, true);
      }));
    const rest = people.filter(p => !t.members.some(m => m.user === p.user));
    const add = pick([['', 'Add somebody…'], ...rest.map(p => [p.user, p.name])], '', { 'aria-label': `Add somebody to ${t.name}`, onchange: async () => { try { await api('PUT', `${at}/members/${add.value}`); await render(); } catch (e) { failed(e); } } });
    const dot = h('span', { class: 'dot' });
    if (t.color) dot.style.background = t.color;
    return h('div', { class: 'card' }, h('div', { class: 'head' }, h('h3', {}, dot, t.name), isAdmin && h('div', { class: 'row' },
      act('Access…', { 'aria-label': `What ${t.name} may do` }, () => access(t)),
      act('Change…', { 'aria-label': `Change ${t.name}` }, () => { const [inside, read] = looks(t); ask(`Change ${t.name}`, inside, 'Save', async () => { await api('PATCH', at, read()); await render(); }); }),
      act('Delete…', { class: 'danger', 'aria-label': `Delete ${t.name}` }, async () => {
        const locks = await get(`${to}/removal?team=${t.id}`);
        const heir = pick([['', 'Nobody'], ...teams.filter(x => x.id !== t.id).map(x => [x.id, x.name])], '');
        ask(`Delete ${t.name}?`, [lockList(locks), Object.keys(t.grants || {}).length > 0 && h('p', {}, 'What its people may only do because they’re in it is gone with it, whoever gets what it owns.'), field('What it owns goes to', heir, 'If another team gets it, the locks stay and are theirs.')].filter(Boolean), 'Delete', async () => { await api('DELETE', at + (heir.value ? '?heir=' + heir.value : '')); await render(); }, true);
      }))),
    t.description && h('p', {}, t.description),
    isAdmin && Object.keys(t.grants || {}).length > 0 && h('p', { class: 'weak' }, 'Everybody in it may ' + landscapes.filter(l => t.grants[l.id]).map(l => `${t.grants[l.id] === 'edit' ? 'edit' : 'look at'} ${l.name}`).join(', ') + '.'),
    t.members.length === 0 ? h('p', { class: 'weak' }, 'Nobody is in it yet.') : h('ul', { class: 'list' }, t.members.map(who)),
    h('div', { class: 'row' }, isAdmin && rest.length > 0 && add, h('details', { ontoggle: async e => {
      if (!e.target.open || owns.firstChild) return;
      try {
        const all = await get(at + '/owns');
        owns.replaceChildren(...(all.length === 0 ? [h('p', { class: 'weak' }, 'Nothing in the landscapes that you see. Owners are chosen in the app, at the side of an object.')] : all.map(l => h('div', {}, h('p', {}, h('a', { href: '/landscapes/' + l.landscape }, l.name), ': ' + many(l.count, 'object')),
          h('p', { class: 'weak' }, l.objects.slice(0, 12).map(x => x.name + (x.locked ? ' (locked)' : '')).join(', ') + (l.count > 12 ? ' …' : ''))))));
      } catch (x) { failed(x); }
    } }, h('summary', {}, 'What it owns'), owns)));
  };
  return [h('section', { 'aria-label': 'Who owns it' }, field('Find who owns something', search, 'Part of the name of an object, such as Checkout'), found),
    h('section', { 'aria-label': 'Teams' }, h('div', { class: 'head' }, h('h2', {}, 'Teams'), isAdmin && act('New team…', {}, () => { const [inside, read] = looks({}); ask('New team', inside, 'Make it', async () => { await api('POST', to + '/teams', read()); await render(); }); })),
      teams.length === 0 && nothing(isAdmin ? 'No teams yet. A team owns objects, and only its members and admins change those that are locked.' : 'There are no teams yet.'), teams.map(card)),
    h('p', { class: 'weak' }, 'A new name is brought to all landscapes of the organization. A team lets nobody in anywhere, unless an admin gives it something under Access.')];
}

// ------------------------------------------------------------------------------------- technologies

const picture = (t, at) => t.picture ? h('img', { class: 'picture', src: `/api${at}/picture?` + (t.changed || ''), alt: '' }) : h('span', { class: 'letters', 'aria-hidden': 'true' }, t.name.slice(0, 2));

function fileText(f) {
  return new Promise((ok, no) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result).split(',')[1] || '');
    r.onerror = () => no(new Error('The picture can’t be read.'));
    r.readAsDataURL(f);
  });
}

async function technologiesPage({ to, isAdmin }) {
  const all = await get(to + '/technologies');
  const state = { private: ['Private', ''], proposed: ['Proposed for all', ''], accepted: ['All have it', 'good'], rejected: ['Private', ''] };
  const fields = t => {
    const name = h('input', { required: true, maxLength: 120, value: t.name || '' }), description = h('textarea', { maxLength: 2000, value: t.description || '' }), url = h('input', { type: 'url', value: t.url || '', placeholder: 'https://' }), file = h('input', { type: 'file', accept: 'image/png,image/jpeg,image/gif,image/webp,image/bmp,image/svg+xml' });
    return [[field('Name', name), field('What it is', description), field('Its page', url), field('Picture', file, 'It’s made a small PNG. An SVG with scripts, filters or other pictures in it isn’t taken.')], async () => {
      const v = { name: name.value, description: description.value, url: url.value };
      if (file.files[0]) v.picture = await fileText(file.files[0]);
      return v;
    }];
  };
  const row = t => {
    const at = `${to}/technologies/${t.id}`;
    return h('li', {}, picture(t, at), h('div', { class: 'what' }, h('span', {}, t.name), t.description && h('p', { class: 'weak' }, t.description), t.reason && h('p', {}, `Not taken for all: ${t.reason}`)), mark(...(state[t.state] || state.private)),
      isAdmin && [act('Change…', { 'aria-label': `Change ${t.name}` }, () => { const [inside, read] = fields(t); ask(`Change ${t.name}`, [...inside, t.state === 'proposed' && h('p', {}, 'It’s proposed at the moment. That’s taken back by this.')].filter(Boolean), 'Save', async () => { await api('PATCH', at, await read()); await render(); }); }),
        t.state === 'proposed' ? act('Take back', { 'aria-label': `Take the proposal of ${t.name} back` }, async () => { await api('DELETE', at + '/proposal'); await render(); })
          : all.canPropose && t.state !== 'accepted' && act('Propose for all…', { 'aria-label': `Propose ${t.name} for all organizations` }, () => {
            const yes = check('Its name, description, address and picture may be given to all organizations on this server, for good', false);
            yes.input.required = true;
            ask(`Propose ${t.name} for all?`, [h('p', {}, 'Whoever runs this server looks at it first, and sees that it’s from you. If they take it, others have a copy that stays, also if you delete yours. If not, you keep it as it is.'), yes], 'Propose it', async () => { await api('POST', at + '/proposal', { consent: yes.input.checked }); await render(); });
          }),
        act('Delete…', { class: 'danger', 'aria-label': `Delete ${t.name}` }, () => ask(`Delete ${t.name}?`, h('p', {}, 'It’s taken out of this list. Landscapes that use it keep it, and so do others if it was given to all.'), 'Delete', async () => { await api('DELETE', at); await render(); }, true))]);
  };
  return [h('section', { 'aria-label': 'Of your own' }, h('div', { class: 'head' }, h('h2', {}, 'Of your own'), isAdmin && act('New technology…', {}, () => { const [inside, read] = fields({}); ask('New technology', inside, 'Add it', async () => { await api('POST', to + '/technologies', await read()); await render(); }); })),
    h('p', { class: 'weak' }, 'Only this organization sees these. The app offers them next to those it knows by itself.'),
    all.own.length === 0 ? nothing('None yet.' + (isAdmin ? ' Add what the app doesn’t know, such as something you built yourselves.' : '')) : h('ul', { class: 'list' }, all.own.map(row))),
  all.common.length > 0 && section('For all on this server', h('ul', { class: 'list' }, all.common.map(t => h('li', {}, picture(t, '/technologies/' + t.id), h('div', { class: 'what' }, h('span', {}, t.name), t.description && h('p', { class: 'weak' }, t.description)),
    about.operator && act('Take out…', { class: 'danger', 'aria-label': `Take ${t.name} out` }, () => ask(`Take ${t.name} out?`, h('p', {}, 'It isn’t offered to anybody any more. Landscapes that have it keep it.'), 'Take out', async () => { await api('DELETE', '/technologies/' + t.id); await render(); }, true))))))];
}

async function proposals() {
  if (!about.operator) return gone();
  const all = await get('/proposals');
  const settle = (p, v) => api('POST', '/proposals/' + p.id, v);
  show('Proposed technologies', h('h1', {}, 'Proposed technologies'), h('p', {}, 'Organizations propose these for everybody on this server. Look whether the picture may be used, and whether it fits its name. What you take is offered to all of them.'),
    all.length === 0 ? nothing('Nothing is proposed.') : h('ul', { class: 'list' }, all.map(p => h('li', {}, picture(p, '/proposals/' + p.id), h('div', { class: 'what' }, h('span', {}, p.name), h('p', { class: 'weak' }, `From ${p.organization}, ${within(when(p.created))}`), p.description && h('p', {}, p.description), p.url && h('p', { class: 'weak' }, p.url)),
      act('Take it', { class: 'main', 'aria-label': `Take ${p.name}` }, async () => { await settle(p, { accept: true }); await render(); say(`All have ${p.name} now`); }),
      act('Reject…', { 'aria-label': `Reject ${p.name}` }, () => {
        const reason = h('textarea', { required: true, maxLength: 500 });
        ask(`Reject ${p.name}?`, [h('p', {}, `${p.organization} keeps it for itself.`), field('Why? They read this', reason)], 'Reject', async () => { await settle(p, { accept: false, reason: reason.value }); await render(); });
      })))));
}

// ----------------------------------------------------------------------------------------- settings

async function settingsPage({ o, to }) {
  const s = o.settings;
  const save = async v => { const n = await api('PATCH', to, v); Object.assign(o, n); say('Saved'); };
  const set = (k, text, hint) => {
    const c = check(text, s[k], hint, async on => { try { await save({ settings: { [k]: on } }); } catch (e) { c.input.checked = !on; failed(e); } });
    return c;
  };
  const name = h('input', { value: o.name, required: true, maxLength: 120 });
  const line = pick([['curved', 'Curved'], ['straight', 'Straight'], ['orthogonal', 'With right angles']], s.line, { onchange: () => save({ settings: { line: line.value } }).catch(failed) });
  const models = h('textarea', { value: s.aiModels.join('\n'), spellcheck: false });
  const guests = h('textarea', { value: s.guestDomains.join('\n'), spellcheck: false, placeholder: 'partner.example' });
  return [
    section('Name', form(async () => { await save({ name: name.value }); await render(); }, h('div', { class: 'row ends' }, h('div', { class: 'grows' }, field('Name of the organization', name)), h('button', {}, 'Rename')))),
    section('For new diagrams', field('New lines are', line)),
    section('People and links', h('div', { class: 'card' },
      set('editorsInvite', 'Editors can invite people', 'With no more than they have themselves. Admins always can.'),
      set('links', 'There can be links to landscapes', 'Whoever has such a link sees what it’s for, without an account.'),
      set('editorsShare', 'Editors can make links too', 'Only counts if there can be links.'),
      set('linksSso', 'Whoever has a link has to sign in too', 'With your single sign-on, also for links that are out already. They get no account by it, and see only what the link shows.'),
      h('details', { open: s.guestDomains.length > 0 }, h('summary', {}, 'Who may use links then, besides your own people'), form(async () => { await save({ settings: { guestDomains: guests.value.split(/[\s,;]+/).filter(Boolean) } }); await render(); },
        field('Domains of their mail addresses', guests, 'One on each line. Your identity provider has to know these people too, as guests.'), h('div', {}, h('button', {}, 'Save the domains')))),
      set('integrations', 'Other programs can get at landscapes', 'With keys of their own, which admins make under Programs.'))),
    await domainsPart(to),
    assistantsPolicy(s, save),
    section('A look back', h('div', { class: 'card' }, set('recap', 'People can look back at their year', 'How much was changed and looked at, and what of it was theirs. Only whoever turns it on for themselves has it, and nobody sees that of others.'))),
    section('AI', h('div', { class: 'card' },
      set('ai', 'AI may be used on landscapes of this organization', 'As long as this is off, the app refuses it for everybody here, whatever they’ve set on their computer. It can’t keep anybody from copying texts to another program.'),
      form(async () => save({ settings: { aiModels: models.value.split('\n').map(m => m.trim()).filter(Boolean) } }), field('Only these models', models, 'One on each line, as their service calls them. Any, if there are none.'), h('div', {}, h('button', {}, 'Save the models'))))),
    section('Delete', h('p', { class: 'weak' }, 'This only works once there are no landscapes and boards in it any more.'), h('div', {}, act('Delete the organization…', { class: 'danger' }, () => ask(`Delete ${o.name}?`, h('p', {}, 'Its people, teams, invitations and technologies are gone for good.'), 'Delete', async () => { await api('DELETE', to); location.href = '/'; }, true)))),
  ];
}

async function domainsPart(to) {
  const all = await get(to + '/domains');
  const row = d => {
    const at = `${to}/domains/${d.id}`;
    const change = (k, options, label) => { const p = pick(options, d[k], { onchange: async () => { try { Object.assign(d, await api('PATCH', at, { [k]: p.value })); say('Saved'); } catch (e) { p.value = d[k]; failed(e); } } }); return field(label, p); };
    return h('div', { class: 'card' }, h('div', { class: 'head' }, h('h3', {}, d.domain), h('div', { class: 'row' }, d.missing ? mark('Its record is missing', 'bad') : d.proven ? mark('Yours', 'good') : mark('Not proven yet'),
      act('Remove…', { class: 'danger', 'aria-label': `Remove ${d.domain}` }, () => ask(`Remove ${d.domain}?`, h('p', {}, 'Nobody joins by it any more. Those who did stay.'), 'Remove', async () => { await api('DELETE', at); await render(); }, true)))),
    (!d.proven || d.missing) && [h('p', {}, d.missing ? 'Put this TXT record back, or nobody can join by this domain soon:' : 'Have whoever runs your DNS add this TXT record. It shows that the domain is yours:'), toCopy('Name', d.record), toCopy('Content', d.value),
      h('div', { class: 'row' }, act('Look for it', { class: 'main' }, async () => { const n = await api('POST', at + '/check', {}); await render(); say(n.proven && !n.missing ? `${d.domain} is yours` : 'The record isn’t there yet. It can take some hours until a new one is seen.', !n.proven); }), d.checked && h('span', { class: 'weak' }, `Looked for it ${within(when(d.checked))}`))],
    h('div', { class: 'row' }, change('mode', [['ask', 'Can ask to join'], ['join', 'Join by themselves']], 'People with such an address'), change('role', ROLES.slice(0, 2), 'As'), change('everywhere', [['none', 'Nothing'], ['view', 'View'], ['edit', 'Edit']], 'In all landscapes')));
  };
  const name = h('input', { required: true, placeholder: 'example.com' });
  return section('The domain of your company', h('p', { class: 'weak' }, 'People with a confirmed address there find this organization when they sign in. Only exactly this domain counts, and none below it.'), all.map(row),
    form(async () => { await api('POST', to + '/domains', { domain: name.value }); await render(); }, h('div', { class: 'row ends' }, h('div', { class: 'grows' }, field('Another domain', name)), h('button', {}, 'Add'))));
}

// ---------------------------------------------------------------------------------- the other pages

/** Which teams may do something with a landscape, and who that makes. What somebody may by themselves is changed under People. */
async function landscapeAccess(l, o) {
  const [v, teams] = await Promise.all([get(`/landscapes/${l.id}/access`), get(`/organizations/${o.id}/teams`)]);
  return accessPart('Who may do what', v, teams, async (team, access) => { await api('PUT', `/landscapes/${l.id}/access/teams/${team}`, { access }); await render(); },
    h('p', { class: 'weak' }, 'What somebody may by themselves is changed under ', h('a', { href: `/o/${o.id}/people` }, 'People'), '. The most that they have by themselves and by their teams counts.'));
}

async function landscapePage(id) {
  const l = await get('/landscapes/' + id);
  const o = me.organizations.find(x => x.id === l.organization);
  show(l.name, h('div', {}, o && h('p', {}, h('a', { href: '/o/' + o.id }, o.name)), h('h1', {}, l.name)), h('p', {}, `${l.access === 'edit' ? 'You can edit it' : 'You can look at it'}. Changed ${within(when(l.changed))}.`),
    h('section', { 'aria-label': 'Open it' }, h('div', { class: 'row' }, openButton(l.id, l.name, true), editButton(l, l.name)),
      h('p', { class: 'weak' }, about.editor && l.access === 'edit' ? 'In the browser it’s the same as in the desktop app, but for a few things. If the app' : 'Landscapes open in the desktop app. If it', ' isn’t on this computer yet, ', h('a', { href: HOME, rel: 'noreferrer' }, 'get it for Windows or Linux'), ', and come back to this page.')),
    objectHere() && h('p', { class: 'weak' }, 'This address is about one object in it. The landscape opens there.'),
    o && o.role === 'admin' && await landscapeAccess(l, o),
    toCopy('To go on at another computer, or for others who may see it', location.origin + '/landscapes/' + l.id + (objectHere() && '?object=' + objectHere())));
}

// a name of a month stays as it is
const within = t => /^[A-Z][a-z]+ \d/.test(t) ? t : t.toLowerCase();

async function account() {
  const all = await get('/sessions');
  const name = h('input', { value: me.name, required: true, maxLength: 80 });
  show('You', h('h1', {}, me.name), h('p', { class: 'weak' }, me.email + (about.account ? '. If that changes, tell whoever runs this server.' : ', as your identity provider told. To change it, change it there and sign in again.')),
    section('Name', form(async () => { await api('PATCH', '/me', { name: name.value }); await start(); say('Saved'); }, h('div', { class: 'row ends' }, h('div', { class: 'grows' }, field('How others see you', name)), h('button', {}, 'Save')))),
    about.account && changePasswordPart(),
    about.mail && section('Mail', check('Write to me about comments', me.preferences.mail !== false,
      'When somebody mentions you, answers you or resolves what you said, and you haven’t seen it in the app within a minute.', async on => {
        try {
          await api('PATCH', '/me', { preferences: { ...me.preferences, mail: on } });
          me = await get('/me');
          say('Saved');
        } catch (e) { await render(); say(e.message); }
      }),
      [['following', 'Write to me about what I follow', 'What others changed at what you follow, or at what your teams own.'], ['reviews', 'Write to me about proposals and reviews', 'When somebody asks you for a review, or says something about a proposal of yours.'],
        ['tasks', 'Write to me about tasks', 'When you’re given one, on the day it’s due, and when one that you gave is done.']].map(([k, label, text]) => check(label, !!me.preferences.mails && me.preferences.mails[k] === true, text, async on => {
        try {
          await api('PATCH', '/me', { preferences: { ...me.preferences, mails: { ...me.preferences.mails, [k]: on } } });
          me = await get('/me');
          say('Saved');
        } catch (e) { await render(); say(e.message); }
      }))),
    me.organizations.some(o => o.settings && o.settings.recap) && section('Your year', check('Let me look back at my year', me.preferences.recap === true, 'Then how often you changed and looked at things in a year is kept with your name, for you only. Turn it off, and your name is gone from it.', async on => {
      try { await api('PATCH', '/me', { preferences: { ...me.preferences, recap: on } }); me = await get('/me'); say('Saved'); } catch (e) { await render(); say(e.message); }
    })),
    await assistantsPart(),
    h('section', { 'aria-label': 'Where you’re signed in' }, h('div', { class: 'head' }, h('h2', {}, 'Where you’re signed in'), all.length > 1 && act('Sign out everywhere else', {}, async () => { await api('DELETE', '/sessions'); await render(); say('Signed out everywhere else'); })),
      h('ul', { class: 'list' }, all.map(s => h('li', {}, h('div', { class: 'what' }, h('span', {}, s.device), h('p', { class: 'weak' }, `Since ${day(s.created)}, used ${within(when(s.seen))}`)),
        s.thisOne ? mark('This one', 'good') : act('Sign out', { 'aria-label': `Sign out ${s.device}` }, async () => { await api('DELETE', '/sessions/' + s.id); await render(); })))),
      h('p', { class: 'weak' }, 'A session ends after 30 days, or after 14 without use. If there’s one that you don’t know, end it and tell whoever looks after your accounts.')));
}

async function render() {
  const [, first, id, part = ''] = location.pathname.split('/');
  try {
    if (first === 'reference') return await reference();
    if (first === 'sign-in' && id === 'password') return await passwordPage();
    if (first === 'sign-in') return alone('How do you like to sign in?', location.search.includes('app=') && h('p', {}, 'Excalipanel on your computer waits for you.'), chooseHow());
    if (!me) return signIn();
    me = await get('/me');
    frame();
    if (!first) await home();
    else if (first === 'o') await organization(id, part);
    else if (first === 'landscapes') await landscapePage(id);
    else if (first === 'boards') await boardPage(id);
    else if (first === 'invitations') await invitation(id);
    else if (first === 'account') await account();
    else if (first === 'proposals') await proposals();
    else if (first === 'operations') await operations();
    else if (first === 'assistants') await letIn();
    else gone();
  } catch (e) {
    if (e.status === 401) signIn();
    else if (e.word === 'sso') alone('Sign in once more', h('p', {}, e.message), h('p', {}, h('a', { class: 'button main', href: `${e.signIn}?next=${encodeURIComponent(location.pathname)}` }, 'Sign in')));
    else if (e.status === 404) gone();
    else {
      console.error(e);
      alone('That didn’t work', h('p', {}, e.message), h('p', {}, act('Try again', { class: 'main' }, render)));
    }
  }
}

async function start() {
  try {
    about = await get('/about');
    me = about.signedIn ? await get('/me') : null;
  } catch (e) {
    return alone('The server doesn’t answer', h('p', {}, e.message), h('p', {}, act('Try again', { class: 'main' }, start)));
  }
  await render();
}
start();
