// Single sign-on, guests of links and the log in the real pages, with the demo server and a real Keycloak. It isn't among the tests, as it needs both:
//
//   KC_BOOTSTRAP_ADMIN_USERNAME=admin KC_BOOTSTRAP_ADMIN_PASSWORD=admin bin/kc.sh start-dev --http-port=8181
//   cargo run -p excalipanel-demo -- 8090          tells the address of a link, and the id of the organization within the others
//   node keycloak.cjs http://localhost:8090 <organization> <folder for pictures> <address of the link>
const { chromium } = require('playwright'); const { execFileSync } = require('child_process'); const fs = require('fs');
const [,, A, O, OUT, LINK] = process.argv; const ok = (c, w) => { console.log((c ? 'ok    ' : 'FAIL  ') + w); if (!c) process.exitCode = 1; };
(async () => {
  const b = await chromium.launch(); const wrong = [];
  const fresh = async (o = {}) => { const c = await b.newContext({ viewport: { width: 1240, height: 900 }, deviceScaleFactor: 2, ...o }); const p = await c.newPage(); p.setDefaultTimeout(9000); p.on('pageerror', e => wrong.push(e.message)); p.on('console', m => { if (m.type() === 'error' && !/40[0-9]/.test(m.text())) wrong.push(m.text()); }); return p; };
  const shot = (p, n, full) => p.screenshot({ path: `${OUT}/${n}.png`, fullPage: !!full });
  const kc = async (p, who) => { await p.waitForURL(/localhost:8181/); await p.fill('#username', who); await p.fill('#password', 'pw'); await p.click('#kc-login'); };
  const p = await fresh();
  await p.goto(A); await p.getByRole('link', { name: /Sign in with/ }).click(); await p.getByRole('link', { name: 'Ann' }).click(); await p.waitForURL(A + '/');
  await p.goto(`${A}/o/${O}/sign-in`); await p.getByRole('heading', { name: 'At your provider' }).waitFor();
  const entity = await p.getByLabel(/^Entity ID, also called audience/).inputValue(), acs = await p.getByLabel(/^Address for answers/).inputValue();
  ok(entity === `${A}/saml/${O}`, 'the page says what the provider has to know');
  console.log(execFileSync('python3', [__dirname + '/keycloak.py', entity, acs]).toString().trim());
  await shot(p, '430-single-sign-on', true);
  await p.getByLabel('The address of its metadata').fill('http://localhost:8181/realms/acme/protocol/saml/descriptor');
  await p.getByRole('button', { name: 'Go on' }).click();
  await p.getByRole('link', { name: 'Try it' }).click(); await shot(p, 'x-keycloak'); await kc(p, 'ann');
  await p.getByText('It works').waitFor(); await shot(p, '431-it-works', true);
  ok(await p.getByRole('cell', { name: 'ann@example.com' }).first().isVisible(), 'the trial says what came');
  await p.getByRole('button', { name: 'Use it from now on' }).click(); await p.getByText('Single sign-on is on.').first().waitFor();
  await p.getByText('Let groups at your provider decide').click(); await p.getByRole('button', { name: 'Add a group' }).click(); await p.getByLabel('Group', { exact: true }).fill('architects');
  await p.getByLabel('People can come in who').check(); await p.locator('section[aria-label="What people get"]').getByRole('button', { name: 'Save' }).click(); await p.waitForTimeout(500);
  await p.getByRole('link', { name: 'Sign in with it yourself' }).click(); await p.waitForURL(/\/o\/.*sign-in/); await p.getByRole('button', { name: 'Need single sign-on…' }).click();
  await p.getByRole('dialog').waitFor(); await shot(p, '433-need-it'); await p.getByRole('button', { name: 'Need it', exact: true }).click(); await p.getByText('Everybody needs single sign-on').waitFor();
  await shot(p, '432-in-use', true);
  // Finn is new, and in a group that edits
  const f = await fresh(); await f.goto(A); await f.getByLabel('Your mail address at work').waitFor(); await shot(f, '434-how-to-sign-in');
  await f.getByLabel('Your mail address at work').fill('finn@example.com'); await f.getByRole('button', { name: 'Continue' }).click(); await kc(f, 'finn'); await f.getByText('Hello Finn').waitFor(); await shot(f, '435-in-by-it');
  ok(await f.getByText('Editor').first().isVisible(), 'the group made an editor of somebody new');
  // somebody of another domain
  const m = await fresh(); await m.goto(`${A}/sign-in/saml/${O}`); await kc(m, 'mal'); await m.getByText("isn't an address at a domain").waitFor(); ok(true, 'another domain is refused'); await shot(m, '436-another-domain');
  // Ben has a session of the other kind, which isn't enough any more
  const n = await fresh(); await n.goto(`${A}/sign-in?with=provider`); await n.getByRole('link', { name: 'Ben' }).click(); await n.getByRole('link', { name: 'Sign in to it' }).waitFor(); await shot(n, '437-once-more');
  await n.getByRole('link', { name: 'Sign in to it' }).click(); await kc(n, 'ben'); await n.getByRole('heading', { name: 'Acme' }).waitFor(); ok(true, 'Ben gets in once he came by it');
  // links need it
  await p.goto(`${A}/o/${O}/settings`); await p.getByLabel('Whoever has a link has to sign in too').check(); await p.waitForTimeout(400); await p.getByText('Who may use links then').click(); await p.getByLabel('Domains of their mail addresses').fill('partner.example'); await p.getByRole('button', { name: 'Save the domains' }).click(); await p.waitForTimeout(600);
  await p.locator('section[aria-label="People and links"]').screenshot({ path: `${OUT}/440-links-need-it.png` });
  const g = await fresh(); await g.goto(LINK); await g.getByRole('button', { name: 'Sign in' }).waitFor(); await shot(g, '441-a-link-asks'); await g.getByRole('button', { name: 'Sign in' }).click(); await kc(g, 'pat');
  await g.getByRole('heading', { name: 'Checkout example' }).waitFor(); await g.waitForTimeout(800); await shot(g, '442-a-guest'); ok(!/sso=/.test(g.url()), 'nothing of it stays in the address');
  await g.goto(A); ok(await g.getByText('Single sign-on').first().isVisible(), 'a guest has no account'); await g.goto(LINK); await g.getByRole('heading', { name: 'Checkout example' }).waitFor();
  const h = await fresh(); await h.goto(LINK); await h.getByRole('button', { name: 'Sign in' }).click(); await kc(h, 'mal'); await h.getByText("isn't an address that this is shared with").waitFor(); ok(true, 'a guest of another domain is refused');
  // the log
  await p.goto(`${A}/o/${O}/audit`); await p.getByRole('heading', { name: 'What was done' }).waitFor(); await p.waitForTimeout(400); await shot(p, '450-audit-log', false);
  await p.getByLabel('Who', { exact: true }).selectOption({ label: 'Guests with a link' }); await p.waitForTimeout(500); ok(await p.getByText('pat@partner.example').first().isVisible(), 'the guest is in the log'); await p.getByLabel('Who', { exact: true }).selectOption('');
  await p.getByLabel('Kind of deed').selectOption('session'); await p.waitForTimeout(500); await shot(p, '451-who-signed-in');
  const [d] = await Promise.all([p.waitForEvent('download'), p.getByRole('button', { name: 'Download as CSV' }).click()]); const text = fs.readFileSync(await d.path(), 'utf8'); ok(text.startsWith('number,time') && text.includes('session.refused'), 'the table is downloaded, as filtered');
  // sent on to where such things are collected
  const got = []; let away = false; const srv = require('http').createServer((q, r) => { let t = ''; q.on('data', x => { t += x; }); q.on('end', () => { if (!away) got.push(JSON.parse(t)); r.statusCode = away ? 503 : 204; r.end(); }); }).listen(9000);
  await p.goto(`${A}/o/${O}/audit`); await p.getByRole('button', { name: 'Send the log on…' }).click(); await p.getByLabel('Where to').fill('http://localhost:9000/collector'); await p.getByLabel('Also send what').check(); await shot(p, 'x-new-stream'); await p.getByRole('button', { name: 'Begin' }).click();
  await p.getByRole('button', { name: 'I have it' }).click(); await p.waitForTimeout(2500); await p.reload(); await p.getByText('Got through').waitFor();
  const numbers = got.flatMap(g => g.entries.map(e => e.number)); ok(numbers.length > 20 && numbers.every((n, i) => n === i + 1), `all of the log got there in order, ${numbers.length} entries`);
  await p.locator('section[aria-label="Send it on"]').screenshot({ path: `${OUT}/453-sent-on.png` });
  away = true; await p.waitForTimeout(500); await p.goto(`${A}/o/${O}/people`); await p.goto(`${A}/o/${O}/sign-in`); await p.getByRole('button', { name: 'Save who that is' }).click(); await p.waitForTimeout(2500); await p.goto(`${A}/o/${O}/audit`); await p.getByText('Nothing gets through since').waitFor(); await p.locator('section[aria-label="Send it on"]').screenshot({ path: `${OUT}/454-not-getting-through.png` }); srv.close(); srv.closeAllConnections();
  const small = await fresh({ viewport: { width: 390, height: 844 }, colorScheme: 'dark', storageState: await p.context().storageState() }); await small.goto(`${A}/o/${O}/audit`); await small.waitForTimeout(700); await shot(small, '452-on-a-phone');
  ok(await small.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'it fits on a phone'); await small.goto(`${A}/o/${O}/sign-in`); await small.waitForTimeout(700); ok(await small.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'so does single sign-on'); await shot(small, 'x-phone-sso');
  ok(wrong.length === 0, 'nothing went wrong on any page ' + wrong.join(' | ')); await b.close();
})().catch(e => { console.error('FAIL', e.message.split('\n').slice(0, 6).join('\n')); process.exit(1); });
