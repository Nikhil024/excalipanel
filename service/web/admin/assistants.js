// Letting assistants in: what an organization allows, what somebody allowed, and the page where they decide. It's used by app.js, and uses
// what's in there.
'use strict';

function assistantsPolicy(s, save) {
  const p = pick([['off', 'Nothing'], ['read', 'Look at what they may look at themselves'], ['write', 'Also change what they may change themselves, if they allow it']], s.assistants,
    { onchange: () => save({ settings: { assistants: p.value } }).catch(e => { p.value = s.assistants; failed(e); }) });
  return section('Assistants', field('What members can let an AI assistant do in their name', p, 'Such as Claude or Copilot, over MCP. What it reads goes to the service behind it. Turning this down counts at once for all that are let in already.'));
}

async function assistantsPart() {
  const all = await get('/assistants');
  return section('Assistants', h('p', { class: 'weak' }, 'These work with landscapes in your name. In the assistant, add this address as a remote MCP server:'), toCopy('Address', (about.address || location.origin) + '/mcp'),
    all.length === 0 ? nothing('You haven’t let any in.') : h('ul', { class: 'list' }, all.map(k => h('li', {}, h('div', { class: 'what' }, h('span', {}, k.name),
      h('p', { class: 'weak' }, [k.level === 'read' ? 'Reads' : 'Reads and changes', k.landscapes ? many(k.landscapes.length, 'landscape') : 'all you may see', k.organization && 'of ' + k.organization].filter(Boolean).join(' ')),
      h('p', { class: 'weak' }, `Let in ${within(when(k.created))}, ${k.used ? 'used ' + within(when(k.used)) : 'never used'}${k.ends ? ', until ' + day(k.ends) : ''}`)),
    act('End it', { class: 'danger', 'aria-label': `End what ${k.name} may do` }, async () => { await api('DELETE', '/assistants/' + k.id); await render(); say(`${k.name} isn’t let in any more`); })))));
}

/** The page where a program sent somebody, to be let in. */
async function letIn() {
  const q = new URLSearchParams(location.search), given = k => q.get(k) || '';
  const refused = text => alone('This can’t be let in', h('p', {}, text), h('p', { class: 'weak' }, 'Nothing was allowed. Begin again in the assistant, or tell whoever made it.'), h('p', {}, h('a', { class: 'button', href: '/' }, 'To the first page')));
  let asks;
  try {
    asks = await get(`/assistants/asks?client=${encodeURIComponent(given('client_id'))}&back=${encodeURIComponent(given('redirect_uri'))}`);
  } catch (e) {
    if (e.status !== 404) throw e;
    // nobody is sent anywhere that wasn't registered
    return refused('The program that sent you here isn’t registered, or wants the answer sent somewhere else.');
  }
  const back = params => {
    const u = new URL(given('redirect_uri'));
    for (const [k, v] of Object.entries({ ...params, iss: about.address, ...(given('state') && { state: given('state') }) })) u.searchParams.set(k, v);
    location.href = u.href;
  };
  if (given('response_type') !== 'code' || given('code_challenge_method') !== 'S256' || !given('code_challenge')) return refused('The program asked in a way that isn’t safe.');
  const can = asks.organizations.filter(o => o.assistants !== 'off' && o.landscapes.length);
  if (!can.length) {
    return refused(!asks.organizations.length ? 'You’re in no organization yet.' : asks.organizations.some(o => o.assistants !== 'off') ? 'There’s no landscape yet that you may see, and that it could work with.'
      : 'None of your organizations lets assistants in. An admin can change that in the settings.');
  }

  const org = pick(can.map(o => [o.id, o.name]), can[0].id);
  const places = h('div', { class: 'card', role: 'group', 'aria-label': 'Landscapes' });
  const writes = check('It may also change them, and start proposals', false, 'Only what you may change yourself, and what isn’t locked. The history says that it was the assistant.');
  const days = pick([['7', 'A week'], ['30', '30 days'], ['90', '90 days'], ['', 'Until I end it']], '30');
  let some = [];
  const fit = () => {
    const o = can.find(o => o.id === org.value);
    some = o.landscapes.map(l => Object.assign(check(l.name, o.landscapes.length === 1, !l.edit && 'You can only look at this one.'), { landscape: l.id }));
    places.replaceChildren(...some);
    writes.input.disabled = o.assistants !== 'write';
    if (writes.input.disabled) writes.input.checked = false;
    writes.title = writes.input.disabled ? 'The organization only lets assistants read' : '';
  };
  org.onchange = fit;
  fit();
  alone(`Let ${asks.name} in?`,
    h('p', {}, h('strong', {}, asks.name), ' is what the program calls itself. Your answer goes to ', h('strong', {}, asks.place), '. Only go on if you began this there yourself.'),
    form(async () => {
      const chosen = some.filter(c => c.input.checked).map(c => c.landscape);
      if (!chosen.length) throw new Error('Choose a landscape.');
      const r = await api('POST', '/assistants', { client: given('client_id'), back: given('redirect_uri'), challenge: given('code_challenge'), organization: org.value, landscapes: chosen, write: writes.input.checked, days: days.value ? Number(days.value) : null });
      back({ code: r.code });
    },
    h('div', { class: 'given' }, can.length > 1 && field('In', org), h('h3', {}, 'It may look at'), places, writes, field('For how long', days),
      h('p', { class: 'weak' }, 'What it reads there goes to the service behind the assistant, with all descriptions. Comments aren’t part of it. You can end this at any time on your own page.'),
      h('div', { class: 'row' }, h('button', { class: 'main' }, 'Let it in'), act('No', {}, () => back({ error: 'access_denied' }))))));
}
