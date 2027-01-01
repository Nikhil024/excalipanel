// A click in a link lights up what goes through something, and a light runs along it. Run by `browser.rs`, which starts the server.
//
//   node through.cjs <address of the link> <folder for the moments of a moving picture> [folder for pictures]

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

const [address, moments, shots] = process.argv.slice(2);

(async () => {
  const browser = await playwright().chromium.launch();
  const wrong = [];
  const open = async (more) => {
    const c = await browser.newContext({ viewport: { width: 1280, height: 800 }, ...more });
    const p = await c.newPage();
    p.setDefaultTimeout(10000);
    p.on('pageerror', (e) => wrong.push(String(e)));
    p.on('console', (m) => m.type() === 'error' && wrong.push(m.text()));
    await p.goto(address);
    await p.waitForSelector('#stage .base > g', { state: 'attached' });
    return p;
  };
  const shot = async (p, name) => { if (shots) await p.screenshot({ path: path.join(shots, name + '.png') }); };
  const thing = (p, name) => p.locator(`#stage .nodes [data-hit][aria-label^="${name},"]`);
  const line = (p, name) => p.locator(`#stage .wires [data-hit][aria-label^="${name},"] .reach-name`).first();
  const count = (p, what) => p.locator('#stage ' + what).count();
  // where the light is: whether it's on something that comes to what was clicked, and where
  const light = (p) => p.evaluate(() => [...document.querySelectorAll('#stage .light')].map((l) => ({ comes: l.classList.contains('comes'), at: l.querySelector('.head-light').getAttribute('transform') })));

  const p = await open({ colorScheme: 'light' });
  assert.equal(await count(p, '.steps-back'), 0);
  await thing(p, 'Storefront').click();
  await p.locator('#stage .base.steps-back').waitFor({ state: 'attached' });
  const all = await count(p, '.shine.through');
  assert(all > 3, String(all));
  assert(await count(p, '.shine.through.comes') > 0);
  // it moves, first along what comes to it and then on
  await p.locator('#stage .light.comes').first().waitFor({ state: 'attached' });
  const a = (await light(p))[0].at;
  await p.waitForFunction((was) => document.querySelector('#stage .light .head-light')?.getAttribute('transform') !== was, a);
  await p.locator('#stage .light:not(.comes)').first().waitFor({ state: 'attached' });
  await p.waitForTimeout(380);
  await shot(p, '826-a-click-in-a-link');
  const side = p.locator('#side');
  assert.match(await side.textContent(), /Comes to it.*Goes on from it/s);
  assert.match(await side.textContent(), /Flows that tell of it.*Buy something/s);

  // only what's next to it, by the keyboard
  await side.getByRole('button', { name: 'What’s next to it' }).focus();
  await p.keyboard.press('Enter');
  const near = await count(p, '.shine.through');
  assert(near > 0 && near < all, `${near} of ${all}`);
  assert.equal(await side.getByRole('button', { name: 'What’s next to it' }).getAttribute('aria-pressed'), 'true');
  await side.getByRole('button', { name: 'All the way' }).click();
  assert.equal(await count(p, '.shine.through'), all);

  // a line, which has the light on itself too
  await line(p, 'Places orders').click();
  await side.getByRole('heading', { name: 'Places orders' }).waitFor();
  assert.equal(await count(p, '.shine.on.through'), 1);

  // while a flow is told it's about that
  await p.locator('#tools [data-keep=flows]').click();
  await p.locator('#side .item', { hasText: 'Buy something' }).click();
  await p.locator('#bar').waitFor();
  assert.equal(await count(p, '.through, .steps-back, .light'), 0);
  await p.keyboard.press('Escape');

  // Escape and a click beside it end it, and a picture in the dark keeps it
  await thing(p, 'Order service').click();
  assert(await count(p, '.through') > 0);
  await p.locator('#tools [data-keep=theme]').click();
  await p.waitForFunction(() => document.documentElement.dataset.theme === 'dark' && document.querySelector('#stage .light'));
  await p.waitForTimeout(1500);
  await shot(p, '827-a-click-in-a-link-in-the-dark');
  await p.keyboard.press('Escape');
  assert.equal(await count(p, '.through, .steps-back, .light, .far'), 0);

  // whoever wants less motion has it lit, and nothing runs
  const q = await open({ colorScheme: 'light', reducedMotion: 'reduce' });
  await thing(q, 'Storefront').click();
  await q.waitForTimeout(700);
  assert.equal(await count(q, '.shine.through'), all);
  assert.equal(await count(q, '.light, .flare'), 0);

  // on a phone, with a finger
  const r = await open({ ...playwright().devices['Pixel 7'], colorScheme: 'light' });
  await thing(r, 'Storefront').tap();
  await r.locator('#stage .light').first().waitFor({ state: 'attached' });
  await shot(r, '828-a-click-on-a-phone');

  if (shots) {
    const s = await open({ colorScheme: 'light', viewport: { width: 1100, height: 720 } });
    const from = Date.now();
    await s.waitForTimeout(200);
    await thing(s, 'Storefront').click();
    for (let i = 0; Date.now() - from < 6500; i++) {
      const at = Date.now() - from;
      await s.screenshot({ path: path.join(moments, `${String(at).padStart(6, '0')}.png`) });
      await s.waitForTimeout(Math.max(0, 100 - (Date.now() - from - at)));
    }
  }
  await browser.close();
  assert.deepEqual(wrong, []);
})().catch((e) => { console.error(e); process.exit(1); });
