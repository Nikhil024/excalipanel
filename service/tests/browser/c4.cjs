// A link to a landscape with everything of C4 in it, as somebody goes through it. Run by `browser.rs`, which starts the server.
//
//   node c4.cjs <address of the link> [folder for pictures]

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

const [address, shots] = process.argv.slice(2);

(async () => {
  const browser = await playwright().chromium.launch();
  const wrong = [];
  for (const colorScheme of ['light', 'dark']) {
    const c = await browser.newContext({ viewport: { width: 1280, height: 800 }, reducedMotion: 'reduce', colorScheme });
    const p = await c.newPage();
    p.setDefaultTimeout(10000);
    p.on('pageerror', (e) => wrong.push(String(e)));
    p.on('console', (m) => m.type() === 'error' && wrong.push(m.text()));
    const shot = async (name) => { if (shots) await p.screenshot({ path: path.join(shots, name + (colorScheme === 'dark' ? '-dark' : '') + '.png') }); };
    await p.goto(address);
    await p.waitForSelector('#stage .base > g', { state: 'attached' });
    // the diagram of the whole landscape is the first one, before the domains
    assert.equal(await p.locator('#tree .item').first().textContent(), 'Everything we have');
    await shot('638-a-link-with-a-landscape-diagram');
    const headings = await p.locator('#tree h2').allTextContents();
    assert(headings.indexOf('Live') > headings.indexOf('Selling') && headings.includes('Staging'), headings.join());
    // what runs where, and from an instance to the app, and back
    await p.fill('#search', 'store, live');
    await p.locator('#list .item', { hasText: 'The store, live' }).click();
    await p.fill('#search', '');
    await p.locator('#stage [data-hit][aria-label^="Storefront, Web app instance, 3 of it"]').click();
    const side = p.locator('#side');
    await side.getByText('An instance of').waitFor();
    await shot('639-a-link-with-a-deployment-diagram');
    await side.getByRole('button', { name: 'Storefront', exact: true }).click();
    await side.getByText('Runs on').waitFor();
    assert.match(await side.textContent(), /Live, Shop cluster ×3/);
    await c.close();
  }
  await browser.close();
  assert.deepEqual(wrong, []);
})().catch((e) => { console.error(e); process.exit(1); });
