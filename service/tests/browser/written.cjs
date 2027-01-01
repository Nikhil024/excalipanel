// Contracts, channels and documents in a link, as somebody without an account looks at them. Run by `browser.rs`.
//
//   node written.cjs <address of a link with files> <the same without files> [folder for pictures]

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

const [, , whole, bare, shots] = process.argv;

(async () => {
  const browser = await playwright().chromium.launch();
  const wrong = [];
  const fresh = async (more = {}) => {
    const c = await browser.newContext({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1, reducedMotion: 'reduce', colorScheme: 'light', acceptDownloads: true, ...more });
    const p = await c.newPage();
    p.setDefaultTimeout(10000);
    p.on('pageerror', (e) => wrong.push(String(e)));
    p.on('console', (m) => { if (m.type() === 'error') wrong.push(m.text()); });
    p.on('dialog', (d) => { wrong.push('a dialog: ' + d.message()); d.dismiss(); });
    return p;
  };
  const shot = async (p, name) => { if (shots) await p.screenshot({ path: path.join(shots, name + '.png') }); };
  const side = (p) => p.locator('#side');

  const p = await fresh();
  const files = [];
  p.on('request', (r) => { if (r.url().includes('/files/')) files.push(r.url()); });
  await p.goto(whole);
  await p.waitForSelector('#stage .base > g', { state: 'attached' });
  await p.getByRole('button', { name: 'Documents' }).click();
  assert.deepEqual(await side(p).locator('h3').allTextContents(), ['Documents', 'Contracts', 'Channels']);
  await side(p).locator('.item', { hasText: 'How an order is packed' }).click();
  // the picture is in the text, and comes from this page alone
  await p.waitForFunction(() => document.querySelector('img.attached')?.naturalWidth > 100);
  assert.equal(await side(p).locator('script').count(), 0);
  await shot(p, '750-in-a-link');
  // it's asked for once, however often the page around it is made anew
  for (const name of ['Dark', 'Light']) {
    await p.getByRole('button', { name }).click();
    await p.waitForFunction(() => document.querySelector('img.attached')?.naturalWidth > 100);
  }
  assert.equal(files.length, 1);
  const [d] = await Promise.all([p.waitForEvent('download'), side(p).getByRole('button', { name: 'shelves.csv' }).first().click()]);
  assert.equal(d.suggestedFilename(), 'shelves.csv');
  assert(fs.readFileSync(await d.path(), 'utf8').startsWith('Aisle,Goods'));
  // a name leads there
  await side(p).getByRole('link', { name: 'Paid orders' }).first().click();
  assert.equal(await side(p).locator('h2').textContent(), 'Paid orders');
  assert((await side(p).textContent()).includes('paidAt'));
  // where one is behind the #, so it can be passed on, and going there again leads to it
  await p.waitForFunction(() => location.hash.includes('r=channel:'));
  const there = await fresh();
  await there.goto(p.url());
  await there.waitForFunction(() => document.querySelector('#side h2')?.textContent === 'Paid orders');
  await side(p).getByRole('button', { name: 'All of them' }).click();
  await side(p).locator('.item', { hasText: /^OrdersOpenAPI/ }).click();
  await side(p).locator('details summary', { hasText: 'POST' }).first().click();
  assert((await side(p).textContent()).includes('phone'));
  await p.getByRole('button', { name: 'Dark' }).click();
  await p.waitForFunction(() => document.documentElement.dataset.theme === 'dark');
  await p.waitForTimeout(700);
  assert.equal(await side(p).locator('details[open]').count(), 1, 'what was opened stays open');
  await side(p).locator('details[open]').scrollIntoViewIfNeeded();
  await shot(p, '751-a-contract-in-a-link');
  // with the keyboard alone, and at an object
  await p.getByRole('button', { name: 'Light' }).click();
  await p.keyboard.press('/');
  await p.keyboard.type('label doesn');
  await p.locator('#list button').first().press('Enter');
  assert.equal(await side(p).locator('h2').textContent(), 'When a label doesn\'t print');
  await side(p).getByRole('button', { name: 'Label printer' }).first().click();
  await p.waitForFunction(() => document.querySelector('#side h2')?.textContent === 'Label printer');
  assert((await side(p).textContent()).includes('Written next to it'));
  await p.keyboard.press('Escape');

  // on a phone
  const m = await fresh({ viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true });
  await m.goto(whole);
  await m.waitForSelector('#stage .base > g', { state: 'attached' });
  await m.getByRole('button', { name: 'Documents' }).click();
  await side(m).locator('.item', { hasText: 'How an order is packed' }).click();
  await m.waitForFunction(() => document.querySelector('img.attached')?.naturalWidth > 100);
  assert(await m.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'nothing is wider than the phone');
  await shot(m, '752-a-document-on-a-phone');

  // without files there's only what the links to them were called
  const q = await fresh();
  await q.goto(bare);
  await q.waitForSelector('#stage .base > g', { state: 'attached' });
  await q.getByRole('button', { name: 'Documents' }).click();
  await side(q).locator('.item', { hasText: 'How an order is packed' }).click();
  await q.waitForFunction(() => document.querySelector('#side h2')?.textContent === 'How an order is packed');
  assert.equal(await side(q).locator('img').count(), 0);
  assert((await side(q).textContent()).includes('How long each one is') && !(await side(q).textContent()).includes('shelves.csv'));

  await browser.close();
  assert.deepEqual(wrong, []);
})().catch((e) => { console.error(e); process.exit(1); });
