// A webhook for a channel on the page Programs, and dashboards in links. Run by `world_in_the_app.rs`, which starts the server.
//
//   node outside.cjs <input.json> [folder for pictures]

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

const input = JSON.parse(fs.readFileSync(process.argv[2]));
const shots = process.argv[3];

(async () => {
  const browser = await playwright().chromium.launch();
  const wrong = [];
  const fresh = async (cookie) => {
    const c = await browser.newContext({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: 1, reducedMotion: 'reduce', colorScheme: 'light' });
    if (cookie) await c.addCookies([{ name: 'excalipanel-session', value: cookie, url: input.address }]);
    const p = await c.newPage();
    p.setDefaultTimeout(10000);
    p.on('pageerror', (e) => wrong.push(String(e)));
    p.on('console', (m) => { if (m.type() === 'error' && !/status of 4\d\d/.test(m.text())) wrong.push(m.text()); });
    p.on('dialog', (d) => { wrong.push('a dialog: ' + d.message()); d.dismiss(); });
    return p;
  };
  const shot = async (name, what) => { if (shots) await what.screenshot({ path: path.join(shots, name + '.png') }); };
  const button = (name, inside) => inside.getByRole('button', { name, exact: true });

  // a webhook for a channel
  const a = await fresh(input.token);
  const dialog = a.locator('dialog[open]');
  const hooks = a.locator('section[aria-label="Webhooks"]');
  await a.goto(`${input.address}/o/${input.organization}/programs`);
  await a.setViewportSize({ width: 1280, height: 1200 });
  await button('New webhook…', hooks).click();
  await dialog.getByLabel('What it’s for').fill('What changed');
  await dialog.getByLabel('Who it’s for').selectOption('slack');
  await dialog.getByText('hooks.slack.com/services/').waitFor();
  await dialog.getByLabel('Decisions').check();
  await dialog.getByLabel('Broken rules').check();
  await dialog.getByLabel('Where it’s sent').fill('https://example.com/services/x');
  await button('Make it', dialog).click();
  await a.locator('#said p').first().waitFor();
  assert.match(await a.locator('#said').textContent(), /hooks\.slack\.com/);
  await dialog.getByLabel('Where it’s sent').fill(input.hook);
  await a.locator('#said p').waitFor({ state: 'detached' });
  await shot('925-a-webhook-for-a-channel', dialog);
  await button('Make it', dialog).click();
  await dialog.waitFor({ state: 'detached' });
  const row = hooks.locator('li', { hasText: 'What changed' });
  await row.waitFor();
  assert(!(await a.content()).includes('s3cret'), 'the address is a secret');
  await button('Send a test to What changed', hooks).click();
  await a.getByText('The test arrived at What changed').waitFor();
  await shot('926-webhooks', hooks);
  await button('Change What changed', hooks).click();
  assert.equal(await dialog.getByLabel('Where it’s sent').inputValue(), '');
  await button('Cancel', dialog).click();
  await a.emulateMedia({ colorScheme: 'dark' });
  await a.setViewportSize({ width: 390, height: 800 });
  assert((await a.evaluate(() => document.documentElement.scrollWidth - innerWidth)) <= 0);

  // dashboards in a link to everything
  const p = await fresh();
  await p.goto(input.whole);
  await p.waitForSelector('#stage .base > g', { state: 'attached' });
  await p.getByRole('button', { name: 'Dashboards' }).click();
  const board = p.locator('dialog.dashboards');
  await board.getByText('Objects', { exact: true }).first().waitFor();
  const text = await board.textContent();
  assert(!/Broken rules|Ready of|How often|Runs otherwise/.test(text), text);
  assert.equal(await board.locator('script, iframe, img[src^="http"]').count(), 0);
  await shot('920-in-a-link', p);
  await board.getByRole('button', { name: 'Close' }).click();
  await p.getByRole('button', { name: 'Dark' }).click();
  await p.getByRole('button', { name: 'Dashboards' }).click();
  await board.getByText('Objects', { exact: true }).first().waitFor();
  await shot('920-in-a-link-dark', p);
  await p.setViewportSize({ width: 390, height: 800 });
  assert((await p.evaluate(() => document.documentElement.scrollWidth - innerWidth)) <= 0);
  await shot('922-in-a-link-on-a-phone', p);

  // a diagram by itself can't have any
  const n = await fresh();
  await n.goto(input.part);
  await n.waitForSelector('#stage .base > g', { state: 'attached' });
  assert.equal(await n.getByRole('button', { name: 'Dashboards' }).count(), 0);

  await browser.close();
  assert.equal(wrong.join('\n'), '');
  console.log('outside: all as it should be');
})().catch((e) => { console.error(e); process.exit(1); });
