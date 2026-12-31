// The page for single sign-on: which identity provider an organization has, whether it works, and what becomes of people. It's used by app.js,
// and uses what's in there.
'use strict';

/** Where browsers and the app find out how somebody likes to sign in. What came along with the address goes on with it. */
function chooseHow() {
  const q = new URLSearchParams(location.pathname === '/sign-in/choose' ? location.search : '?next=' + encodeURIComponent(location.pathname + location.search));
  const email = h('input', { type: 'email', required: true, autocomplete: 'username', placeholder: 'you@company.com' });
  const go = form(async () => {
    const to = new URLSearchParams(q);
    to.set('email', email.value);
    location.href = '/sign-in/sso?' + to;
  }, h('div', { class: 'row ends' }, h('div', { class: 'grows' }, field('Your mail address at work', email)), h('button', {}, 'Continue')));
  const usual = new URLSearchParams(q);
  usual.set('with', 'provider');
  return [about.accounts && passwordPart(wayOf()), about.provider && h('p', {}, h('a', { class: 'button main', href: '/sign-in?' + usual }, `Sign in with ${about.provider}`)),
    about.sso && h('section', { class: 'card', 'aria-label': 'Single sign-on' }, h('h2', {}, 'Single sign-on'), h('p', { class: 'weak' }, 'If your company has its own way to sign in, use that.'), go)];
}

const PROVIDERS = [
  ['entra', 'Microsoft Entra ID', ['Enterprise applications', 'New application, and “Create your own”', 'Single sign-on, SAML', 'Copy “App Federation Metadata Url”']],
  ['okta', 'Okta', ['Applications', 'Create App Integration, SAML 2.0', 'Add an attribute “email” with user.email', 'Copy “Metadata URL” under Sign On']],
  ['google', 'Google Workspace', ['Apps, Web and mobile apps', 'Add custom SAML app', 'Download the metadata', 'Map “Primary email” to “email”']],
  ['other', 'Another one', ['Make an application for SAML 2.0', 'Have it send the mail address as “email”', 'Get its metadata, as an address or a file']],
];

async function signInPage({ o, to }) {
  const at = to + '/sso';
  const v = await get(at);
  const change = async what => { await api('PATCH', at, what); await render(); };
  return [
    v.active && stateOf(v, o, change),
    v.next ? trialPart(v, o, at) : v.now ? null : beginPart(v, at),
    v.now && providerPart(v, at),
    v.now && rulesPart(v, change),
    v.now && neededPart(v, o, change),
    v.now && peoplePart(v, at),
    v.active && section('Turn it off', h('p', { class: 'weak' }, 'People sign in the other way again. Those who only came in by single sign-on are known again if they do that with the same address.'),
      h('div', {}, act('Turn single sign-on off…', { class: 'danger', disabled: v.required }, () => ask('Turn single sign-on off?', h('p', {}, `${many(v.people.filter(p => p.only).length, 'person', 'people')} only ever came in by it, and have to sign in with ${about.provider || 'the other way'} after this. What’s set here stays.`), 'Turn it off', () => change({ active: false }), true)),
        v.required && h('p', { class: 'weak' }, 'It’s needed to get in at the moment. Change that first.'))),
    !v.active && v.now && !v.next && section('It’s off', h('div', {}, act('Turn it on again', { class: 'main' }, () => change({ active: true })))),
  ];
}

function stateOf(v, o, change) {
  const last = v.now.certificates.reduce((a, c) => Math.max(a, c.ends), 0), soon = last - Date.now() < 30 * DAY;
  const why = [!v.domains.length && 'No domain is proven to be yours, so nobody gets in by it. That’s in the settings.', v.lookFailed && `The metadata couldn’t be looked up: ${v.lookFailed}`,
    soon && (last < Date.now() ? `The certificate ran out on ${day(last)}. It still counts, but add a new one.` : `The certificate runs out on ${day(last)}. Add the one that comes after it.`)].filter(Boolean);
  return h('div', { class: 'note', role: 'status' }, h('p', {}, h('strong', {}, v.required ? 'Everybody needs single sign-on to get in. ' : 'Single sign-on is on. '), v.used ? `Somebody last came in by it ${within(when(v.used))}.` : 'Nobody came in by it yet.'),
    why.map(w => h('p', { class: 'bad' }, w)), !v.proven && h('p', {}, h('a', { class: 'button', href: `/sign-in/saml/${o.id}?next=/o/${o.id}/sign-in` }, 'Sign in with it yourself')));
}

/** What the provider has to know. */
const hereFields = v => h('div', { class: 'stack' }, toCopy('Entity ID, also called audience or identifier', v.here.entity), toCopy('Address for answers, also called ACS or reply URL', v.here.answers),
  h('p', { class: 'weak' }, 'Or give it all at once: ', h('a', { href: v.here.metadata }, 'the metadata of this server'), '. For a tile at your provider, use ', h('code', {}, v.here.start), ' as the start or sign-on URL.'));

function beginPart(v, at) {
  const which = pick(PROVIDERS.map(p => [p[0], p[1]]), 'entra');
  const steps = h('ol', { class: 'how' });
  const fit = () => steps.replaceChildren(...PROVIDERS.find(p => p[0] === which.value)[2].map(s => h('li', {}, s)));
  which.onchange = fit;
  fit();
  return [
    section('Single sign-on', h('p', {}, 'People sign in with the identity provider of your company, such as Okta or Entra ID, by SAML 2.0. What you set here changes nothing until you’ve tried it.'),
      !v.domains.length && h('p', { class: 'nothing' }, 'Show first that the domain of your addresses is yours, in the settings. Only people with an address there get in by this.')),
    section('1. At your provider', h('div', { class: 'card' }, field('Which one do you have?', which), steps, hereFields(v))),
    section('2. Here', providerForm(null, at)),
  ];
}

/** `p` is how it is, or nothing for a new one. */
function providerForm(p, at) {
  const url = h('input', { type: 'url', value: (p && p.metadataUrl) || '', placeholder: 'https://' });
  const xml = h('textarea', { spellcheck: false, placeholder: '<EntityDescriptor …' });
  const file = h('input', { type: 'file', accept: '.xml,text/xml,application/xml,application/samlmetadata+xml', onchange: async () => { if (file.files[0]) xml.value = await file.files[0].text(); } });
  const entity = h('input', { value: (p && p.entity) || '' }), sso = h('input', { type: 'url', value: (p && p.url) || '' }), pem = h('textarea', { spellcheck: false, placeholder: '-----BEGIN CERTIFICATE-----' });
  const names = { email: 'email', name: 'displayName', groups: 'groups' };
  const inputs = Object.fromEntries(Object.keys(names).map(k => [k, h('input', { value: (p && p[k]) || '', placeholder: names[k] })]));
  return h('div', { class: 'card' }, form(async () => {
    const own = Object.fromEntries(Object.entries(inputs).map(([k, i]) => [k, i.value || null]));
    const certificates = pem.value.split(/(?=-----BEGIN)/).map(s => s.trim()).filter(Boolean);
    await api('PUT', at + '/next', url.value ? { metadataUrl: url.value, ...own } : xml.value.trim() ? { metadata: xml.value, ...own } : { entity: entity.value, url: sso.value, certificates, ...own });
    await render();
  },
  field('The address of its metadata', url, 'The best way, if your provider has one: new certificates are then noticed by themselves.'),
  h('details', {}, h('summary', {}, 'Or its metadata as a file'), field('The file', file), field('Or what’s in it', xml)),
  h('details', {}, h('summary', {}, 'Or one by one'), field('Entity ID, also called issuer', entity), field('Where people sign in (SSO URL)', sso), field('Certificate', pem, 'What the provider signs with. Several can be below each other.')),
  h('details', {}, h('summary', {}, 'What it calls things'), h('p', { class: 'weak' }, 'Only needed if the usual names aren’t found. You see all that your provider sends when you try it.'),
    field('Attribute with the mail address', inputs.email), field('Attribute with the name', inputs.name), field('Attribute with the groups', inputs.groups)),
  h('div', {}, h('button', { class: 'main' }, 'Go on'))));
}

function trialPart(v, o, at) {
  const t = v.tried, fine = t && !t.problem;
  const said = t && t.said;
  return section(v.now ? 'Prepared, but not used yet' : 'Try it', h('div', { class: 'card' },
    h('p', {}, h('strong', {}, v.next.entity)), h('p', { class: 'weak' }, `${many(v.next.certificates.length, 'certificate')}. `, 'People are sent to ', h('code', {}, v.next.url)),
    v.now && h('p', {}, 'Until you use it, everybody signs in as before.'),
    h('div', { class: 'row' }, h('a', { class: 'button' + (fine ? '' : ' main'), href: `/sign-in/saml/${o.id}?try=1` }, t ? 'Try it again' : 'Try it'),
      fine && act('Use it from now on', { class: 'main' }, async () => { await api('POST', at + '/use'); await render(); say('Single sign-on is on'); }),
      act('Discard', { class: 'plain' }, async () => { await api('DELETE', at + '/next'); await render(); })),
    t && h('div', { role: 'status' }, fine ? h('p', {}, mark('It works', 'good'), ` ${within(when(t.time))}`) : h('p', { class: 'bad' }, t.problem),
      t.anew && h('p', {}, 'It calls people something else than before. Once it’s used, everybody is found by their mail address once more.'),
      said && h('table', {}, h('tbody', {}, [['Address', said.email], ['Name', said.name || 'It isn’t told'], ['Groups', said.groups.join(', ') || 'None'], ['Known as', said.subject], ...Object.entries(said.attributes).map(([k, l]) => [k, l.join(', ')])]
        .map(([k, x]) => h('tr', {}, h('th', { scope: 'row' }, k), h('td', {}, x)))))),
    !v.now && h('details', { open: !t || !!t.problem }, h('summary', {}, 'What your provider has to know'), hereFields(v))));
}

function providerPart(v, at) {
  const p = v.now;
  const pem = h('textarea', { required: true, spellcheck: false, placeholder: '-----BEGIN CERTIFICATE-----' });
  const row = c => h('li', {}, h('div', { class: 'what' }, h('span', {}, c.ends < Date.now() ? `Ran out on ${day(c.ends)}` : `Until ${day(c.ends)}`), h('p', { class: 'weak' }, h('code', {}, c.print.slice(0, 16) + '…'))),
    c.used && mark('Signs now', 'good'), c.ends < Date.now() && mark('Ran out', 'bad'),
    p.certificates.length > 1 && !c.used && act('Remove', { class: 'danger', 'aria-label': `Remove the certificate until ${day(c.ends)}` }, async () => { await api('DELETE', `${at}/certificates/${c.print}`); await render(); }));
  return section('The provider', h('div', { class: 'card' }, h('div', { class: 'head' }, h('h3', {}, p.entity), !v.next && act('Change…', {}, () => {
    const box = document.getElementById('changing');
    box.replaceChildren(h('p', { class: 'weak' }, 'What’s in use stays until you’ve tried the new one.'), providerForm(p, at));
    box.querySelector('input').focus();
  })), h('p', { class: 'weak' }, p.metadataUrl ? ['Looked up each day at ', h('code', {}, p.metadataUrl), v.looked && `, last ${within(when(v.looked))}`] : 'Set by hand. If your provider has an address for its metadata, new certificates can be noticed by themselves.'), h('details', {}, h('summary', {}, 'What your provider has to know'), hereFields(v))),
  h('div', { id: 'changing' }),
  h('h3', {}, 'What it signs with'), h('ul', { class: 'list' }, p.certificates.map(row)),
  h('div', { class: 'row' }, act('Add a certificate…', {}, () => ask('Add a certificate', [h('p', {}, 'Add the new one before your provider uses it. Both count until you remove the old one, so nobody notices the change.'), field('Certificate', pem)], 'Add it', async () => {
    await api('POST', at + '/certificates', { certificate: pem.value });
    await render();
  }))));
}

function rulesPart(v, change) {
  const r = v.rules;
  const roles = ROLES.slice(0, 2);
  const days = pick([['1', 'A day'], ['7', 'A week'], ['14', 'Two weeks'], ['30', '30 days']].concat(['1', '7', '14', '30'].includes(String(r.days)) ? [] : [[String(r.days), `${r.days} days`]]), String(r.days));
  const join = check('People can come in who weren’t invited', r.join, 'Whoever your provider lets through, with an address at a domain of yours.');
  const role = pick(roles, r.role), everywhere = pick(ACCESS, r.everywhere);
  const list = h('div', { class: 'stack' });
  const groups = r.groups.map(g => ({ ...g }));
  const paint = () => list.replaceChildren(...groups.map((g, i) => {
    const name = h('input', { value: g.group, required: true, oninput: () => { g.group = name.value; } });
    const a = pick(ROLES, g.role, { onchange: () => { g.role = a.value; } }), b = pick(ACCESS, g.everywhere, { onchange: () => { g.everywhere = b.value; } });
    return h('div', { class: 'row ends' }, h('div', { class: 'grows' }, field('Group', name)), field('Role', a), field('Landscapes', b), act('Remove', { class: 'danger', 'aria-label': `Remove the group ${g.group}` }, () => { groups.splice(i, 1); paint(); }));
  }));
  paint();
  return section('What people get', h('div', { class: 'card' }, form(async () => {
    await change({ rules: { days: Number(days.value), join: join.input.checked, role: role.value, everywhere: everywhere.value, groups } });
    say('Saved');
  }, field('Have to sign in again after', days), join, h('div', { class: 'row' }, field('Somebody new is', role), field('And may do with landscapes', everywhere)),
  h('details', { open: groups.length > 0 }, h('summary', {}, 'Let groups at your provider decide'), h('div', { class: 'stack' }, h('p', { class: 'weak' }, 'If there’s any, roles are set anew each time that somebody signs in, by the group that gives most. Whoever is in none gets the same as somebody new. The last admin stays one.'), list,
    h('div', {}, act('Add a group', {}, () => { groups.push({ group: '', role: 'editor', everywhere: 'edit' }); paint(); })))),
  h('div', {}, h('button', { class: 'main' }, 'Save')))));
}

function neededPart(v, o, change) {
  const admins = v.people.filter(p => p.role === 'admin' && !p.only);
  const outside = v.people.filter(p => !p.own && !v.recovery.includes(p.user));
  const some = (l, chosen) => l.map(p => Object.assign(check(p.name, chosen.includes(p.user), p.email), { user: p.user }));
  const chosen = boxes => boxes.filter(b => b.input.checked).map(b => b.user);
  if (v.required) {
    const boxes = some(admins, v.recovery);
    return section('Nobody gets in without it', h('div', { class: 'card' }, h('p', {}, 'These admins can also sign in the other way, for when the provider fails:'), boxes,
      h('div', { class: 'row' }, act('Save who that is', {}, async () => { await change({ recovery: chosen(boxes) }); say('Saved'); }), act('Let people in without it again…', { class: 'danger' }, () => ask('Let people in without single sign-on?', h('p', {}, 'Everybody who’s in here can sign in the other way again, also those who left your company and still are members.'), 'Let them in', () => change({ required: false }), true)))));
  }
  return section('Need it from everybody', h('p', {}, 'As long as people can also sign in the other way, somebody who left your company may still get in.'),
    outside.length > 0 && h('p', { class: 'bad' }, `${many(outside.length, 'member has', 'members have')} no address at a domain of yours, and couldn’t come in any more: ${outside.slice(0, 5).map(p => p.name).join(', ')}${outside.length > 5 ? ' and others' : ''}.`),
    !v.proven && h('p', { class: 'weak' }, 'Sign in with it yourself first. Then it’s sure that it works.'),
    h('div', {}, act('Need single sign-on…', { class: 'main', disabled: !v.proven || !v.active }, () => {
      const boxes = some(admins, admins.some(p => p.user === me.user) ? [me.user] : []);
      ask('Need single sign-on from everybody?', [h('p', {}, 'Whoever came in another way has to sign in once more, right now. Assistants of people who never came in by it stop. Keys of the organization go on.'),
        h('fieldset', {}, h('legend', {}, 'Who still gets in if your provider fails?'), boxes.length ? boxes : h('p', { class: 'bad' }, 'There’s no admin who can sign in the other way.'))], 'Need it', () => change({ required: true, recovery: chosen(boxes) }));
    })));
}

function peoplePart(v, at) {
  const known = v.people.filter(p => p.last);
  return h('details', {}, h('summary', {}, `Came in by it (${known.length})`), known.length === 0 ? nothing('Nobody yet.') : h('ul', { class: 'list' }, known.map(p => h('li', {}, h('div', { class: 'what' }, h('span', {}, p.name), h('p', { class: 'weak' }, `${p.email}, last ${within(when(p.last))}`)),
    act('Forget…', { 'aria-label': `Forget how ${p.name} came in` }, () => ask(`Forget how ${p.name} came in?`, h('p', {}, 'Do this if their account at your provider is another one now. The next one with their address is taken for them.'), 'Forget it', async () => { await api('DELETE', `${at}/people/${p.user}`); await render(); }))))));
}
