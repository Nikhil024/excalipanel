// The pages about access, data, bills, a year and the server itself, in a browser. Run by `browser.rs`, which starts the server.
//
//   node server.cjs <input.json> [folder for pictures]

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

const { address, o, tokens, host } = JSON.parse(fs.readFileSync(process.argv[2]));
const shots = process.argv[3];

(async () => {
  // the name of the organization leads here, as its DNS would have it
  const browser = await playwright().chromium.launch({ args: [`--host-resolver-rules=MAP ${host} 127.0.0.1`] });
  const wrong = [];
  const as = async (who, more = {}) => {
    const c = await browser.newContext({ viewport: { width: 1180, height: 860 }, deviceScaleFactor: shots ? 2 : 1, colorScheme: 'light', timezoneId: 'UTC', ...more });
    if (who) await c.addCookies([{ name: 'excalipanel-session', value: tokens[who], url: address }]);
    const p = await c.newPage();
    p.setDefaultTimeout(10000);
    p.on('pageerror', (e) => wrong.push(String(e)));
    p.on('console', (m) => { if (m.type() === 'error' && !/status of 4/.test(m.text())) wrong.push(m.text()); });
    return p;
  };
  const shot = async (p, name, full) => { if (shots) await p.screenshot({ path: path.join(shots, name + '.png'), fullPage: !!full }); };
  const tab = async (p, name) => { await p.click(`.tabs a:text-is("${name}")`); await p.waitForSelector(`.tabs a[aria-current]:text-is("${name}")`); };
  const said = (p, text) => p.waitForSelector(`#said:has-text("${text}")`);
  const did = (what) => console.log('  ' + what);

  // ------------------------------------------------------------------ a name, and from where
  let p = await as('Ann');
  await p.goto(`${address}/o/${o}`);
  await tab(p, 'Access');
  await p.getByLabel('Another name').fill(host);
  await p.click('button:text-is("Add")');
  await p.waitForSelector(`h3:has-text("${host}")`);
  await p.waitForSelector('text=Not proven yet');
  await p.waitForTimeout(400);
  await p.click('button:text-is("Look for it")');
  await said(p, `${host} is yours`);
  await p.getByLabel('Only from these addresses and networks').fill('198.51.100.0/24');
  await p.click('button:text-is("Save")');
  await said(p, 'keep yourself out');
  await p.getByLabel('Only from these addresses and networks').fill('127.0.0.0/8\n203.0.113.0/24');
  await p.getByLabel('Never from these', { exact: true }).fill('203.0.113.66');
  await p.click('button:text-is("Save")');
  await said(p, 'Saved');
  await shot(p, '472-access', true);
  did('a name is shown to be theirs, and nobody keeps themselves out');

  // signing in at that name, by way of the main address and back
  let q = await as();
  const there = `${new URL(address).protocol}//${host}:${new URL(address).port}`;
  await q.goto(`${there}/o/${o}`);
  await q.click('a:has-text("Sign in with")');
  await q.waitForSelector('.tabs');
  assert.equal(await q.evaluate(() => location.origin), there, 'they come back');
  assert.equal(await q.locator('h1').textContent(), 'Acme');
  await q.goto(there);
  await q.waitForSelector('h2:text-is("Your organizations")');
  assert.deepEqual(await q.locator('.card h3').allTextContents(), ['Acme'], 'the other one that they are in is not there');
  await shot(q, '476-at-a-name');
  await q.goto(`${there}/account`);
  await q.waitForSelector('h1');
  did('somebody signs in at the name, and sees only this organization');

  // ------------------------------------------------------------------------------- the data
  await tab(p, 'Data');
  await p.waitForSelector('text=At home, in a cupboard');
  assert((await p.textContent('main')).includes('Signing in'));
  await shot(p, '471-data', true);
  did('an admin sees where data is, and who else gets something');

  // --------------------------------------------------------------------------------- bills
  await tab(p, 'Bills');
  await p.waitForSelector('text=You’re trying it out until');
  await p.click('button:has-text("Say how you pay")');
  await p.click('dialog button:text-is("Use it")');
  await p.waitForSelector('button:has-text("Change how you pay")');
  await p.click('button:has-text("Choose a plan")');
  await p.locator('dialog').getByLabel('Editors').fill('3');
  await p.waitForSelector('dialog >> text=/€36.00 for 30 days/');
  await p.click('dialog button:text-is("Choose it")');
  await p.waitForSelector('h2:text-is("Small")');
  await p.click('button:has-text("Who else sees bills")');
  await p.locator('dialog').getByLabel('Cleo').selectOption('look');
  await p.click('dialog button:text-is("Save")');
  await p.waitForSelector('dialog', { state: 'detached' });
  await shot(p, '475-bills');
  let c = await as('Cleo');
  await c.goto(`${address}/o/${o}/bills`);
  await c.waitForSelector('h2:text-is("Invoices")');
  assert.equal(await c.locator('main button:has-text("plan")').count(), 0, 'there is nothing to press');
  assert.equal(await c.locator('.tabs a:text-is("Audit log")').count(), 0);
  let b = await as('Ben');
  await b.goto(`${address}/o/${o}`);
  await b.waitForSelector('.tabs');
  assert.equal(await b.locator('.tabs a:text-is("Bills")').count(), 0, 'others are not even told');
  did('a plan is chosen, and somebody who only looks sees its bills');

  // -------------------------------------------------------------------------------- a year
  await tab(p, 'Settings');
  await p.getByLabel('People can look back at their year').check();
  await said(p, 'Saved');
  await b.goto(`${address}/account`);
  await b.getByLabel('Let me look back at my year').check();
  await said(b, 'Saved');
  await b.goto(`${address}/o/${o}`);
  await tab(b, 'Your year');
  await b.waitForSelector('text=/of these changes (was|were) yours/');
  await shot(b, '477-a-year');
  assert.equal(await p.locator('.tabs a:text-is("Your year")').count(), 0, 'Ann did not ask for it');
  did('Ben looks back at his year');

  // ---------------------------------------------------------------------------- the server
  let s = await as('Olga');
  await s.goto(`${address}/operations`);
  await s.click('button:has-text("Announce an update")');
  await s.locator('dialog').getByLabel('Version').fill('1.8.0');
  await s.locator('dialog').getByLabel('What changes, for everybody').fill('Searching is faster.\nNothing else is different.');
  await s.click('dialog button:text-is("Announce it")');
  await s.waitForSelector('h3:has-text("1.8.0, on")');
  await s.click('button:has-text("Try the last backup out now")');
  await said(s, 'All of it can be got back');
  await shot(s, '473-this-server', true);
  await c.goto(address);
  await c.waitForSelector('[role=note]:has-text("This server is updated on")');
  await shot(c, '474-an-update-is-planned');
  await s.click('button:has-text("Call it off")');
  await s.click('dialog button:text-is("Call it off")');
  await s.waitForSelector('text=None is planned');
  await p.goto(`${address}/operations`);
  await p.waitForSelector('text=There’s nothing here');
  did('an update is announced to everybody, and a backup is tried out');

  // ------------------------------------------------------------------------------ on a phone
  for (const [who, at] of [['Ann', `/o/${o}/access`], ['Ann', `/o/${o}/data`], ['Ann', `/o/${o}/bills`], ['Olga', '/operations']]) {
    const m = await as(who, { viewport: { width: 390, height: 800 }, colorScheme: 'dark' });
    await m.goto(address + at);
    await m.waitForSelector('main h2');
    const [w, all] = await m.evaluate(() => [innerWidth, document.documentElement.scrollWidth]);
    const widest = await m.evaluate(() => [...document.querySelectorAll('main *, header *')].filter((e) => e.getBoundingClientRect().right > innerWidth + 1).map((e) => e.outerHTML.slice(0, 90)).slice(0, 4));
    assert(all <= w, `${at} is ${all} wide on a phone: ${widest.join(' | ')}`);
    await m.context().close();
  }
  did('all of it fits on a phone');
  assert.deepEqual(wrong, []);
  await browser.close();
})().catch((e) => { console.error(e); process.exit(1); });
