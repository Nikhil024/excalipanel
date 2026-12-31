// Accounts that are kept on the server, in a browser: the first one, somebody new, an invitation, and another password. Run by `browser.rs`,
// which starts the server.
//
//   node accounts.cjs <input.json> [folder for pictures]

const fs = require('fs');
const path = require('path');
const assert = require('assert');

function playwright() {
  try {
    return require('playwright');
  } catch {
    const root = require('child_process').execSync('npm root -g').toString().trim();
    return require(path.join(root, 'playwright'));
  }
}

const { address, first } = JSON.parse(fs.readFileSync(process.argv[2]));
const shots = process.argv[3];

(async () => {
  const browser = await playwright().chromium.launch();
  const wrong = [];
  const fresh = async (more = {}) => {
    const c = await browser.newContext({ viewport: { width: 1180, height: 860 }, deviceScaleFactor: shots ? 2 : 1, colorScheme: 'light', timezoneId: 'UTC', ...more });
    const p = await c.newPage();
    p.setDefaultTimeout(10000);
    p.on('pageerror', (e) => wrong.push(String(e)));
    p.on('console', (m) => { if (m.type() === 'error' && !/status of 4/.test(m.text())) wrong.push(m.text()); });
    return p;
  };
  const shot = async (p, name, full) => { if (shots) await p.screenshot({ path: path.join(shots, name + '.png'), fullPage: !!full }); };
  const said = (p, text) => p.waitForSelector(`#said:has-text("${text}")`);
  const did = (what) => console.log('  ' + what);

  // the first one, with what the server said when it started
  let olga = await fresh();
  await olga.goto(first);
  await olga.waitForSelector('h1:text-is("Welcome")');
  await olga.getByLabel('What others see you as').fill('Olga');
  await olga.getByLabel('Password', { exact: true }).fill('olga@example.com');
  await olga.getByLabel('The same password again').fill('olga@example.co');
  await olga.click('button:text-is("Make my account")');
  await said(olga, 'aren’t the same');
  await olga.getByLabel('The same password again').fill('olga@example.com');
  await olga.click('button:text-is("Make my account")');
  await said(olga, 'too close to your name');
  await olga.getByLabel('Password', { exact: true }).fill('four words are fine');
  await olga.getByLabel('The same password again').fill('four words are fine');
  await shot(olga, '481-the-first-account');
  await olga.click('button:text-is("Make my account")');
  await olga.waitForSelector('nav a:text-is("Olga")');
  assert.equal(new URL(olga.url()).pathname, '/');
  did('the first one chooses a password, and is in');

  // somebody new
  await olga.click('nav a:text-is("This server")');
  await olga.click('button:text-is("Make one…")');
  await olga.getByLabel('Mail address').fill('ann@example.com');
  await olga.getByLabel('Name').fill('Ann Miller');
  await olga.click('dialog button:text-is("Make it")');
  await olga.waitForSelector('dialog h2:text-is("Ann Miller has an account")');
  const link = await olga.getByLabel('Address', { exact: true }).inputValue();
  await shot(olga, '482-an-account-is-made');
  await olga.click('dialog button:text-is("Done")');
  await olga.waitForSelector('text=No password yet');
  const ann = await fresh({ viewport: { width: 390, height: 800 } });
  await ann.goto(link);
  await ann.getByLabel('Password', { exact: true }).fill('tea and three biscuits');
  await ann.getByLabel('The same password again').fill('tea and three biscuits');
  await ann.click('button:text-is("Make my account")');
  await ann.waitForSelector('nav a:text-is("Ann Miller")');
  assert(await ann.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'it fits a phone');
  did('somebody new, on a phone');

  // signing in, with a mistake first
  await ann.click('button:text-is("Sign out")');
  await ann.waitForSelector('button:text-is("Sign in")');
  await ann.setViewportSize({ width: 1180, height: 860 });
  await ann.getByLabel('Mail address').fill('ann@example.com');
  await ann.getByLabel('Password').fill('tea and two biscuits');
  await ann.keyboard.press('Enter');
  await said(ann, 'The address or the password isn’t right'.replace('’', "'"));
  await shot(ann, '483-sign-in-with-a-password');
  await ann.getByLabel('Password').fill('tea and three biscuits');
  await ann.keyboard.press('Enter');
  await ann.waitForSelector('nav a:text-is("Ann Miller")');
  did('signing in again');

  // another password, on her own page
  await ann.click('nav a:text-is("Ann Miller")');
  await ann.getByLabel('The one you have now').fill('tea and three biscuits');
  await ann.getByLabel('The new one').fill('tea and four biscuits');
  await shot(ann, '484-another-password', true);
  await ann.click('button:text-is("Change it")');
  await said(ann, 'Changed');
  did('she changes it');

  // an invitation from whoever runs it, for somebody who has none yet
  await olga.goto(address);
  await olga.waitForSelector('nav a:text-is("Olga")');
  const [o, invited] = await olga.evaluate(async () => {
    const call = async (path, body) => (await fetch('/api' + path, { method: 'POST', headers: { 'X-Excalipanel': '1', 'Content-Type': 'application/json' }, body: JSON.stringify(body) })).json();
    const o = (await call('/organizations', { name: 'Home' })).id;
    return [o, (await call(`/organizations/${o}/invitations`, { emails: ['ben@example.com'], role: 'editor', everywhere: 'edit' }))[0].address];
  });
  const ben = await fresh();
  await ben.goto(invited);
  await ben.waitForSelector('h2:text-is("New here?")');
  await ben.getByLabel('What others see you as').fill('Ben');
  await ben.getByLabel('Password', { exact: true }).last().fill('green grass grows slowly');
  await ben.getByLabel('The same password again').fill('green grass grows slowly');
  await shot(ben, '485-invited-and-new', true);
  await ben.click('button:text-is("Make my account")');
  await ben.click('button:has-text("Accept")');
  await ben.waitForSelector(`a[href^="/o/${o}"], h1:has-text("Home")`);
  did('an invitation makes an account, and is accepted');

  // turned off
  await olga.click('nav a:text-is("This server")');
  await olga.waitForSelector('text=ann@example.com');
  await shot(olga, '486-accounts');
  await olga.getByLabel('Turn off Ann Miller').click();
  await olga.click('dialog button:text-is("Turn it off")');
  await said(olga, 'doesn’t get in any more');
  await ann.reload();
  await ann.waitForSelector('button:text-is("Sign in")');
  did('turned off, she’s out');

  const dark = await fresh({ colorScheme: 'dark' });
  await dark.goto(address);
  await dark.waitForSelector('button:text-is("Sign in")');
  await dark.waitForTimeout(200);
  await browser.close();
  assert.deepEqual(wrong, []);
})().catch((e) => { console.error(e); process.exit(1); });
