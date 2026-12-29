// What an admin does with webhooks on the page Programs. Run by `pages.rs`, which starts the server and sends what's to be sent.
//
//   node webhooks.cjs <input.json> [folder for pictures]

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
  const context = await browser.newContext({ viewport: { width: 1280, height: 900 }, deviceScaleFactor: shots ? 2 : 1, reducedMotion: 'reduce', colorScheme: 'light' });
  await context.addCookies([{ name: 'excalipanel-session', value: input.token, url: input.address }]);
  const p = await context.newPage();
  p.setDefaultTimeout(10000);
  p.on('pageerror', (e) => wrong.push(String(e)));
  p.on('console', (m) => { if (m.type() === 'error' && !/status of 4\d\d|Choose a landscape/.test(m.text())) wrong.push(m.text()); });
  const shot = async (name, what) => { if (shots) await (what || p).screenshot({ path: path.join(shots, name + '.png') }); };
  const section = (name) => p.locator(`section[aria-label="${name}"]`);
  const dialog = p.locator('dialog[open]');
  const button = (name, inside = p) => inside.getByRole('button', { name, exact: true });

  await p.goto(`${input.address}/o/${input.organization}/programs`);
  await section('Webhooks').waitFor();
  assert.equal(await section('Sent in the last 30 days').count(), 0);

  // a new one. What can't be is said in the dialog, and nothing that was filled in is lost
  await button('New webhook…').click();
  await dialog.getByLabel('What it’s for').fill('Service catalog');
  await dialog.getByLabel('Where it’s sent').fill('https://10.0.0.1/changes');
  await dialog.getByLabel('Flows').check();
  await dialog.getByLabel('In which landscapes').selectOption('some');
  await button('Make it', dialog).click();
  await p.getByText('Choose a landscape, or all of them.').waitFor();
  await dialog.getByLabel('Checkout example').check();
  await button('Make it', dialog).click();
  await p.getByText('isn’t an address').or(p.getByText('isn\'t an address')).waitFor();
  await dialog.getByLabel('Where it’s sent').fill(input.hook);
  await p.locator('#said p').waitFor({ state: 'detached' });
  await shot('407-a-new-webhook', dialog);
  await button('Make it', dialog).click();
  const secret = await dialog.getByLabel('The secret').inputValue();
  assert.match(secret, /^whsec_/);
  await button('I have it', dialog).click();
  const row = section('Webhooks').locator('li', { hasText: 'Service catalog' });
  assert.match(await row.textContent(), /Objects, Connections, Flows in Checkout example/);
  assert(!(await p.content()).includes(secret));

  // another one that nobody listens to any more
  const api = (method, to, body) => fetch(`${input.address}/api${to}`, { method, headers: { authorization: 'Bearer ' + input.token, 'content-type': 'application/json' }, body: JSON.stringify(body) }).then((r) => { assert(r.ok, `${method} ${to}: ${r.status}`); });
  await api('POST', `/organizations/${input.organization}/webhooks`, { name: 'Old wiki', url: 'https://wiki.example.com/hooks', events: ['object.deleted', 'object.created'] });

  // it's told of what's changed, and that's in the history
  fs.writeFileSync(input.go, 'go');
  const events = () => fetch(`${input.address}/api/organizations/${input.organization}/webhook-events`, { headers: { authorization: 'Bearer ' + input.token } }).then((r) => r.json());
  for (let n = 0; ; n++) {
    const all = (await events()).events;
    if (all.length === 5 && all.filter((e) => e.state === 'delivered' || e.why).length >= 4) break;
    assert(n < 80, JSON.stringify(all));
    await new Promise((r) => setTimeout(r, 100));
  }
  await p.reload();
  const history = section('Sent in the last 30 days');
  await history.locator('.mark', { hasText: 'Arrived' }).first().waitFor();
  assert.equal(await history.locator('tbody tr').count(), 5);
  assert.match(await section('Webhooks').locator('li', { hasText: 'Old wiki' }).textContent(), /Failing/);
  await shot('408-webhooks', section('Webhooks'));
  await shot('409-what-was-sent', history);
  await history.getByLabel('Webhook', { exact: true }).selectOption({ label: 'Old wiki' });
  await p.waitForFunction(() => document.querySelectorAll('section[aria-label^="Sent"] tbody tr').length === 1);
  await history.getByLabel('Webhook', { exact: true }).selectOption('');

  // once more by hand
  await history.getByRole('button', { name: /^Send object.changed of/ }).first().click();
  await p.getByText('It’s sent again, as the same event').waitFor();

  // off and on
  await button('Turn Service catalog off').click();
  await button('Turn off', dialog).click();
  await row.getByText('Off', { exact: true }).waitFor();
  await button('Turn Service catalog on').click();
  await button('Turn Service catalog off').waitFor();

  // small, dark, and gone
  await p.setViewportSize({ width: 390, height: 800 });
  await p.emulateMedia({ colorScheme: 'dark' });
  const wide = await p.evaluate(() => document.documentElement.scrollWidth - innerWidth);
  assert(wide <= 0, `${wide} too wide`);
  await shot('410-webhooks-on-a-phone');
  await button('Delete Service catalog').click();
  await button('Delete', dialog).click();
  await row.waitFor({ state: 'detached' });

  await browser.close();
  assert.equal(wrong.join('\n'), '');
  console.log('webhooks: all as it should be');
})().catch((e) => { console.error(e); process.exit(1); });
