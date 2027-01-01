// The page with what was done in an organization, and where that's sent. It's used by app.js, and uses what's in there.
'use strict';

const ACTIONS = {
  session: 'Signing in', 'session.started': 'Signed in', 'session.ended': 'Signed out', 'session.refused': 'Wasn’t let in', landscape: 'Landscapes', 'landscape.opened': 'Opened', 'landscape.read': 'Read by a program', 'landscape.changed': 'Changed',
  'landscape.created': 'Made', 'landscape.deleted': 'Deleted', 'landscape.copied': 'Copied', 'landscape.exported': 'Exported', 'landscape.imported': 'Imported into', 'landscape.ai-asked': 'Asked an AI about', diagram: 'Diagrams', 'diagram.opened': 'Looked at a diagram of',
  link: 'Links', 'link.created': 'Made a link', 'link.changed': 'Changed a link', 'link.revoked': 'Revoked a link', 'link.address-changed': 'Gave a link a new address', 'link.opened': 'Looked at a link', 'link.unlocked': 'Gave the password of a link',
  member: 'Members', 'member.joined': 'Joined', 'member.changed': 'Changed what somebody may do', 'member.removed': 'Removed somebody', people: 'People', 'people.read': 'Looked at who’s here', invitation: 'Invitations', 'invitation.sent': 'Invited', 'invitation.accepted': 'Accepted an invitation', 'invitation.withdrawn': 'Withdrew an invitation',
  request: 'Requests to join', 'request.made': 'Asked to join', 'request.withdrawn': 'Took back that they asked', 'request.settled': 'Decided about somebody who asked', organization: 'The organization', 'organization.created': 'Made the organization', 'organization.changed': 'Changed settings', 'organization.searched': 'Searched', 'organization.read': 'Looked at what’s new',
  doors: 'Access', 'doors.rules-changed': 'Changed from where it can be opened', 'doors.name-added': 'Added a name', 'doors.name-checked': 'Checked a name', 'doors.name-removed': 'Removed a name', 'doors.rules-lifted': 'Had it be opened from everywhere again',
  bills: 'Bills', 'bills.read': 'Looked at bills', 'bills.plan-chosen': 'Chose a plan', 'bills.plan-changed': 'Ended a plan, or had it go on', 'bills.card-changed': 'Changed how it’s paid', 'bills.people-changed': 'Changed who sees bills',
  team: 'Teams', 'team.created': 'Made a team', 'team.changed': 'Changed a team', 'team.deleted': 'Deleted a team', domain: 'Domains', 'domain.added': 'Added a domain', 'domain.checked': 'Checked a domain', 'domain.changed': 'Changed a domain', 'domain.removed': 'Removed a domain',
  technology: 'Technologies', 'technology.added': 'Added a technology', 'technology.changed': 'Changed a technology', 'technology.removed': 'Removed a technology', comment: 'Comments', 'comment.added': 'Commented', 'comment.changed': 'Changed a comment', 'comment.deleted': 'Deleted a comment', 'comment.read': 'Read comments',
  release: 'Releases', 'release.reported': 'Told of a release', 'release.changed': 'Changed a release', 'release.deleted': 'Deleted a release', 'release-hook': 'Addresses for releases', 'release-hook.created': 'Made an address for releases', 'release-hook.changed': 'Changed an address for releases', 'release-hook.deleted': 'Deleted an address for releases',
  runs: 'What runs', 'runs.told': 'Told what runs', 'runs.forgotten': 'Forgot what was found running', cluster: 'Clusters', 'cluster.connected': 'Connected a cluster', 'cluster.changed': 'Changed a cluster', 'cluster.disconnected': 'Disconnected a cluster',
  dashboard: 'Dashboards', 'dashboard.changed': 'Changed a dashboard', 'dashboard.deleted': 'Deleted a dashboard', 'dashboard.secret-changed': 'Changed the secret of a tile', 'technology.page-asked': 'Asked for the page of a technology', 'webhook.tested': 'Sent a test to a webhook',
  proposal: 'Proposals', 'proposal.reviewed': 'Reviewed a proposal', 'proposal.review-asked': 'Asked for a review', digest: 'Digests', 'digest.set': 'Set up a digest', 'digest.deleted': 'Ended a digest',
  'landscape.rules-changed': 'Changed how it’s changed', 'landscape.changed-around-rules': 'Changed without a proposal', 'landscape.access-changed': 'Changed what a team may do with',
  board: 'Boards', 'board.created': 'Made a board', 'board.opened': 'Opened a board', 'board.read': 'A program read a board', 'board.changed': 'Changed a board', 'board.exported': 'Downloaded a board', 'board.access-changed': 'Changed whom a board is for', 'board.deleted': 'Deleted a board', 'board.restored': 'Had a board back',
  key: 'Keys', 'key.created': 'Made a key', 'key.revoked': 'Revoked a key', 'key.secret-changed': 'Changed the secret of a key', assistant: 'Assistants', 'assistant.allowed': 'Let an assistant in', 'assistant.revoked': 'Ended an assistant',
  webhook: 'Webhooks', 'webhook.created': 'Made a webhook', 'webhook.changed': 'Changed a webhook', 'webhook.deleted': 'Deleted a webhook', 'webhook.secret-changed': 'Changed the secret of a webhook', 'webhook.resent': 'Sent an event again',
  sso: 'Single sign-on', 'sso.read': 'Looked at single sign-on', 'sso.prepared': 'Prepared a provider', 'sso.discarded': 'Discarded a provider', 'sso.tried': 'Tried a provider', 'sso.used': 'Began to use a provider', 'sso.changed': 'Changed single sign-on', 'sso.certificates-changed': 'Changed certificates', 'sso.person-forgotten': 'Forgot how somebody came in', 'sso.requirement-lifted': 'Let people in without single sign-on',
  audit: 'This log', 'audit.read': 'Looked at the log', 'audit.exported': 'Downloaded the log', 'audit.stream-changed': 'Changed where the log goes', 'audit.stream-deleted': 'Stopped sending the log', 'audit.stream-secret-changed': 'Changed the secret of the log', 'audit.stream-tested': 'Tried sending the log',
};
const actionName = a => ACTIONS[a] || a;
const OUTCOMES = { done: ['Done', ''], denied: ['Denied', 'bad'], failed: ['Failed', 'bad'] };
const BY = { browser: 'in a browser', app: 'in the app', api: 'over the API', assistant: 'by an assistant', link: 'with a link', server: '' };
const RANGES = [['1', 'The last day'], ['7', 'The last week'], ['30', 'The last 30 days'], ['', 'All of it']];

const SETTINGS = { line: 'new lines', editorsInvite: 'editors invite people', links: 'links', editorsShare: 'editors make links', ai: 'AI', aiModels: 'models of AI', integrations: 'other programs', assistants: 'assistants', linksSso: 'links need a sign-in', guestDomains: 'domains of guests', auditDays: 'days that this log is kept', recap: 'looking back at a year' };
/** A value that somebody chose. */
const plain = v => v === true ? 'on' : v === false ? 'off' : Array.isArray(v) ? v.map(x => typeof x === 'object' ? JSON.stringify(x) : x).join(', ') || 'none' : v && typeof v === 'object' ? Object.entries(v).map(([k, x]) => `${k} ${plain(x)}`).join(', ') : String(v);

/** Details in words, as far as there are any for it. */
function inWords(d) {
  const say = { role: v => `as ${roleName(v).toLowerCase()}`, everywhere: v => `all landscapes: ${(ACCESS.find(a => a[0] === v) || [v, v])[1].toLowerCase()}`, revision: v => `revision ${v}`, was: v => `before: ${[v.role && roleName(v.role).toLowerCase(), v.everywhere].filter(Boolean).join(', ')}`,
    changed: v => Object.entries(v).map(([k, n]) => many(n, k.replace(/-/g, ' '))).join(', '), device: v => v, with: v => v === 'single-sign-on' ? 'single sign-on' : '', password: v => v ? 'with a password' : '', why: v => v, singleSignOnMissing: () => 'without single sign-on', new: () => '',
    settings: v => Object.entries(v).map(([k, x]) => `${SETTINGS[k] || k}: ${plain(x)}`).join(', ') };
  return Object.entries(d).map(([k, v]) => say[k] ? say[k](v) : `${k}: ${plain(v)}`).filter(Boolean).join(' · ');
}

async function auditPage({ o, to }) {
  const [first, landscapes, { stream }] = await Promise.all([get(to + '/audit'), get(to + '/landscapes'), get(to + '/audit/stream')]);
  const families = [...new Set(first.actions.map(a => a.split('.')[0]))];
  const action = pick([['', 'Everything'], ...families.flatMap(f => [[f, actionName(f)], ...first.actions.filter(a => a.startsWith(f + '.')).map(a => [a, '\u2003' + actionName(a)])])], '', { 'aria-label': 'Kind of deed' });
  const actor = pick([['', 'Everybody'], ...first.actors.map(a => [a.id, a.name]), ['guest', 'Guests with a link'], ['outsider', 'Strangers'], ['server', 'The server']], '', { 'aria-label': 'Who' });
  const where = pick([['', 'All landscapes'], ...landscapes.map(l => [l.id, l.name])], '', { 'aria-label': 'Landscape' });
  const outcome = pick([['', 'Whatever came of it'], ...Object.entries(OUTCOMES).map(([k, v]) => [k, v[0]])], '', { 'aria-label': 'Outcome' });
  const range = pick(RANGES, '', { 'aria-label': 'Time' });
  const body = h('tbody', {}), none = nothing('Nothing like that is in the log.');
  const table = h('table', { class: 'log' }, h('thead', {}, h('tr', {}, ['When', 'Who', 'What', 'Outcome'].map(t => h('th', { scope: 'col' }, t)))), body);
  const more = act('Show more', {}, () => load(more.next));
  const query = before => new URLSearchParams(Object.entries({ action: action.value, actor: actor.value, landscape: where.value, outcome: outcome.value, since: range.value && Date.now() - range.value * DAY, before }).filter(x => x[1]).map(([k, v]) => [k, String(v)]));
  const row = e => {
    const about = [e.target && e.target.name, e.landscape && e.landscape.name].filter(Boolean).join(' · ');
    const from = [e.actor.email !== e.actor.name && e.actor.email, BY[e.actor.by], e.actor.address && e.actor.address !== 'unknown' && `from ${e.actor.address}`].filter(Boolean).join(', ');
    const words = inWords(e.details);
    return h('tr', {}, h('td', { 'data-of': 'When' }, h('time', { dateTime: e.time, title: `Number ${e.number}` }, new Date(e.time).toLocaleString('en', { day: 'numeric', month: 'short', hour: 'numeric', minute: '2-digit', second: '2-digit' }))),
      h('td', { 'data-of': 'Who' }, h('div', {}, h('strong', {}, e.actor.name), from && h('p', { class: 'weak' }, from))),
      h('td', { 'data-of': 'What' }, h('div', {}, h('span', { title: e.action }, actionName(e.action)), about && [': ', h('strong', {}, about)], words && h('p', { class: 'weak' }, words))),
      h('td', { 'data-of': 'Outcome' }, mark(...OUTCOMES[e.outcome])));
  };
  const show = (v, after) => {
    if (!after) body.replaceChildren();
    body.append(...v.entries.map(row));
    more.next = v.next;
    more.hidden = !v.next;
    table.hidden = body.children.length === 0;
    none.hidden = !table.hidden;
  };
  const load = async before => show(await get(`${to}/audit?${query(before)}`), before);
  for (const f of [action, actor, where, outcome, range]) f.onchange = () => load().catch(failed);
  show(first);
  const keep = h('input', { type: 'number', min: 30, max: 3650, required: true, value: String(first.days) });
  return [
    section('What was done', h('div', { class: 'head' }, h('div', { class: 'row' }, action, actor, where, outcome, range), h('div', { class: 'row' }, act('Look again', {}, () => load()), act('Download as CSV', {}, async () => { location.href = `/api${to}/audit.csv?${query()}`; }))),
      table, none, h('div', {}, more), h('p', { class: 'weak' }, 'Opening the same again within ten minutes is only noted once. Keys, passwords and addresses of links are never in here.')),
    section('How long it’s kept', form(async () => { const n = await api('PATCH', to, { settings: { auditDays: Number(keep.value) } }); Object.assign(o, n); say('Saved'); }, h('div', { class: 'row ends' }, field('Days', keep, 'At least 30. What’s older is deleted for good, within a minute of when you save a shorter time.'), h('button', {}, 'Save')))),
    streamPart(stream, to + '/audit/stream', first.actions),
  ];
}

function streamPart(s, at, actions) {
  const families = [...new Set([...actions.map(a => a.split('.')[0]), 'session', 'landscape', 'member', 'link', 'key', 'sso'])].sort((a, b) => actionName(a).localeCompare(actionName(b)));
  const edit = () => {
    const url = h('input', { type: 'url', required: true, maxLength: 2000, value: s ? s.url : '', placeholder: 'https:' + '//' });
    const which = pick([['all', 'Everything'], ['some', 'Only some']], s && s.actions.length ? 'some' : 'all');
    const boxes = families.map(f => Object.assign(check(actionName(f), !!s && s.actions.some(a => a === f || a.startsWith(f + '.'))), { family: f }));
    const list = h('div', { class: 'choices card', role: 'group', 'aria-label': 'What’s sent' }, boxes);
    const all = check('Also send what’s in the log already', false);
    const fit = () => { list.hidden = which.value === 'all'; };
    which.onchange = fit;
    fit();
    ask(s ? 'Change where the log goes' : 'Send the log on', [field('Where to', url, 'It has to begin with https, and be reachable from the internet. It gets JSON, signed as Standard Webhooks has it.'), field('What', which), list, !s && all].filter(Boolean), s ? 'Change it' : 'Begin', async () => {
      const chosen = boxes.filter(b => b.input.checked).flatMap(b => { const fine = s ? s.actions.filter(a => a.startsWith(b.family + '.')) : []; return fine.length ? fine : [b.family]; });
      if (which.value === 'some' && !chosen.length) throw new Error('Choose what’s sent.');
      const n = await api('PUT', at, { url: url.value, actions: which.value === 'all' ? [] : chosen, active: s ? s.active : true, all: all.input.checked });
      await render();
      if (n.secret) setTimeout(() => showOnce('It’s sent from now on', n.secret, 'the secret'));
    });
  };
  if (!s) return section('Send it on', h('p', {}, 'The log can go to where your company collects such things, such as Splunk or Sentinel, as soon as something is done.'), h('div', {}, act('Send the log on…', {}, edit)));
  const why = { ...WHY, 'secret-gone': 'the server can’t make its secret any more. Change the secret' }[s.why];
  const set = active => api('PUT', at, { url: s.url, actions: s.actions, active });
  return section('Send it on', h('ul', { class: 'list' }, h('li', {}, h('div', { class: 'what' }, h('code', {}, s.url), h('p', { class: 'weak' }, s.actions.length ? s.actions.map(actionName).join(', ') : 'Everything'),
    h('p', { class: 'weak' }, [s.worked ? `Got through ${within(when(s.worked))}` : 'Nothing got through yet', s.waiting > 0 ? `${s.waiting} to send` : 'all of it is there', s.lost > 0 && `${s.lost} were forgotten before they could be sent`, s.oldEnds > Date.now() && `signed with both secrets until ${clock(s.oldEnds)}`].filter(Boolean).join(', ') + '.'),
    s.failing && h('p', { class: 'bad' }, `Nothing gets through since ${within(when(s.failing))}, as ${why}${s.status ? ` (${s.status})` : ''}. Nothing is lost. It’s tried again${s.next > Date.now() ? ' ' + clock(s.next) : ' in a moment'}.`)),
  !s.active ? mark('Off') : s.failing ? mark('Failing', 'bad') : mark('On', 'good'),
  act('Try it', {}, async () => { const r = await api('POST', at + '/test', {}); say(r.arrived ? `It got there, and was answered with ${r.status}` : r.status ? `It was answered with ${r.status}` : `It didn’t get there: ${WHY[r.why] || r.why}`, !r.arrived); }),
  act('Change…', {}, edit),
  act('Change the secret…', {}, () => {
    const hours = pick([['0', 'Nothing is signed with it any more'], ['24', 'It’s also signed with it for another day'], ['168', 'It’s also signed with it for another week']], '24');
    ask('Change the secret?', field('What happens to the one before', hours), 'Change it', async () => { const n = await api('POST', at + '/secret', { hours: Number(hours.value) }); await render(); setTimeout(() => showOnce('There’s a new secret', n.secret, 'the secret')); });
  }),
  act(s.active ? 'Pause' : 'Go on', {}, async () => { await set(!s.active); await render(); }),
  act('Stop…', { class: 'danger' }, () => ask('Stop sending the log?', h('p', {}, 'How far it got is forgotten. The log itself stays.'), 'Stop', async () => { await api('DELETE', at); await render(); }, true)))));
}
