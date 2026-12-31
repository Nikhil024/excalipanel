// Accounts that are kept on this server: signing in with a password, choosing one, and the list for whoever runs it. It's used by app.js, and
// uses what's in there.
'use strict';

const passwordField = (auto, props) => h('input', { type: 'password', required: true, maxLength: 200, autocomplete: auto, ...props });
const PASSWORD_ABOUT = 'At least 10 letters or signs. Three or four words that have nothing to do with each other are easy to keep in mind.';

/** What was in the address goes on: where to go after this, and the app that waits. */
const wayOf = () => location.pathname === '/sign-in/choose' ? Object.fromEntries(new URLSearchParams(location.search)) : { next: location.pathname + location.search };

function passwordPart(way) {
  const email = h('input', { type: 'email', required: true, autocomplete: 'username', maxLength: 254 }), password = passwordField('current-password');
  const forgot = () => {
    if (!about.mail) return ask('Forgot your password?', h('p', {}, 'This server can’t send mail. Ask whoever runs it for a new password.'), 'Fine', () => {});
    const to = h('input', { type: 'email', required: true, value: email.value, autocomplete: 'username' });
    ask('Forgot your password?', [h('p', {}, 'If there’s an account with this address, it gets a mail to choose another one with.'), field('Your mail address', to)], 'Send it', async () => { await api('POST', '/accounts/forgot', { email: to.value }); say('Look at your mail. It can take some minutes'); });
  };
  return form(async () => {
    try {
      location.href = (await api('POST', '/accounts/sign-in', { email: email.value, password: password.value, way })).to;
    } catch (e) {
      password.value = '';
      password.focus();
      throw e;
    }
  }, field('Mail address', email), field('Password', password), h('div', { class: 'row' }, h('button', { class: 'main' }, 'Sign in'), act('Forgot it?', { class: 'plain' }, forgot)));
}

/** For somebody who may choose one, by an address that they were given. */
function choosePart(token, who, way) {
  const name = h('input', { required: true, maxLength: 80, value: who.name, autocomplete: 'name' }), password = passwordField('new-password', { minLength: 10 }), again = passwordField('new-password', { minLength: 10 });
  const email = h('input', { type: 'email', readOnly: true, value: who.email, autocomplete: 'username' });
  return form(async () => {
    if (password.value !== again.value) throw Object.assign(new Error('The two passwords aren’t the same.'), { status: 0 });
    location.href = (await api('POST', '/accounts/choose', { token, name: name.value, password: password.value, way })).to;
  }, field('Mail address', email), field('What others see you as', name), field('Password', password, PASSWORD_ABOUT), field('The same password again', again), h('div', { class: 'row' }, h('button', { class: 'main' }, who.new ? 'Make my account' : 'Take this password')));
}

async function passwordPage() {
  document.getElementById('top').replaceChildren();
  const token = location.hash.slice(1);
  try {
    const who = await api('POST', '/accounts/look', { token });
    alone(who.new ? 'Welcome' : 'A new password', h('p', {}, who.new ? 'Choose a password, and you’re in.' : 'You’re signed out everywhere else then.'), choosePart(token, who, { next: '/' }));
  } catch (e) {
    alone('That doesn’t work', h('p', {}, e.message), h('p', {}, h('a', { class: 'button', href: '/' }, 'To the beginning')));
  }
}

/** Below an invitation, for somebody who has no account yet. */
async function invitedPart() {
  const token = location.pathname.split('/')[2];
  try {
    const who = await api('POST', '/accounts/look', { token });
    return h('section', { class: 'card', 'aria-label': 'New here' }, h('h2', {}, 'New here?'), choosePart(token, who, wayOf()));
  } catch (e) {
    return h('p', { class: 'weak' }, e.message);
  }
}

function changePasswordPart() {
  const old = passwordField('current-password'), next = passwordField('new-password', { minLength: 10 });
  const f = form(async () => {
    await api('POST', '/accounts/password', { old: old.value, new: next.value });
    await render();
    say('Changed. You’re signed out everywhere else');
  }, h('input', { type: 'email', value: me.email, autocomplete: 'username', hidden: true }), field('The one you have now', old), field('The new one', next, PASSWORD_ABOUT), h('div', {}, h('button', {}, 'Change it')));
  return section('Password', f);
}

function givenLink(title, address) {
  ask(title, [h('p', {}, 'Pass this on. Whoever has it can choose the password, once and within three days, so only give it to them.'), toCopy('Address', address)], 'Done', () => {});
}

/** For whoever runs the server. */
async function accountsPart() {
  const all = await get('/accounts');
  const add = () => {
    const email = h('input', { type: 'email', required: true, maxLength: 254 }), name = h('input', { required: true, maxLength: 80 }), hand = check('I’ll pass the address to choose a password on myself', false);
    ask('Make an account', [h('p', {}, 'Only for an address that you know is theirs. Invitations and more go by it.'), field('Mail address', email), field('Name', name), about.mail && hand], 'Make it', async () => {
      const r = await api('POST', '/accounts', { email: email.value, name: name.value, by_hand: hand.input.checked });
      await render();
      if (r.address) givenLink(`${name.value} has an account`, r.address); else say(`${email.value} got a mail`);
    });
  };
  const renew = a => ask(`A new password for ${a.name}?`, h('p', {}, about.mail ? 'They get a mail to choose one with. The old one goes on working until then.' : 'You get an address to pass on. The old one goes on working until they choose another.'), 'Go on', async () => {
    const r = await api('POST', `/accounts/${a.user}/link`, {});
    if (r.address) givenLink(`A new password for ${a.name}`, r.address); else say(`${a.email} got a mail`);
  });
  const turn = (a, off) => async () => { await api('PATCH', '/accounts/' + a.user, { off }); await render(); say(off ? `${a.name} doesn’t get in any more` : `${a.name} gets in again`); };
  return h('section', { 'aria-label': 'Accounts' }, h('div', { class: 'head' }, h('h2', {}, 'Accounts'), act('Make one…', {}, add)),
    h('p', { class: 'weak' }, 'Who can sign in here with a password. What they may do is up to the organizations that they’re in.'),
    h('ul', { class: 'list' }, all.map(a => h('li', {}, h('div', { class: 'what' }, h('span', {}, a.name, ' ', a.off ? mark('Turned off') : !a.ready && mark('No password yet')), h('p', { class: 'weak' }, `${a.email}, since ${day(a.created)}${a.seen ? `, here ${within(when(a.seen))}` : ''}`)),
      h('div', { class: 'row' }, !a.off && act('New password…', { 'aria-label': `New password for ${a.name}` }, () => renew(a)),
        a.user !== me.user && (a.off ? act('Turn on', { 'aria-label': `Turn on ${a.name}` }, turn(a, false)) : act('Turn off…', { class: 'danger', 'aria-label': `Turn off ${a.name}` }, () => ask(`Turn the account of ${a.name} off?`, h('p', {}, 'They’re signed out everywhere, and can’t sign in. What they made stays, and so do their places in organizations.'), 'Turn it off', turn(a, true), true))))))));
}
