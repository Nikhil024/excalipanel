// What somebody does with links in a browser, and what has to come of it. Run by `browser.rs`, which starts the server.
//
//   node look.cjs <input.json> [folder for pictures]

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
const { links } = input;
const api = (method, url, body) => fetch(url, { method, headers: { authorization: 'Bearer ' + input.token, 'content-type': 'application/json' }, body: body && JSON.stringify(body) }).then((r) => assert(r.ok, `${method} ${url}: ${r.status}`));

(async () => {
  const browser = await playwright().chromium.launch();
  const wrong = [];
  const fresh = async (more = {}) => {
    const c = await browser.newContext({ viewport: { width: 1280, height: 800 }, deviceScaleFactor: shots ? 2 : 1, reducedMotion: 'reduce', colorScheme: 'light', ...more });
    const p = await c.newPage();
    p.setDefaultTimeout(10000);
    p.on('pageerror', (e) => wrong.push(String(e)));
    p.on('console', (m) => { if (m.type() === 'error' && !/status of (401|404|410|429)/.test(m.text()) && !p.quiet) wrong.push(m.text()); });
    p.asked = [];
    p.on('request', (r) => p.asked.push(r.url()));
    return p;
  };
  const shot = async (p, name) => { if (shots) await p.screenshot({ path: path.join(shots, name + '.png') }); };
  const shown = (p) => p.waitForSelector('#stage .base > g', { state: 'attached' });
  const view = (p) => p.evaluate(() => document.querySelector('.paper').getAttribute('viewBox').split(' ').map(Number));
  const step = (p) => p.textContent('#bar .told small');
  const node = (p, name) => p.locator(`#stage [data-hit][aria-label^="${name}"]`).first();
  const done = [];
  const did = (what) => { done.push(what); console.log('  ' + what); };

  // ------------------------------------------------------------- looking around
  let p = await fresh();
  await p.goto(links.landscape.address);
  await shown(p);
  assert.equal(await p.title(), 'Checkout example');
  await shot(p, '300-a-link');
  let was = await view(p);
  await p.mouse.move(640, 640);
  await p.mouse.wheel(0, 120);
  let now = await view(p);
  assert(now[1] > was[1] && now[2] === was[2], 'the wheel moves it');
  await p.keyboard.down('Control');
  await p.mouse.wheel(0, -240);
  await p.keyboard.up('Control');
  assert((await view(p))[2] < was[2] * 0.7, 'with Ctrl it zooms');
  was = await view(p);
  await p.mouse.move(700, 660);
  await p.mouse.down();
  await p.mouse.move(600, 600, { steps: 5 });
  await p.mouse.up();
  now = await view(p);
  assert(now[0] > was[0] && now[1] > was[1], 'it can be dragged');
  await p.getByRole('button', { name: 'All of it' }).click();
  did('panned and zoomed');

  await node(p, 'Shop,').click();
  await p.waitForSelector('#side h2:has-text("Shop")');
  assert((await p.textContent('#side')).includes('takes orders and has them paid'));
  await shot(p, '301-an-object');
  await p.getByRole('button', { name: 'All of it' }).click();
  await node(p, 'Authorizes payment').click();
  await p.waitForSelector('#side h2:has-text("Authorizes payment")');
  assert((await p.textContent('#side')).includes('Shop to Bank'));
  await node(p, 'Shop,').dblclick();
  await p.waitForSelector('#way strong:has-text("Inside the shop")');
  await p.getByRole('button', { name: 'Back', exact: true }).click();
  await p.waitForSelector('#way strong:has-text("Business")');
  await p.goForward();
  await p.waitForSelector('#way strong:has-text("Inside the shop")');
  did('looked into an object, went in, back and forward');

  await p.keyboard.press('/');
  await p.keyboard.type('orders');
  assert.equal(await p.locator('#list li').count(), 7);
  await p.locator('#list button:has-text("Orders DB")').click();
  await p.waitForSelector('#side h2:has-text("Orders DB")');
  await p.fill('#search', '');
  did('searched');

  await p.getByRole('button', { name: 'Filters' }).click();
  await p.getByRole('button', { name: 'Focus Personal data' }).click();
  await p.getByRole('button', { name: 'Hide Payments' }).click();
  assert.equal(await p.locator('.base .gone[data-r="box"]').count(), 2);
  assert(await p.locator('.base .dim[data-r="box"]').count() > 0);
  // a line through something that's hidden goes with what it leads to
  await shot(p, '302-filters');
  const there = p.url();
  await p.getByRole('button', { name: 'Clear all' }).click();
  did('filtered');

  // ------------------------------------------------------- the view in the address
  let q = await fresh();
  await q.goto(there);
  await shown(q);
  assert.equal(await q.locator('.base .gone[data-r="box"]').count(), 2, 'the filters came along');
  assert.equal(await q.textContent('#way strong'), 'Inside the shop');
  const [a, b] = [new URLSearchParams(new URL(there).hash.slice(1)).get('v'), new URLSearchParams(new URL(q.url()).hash.slice(1)).get('v')];
  assert.equal(a, b, 'and the camera');
  await q.close();
  did('passed a view on');

  // ------------------------------------------------------------------- flows
  p = await fresh();
  await p.goto(links.flow.address);
  await shown(p);
  assert.equal(await step(p), 'Place an order · 4a.1 · Message', 'it begins at the step in the address');
  await shot(p, '303-a-flow-at-a-step');
  await p.keyboard.press('ArrowLeft');
  assert((await step(p)).includes('· 4 ·'), await step(p));
  await shot(p, '304-a-choice');
  await p.locator('#bar .choice:has-text("Sold out")').click();
  assert((await step(p)).includes('4b.1 · Response'));
  assert.equal(await p.locator('.shine.lit.backward').count(), 1, 'an answer goes back');
  await p.keyboard.press('ArrowRight');
  assert((await step(p)).includes('Conclusion'));
  await p.keyboard.press('Escape');
  assert(await p.locator('#bar').isHidden());
  await p.getByRole('button', { name: 'Flows', exact: true }).click();
  await p.locator('#side button:has-text("After an order")').click();
  await p.keyboard.press('ArrowRight');
  await shot(p, '305-parallel-paths');
  await p.locator('#bar .choice:has-text("The mail")').click();
  assert((await step(p)).includes('2b.1'));
  await p.keyboard.press('ArrowRight');
  assert((await step(p)).includes('2a.1'), 'the other path comes too');
  await p.getByRole('button', { name: 'Go on after these paths' }).click();
  await p.getByRole('button', { name: 'Follow it' }).click();
  assert((await step(p)).startsWith('Place an order · 1'));
  await p.getByRole('button', { name: 'Return to “After an order”' }).click();
  assert((await step(p)).startsWith('After an order · 4'));
  // a click on a number goes to that step
  await p.locator('.badge[aria-label="Show step 1"]').click();
  assert((await step(p)).includes('· 1 ·'));
  did('played flows with choices, parallel paths and another flow');

  // ------------------------------------------------------------ with the keyboard
  p = await fresh();
  await p.goto(links.landscape.address);
  await shown(p);
  await p.focus('#stage');
  was = await view(p);
  await p.keyboard.press('ArrowRight');
  assert((await view(p))[0] > was[0]);
  await p.keyboard.press('+');
  assert((await view(p))[2] < was[2]);
  await p.keyboard.press('0');
  const seen = [];
  for (let i = 0; i < 12; i++) {
    await p.keyboard.press('Tab');
    seen.push(await p.evaluate(() => document.activeElement.getAttribute('aria-label')));
    if (seen[i] === 'Shop, System') break;
  }
  assert(seen.includes('Shop, System'), seen.join('; '));
  await shot(p, '306-with-the-keyboard');
  await p.keyboard.press('Enter');
  await p.waitForSelector('#side h2:has-text("Shop")');
  assert.equal(await p.evaluate(() => document.activeElement.textContent), 'Shop', 'what it opened has the focus');
  await p.keyboard.press('Tab');
  await p.keyboard.press('Escape');
  assert(await p.locator('#side').isHidden());
  did('did it with the keyboard');

  // --------------------------------------------------------------- in the dark
  p = await fresh({ colorScheme: 'dark' });
  await p.goto(links.flow.address);
  await shown(p);
  await shot(p, '307-in-the-dark');
  assert.equal(await p.evaluate(() => document.documentElement.dataset.theme), 'dark');
  await p.getByRole('button', { name: 'Light' }).click();
  await p.waitForFunction(() => document.getElementById('stage').style.background === 'rgb(255, 255, 255)');
  did('looked at it in the dark');

  // ------------------------------------------------------------------ on a phone
  const phone = { viewport: { width: 390, height: 780 }, hasTouch: true, isMobile: true };
  p = await fresh(phone);
  await p.goto(links.landscape.address);
  await shown(p);
  await shot(p, '308-on-a-phone');
  await node(p, 'Shop,').tap();
  await p.waitForSelector('#side h2:has-text("Shop")');
  await shot(p, '309-an-object-on-a-phone');
  await p.getByRole('button', { name: 'Close' }).tap();
  await p.getByRole('button', { name: 'Show what’s in it' }).tap();
  await shot(p, '310-the-tree-on-a-phone');
  p = await fresh(phone);
  await p.goto(links.flow.address);
  await shown(p);
  await shot(p, '311-a-flow-on-a-phone');
  assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'nothing sticks out');
  const c = await p.context().newCDPSession(p);
  was = await view(p);
  const touch = (type, l) => c.send('Input.dispatchTouchEvent', { type, touchPoints: l.map(([x, y], id) => ({ x, y, id })) });
  await touch('touchStart', [[150, 300], [250, 300]]);
  for (let i = 1; i <= 5; i++) await touch('touchMove', [[150 - 15 * i, 300], [250 + 15 * i, 300]]);
  await touch('touchEnd', []);
  assert((await view(p))[2] < was[2] * 0.6, 'two fingers zoom');
  did('looked at it on a phone');

  // ------------------------------------------------------- one diagram, one object
  p = await fresh();
  await p.goto(links.diagram.address);
  await shown(p);
  assert.equal(await p.locator('#left button').count(), 0, 'there’s no tree');
  assert.equal(await p.locator('.into').count(), 0, 'and no way in');
  await node(p, 'Shop,').click();
  await shot(p, '312-only-a-diagram');
  assert(!(await p.content()).includes('Checkout'));
  p = await fresh();
  await p.goto(links.object.address);
  await shown(p);
  await p.waitForSelector('#side h2:has-text("Orders API")');
  await shot(p, '313-only-an-object');
  did('looked at a diagram and an object by themselves');

  // ------------------------------------------------------- versions and proposals
  p = await fresh();
  await p.goto(links.version.address);
  await shown(p);
  assert(/^Version “Before the move”, kept on \d+ \w+ \d{4}$/.test(await p.textContent('#label')));
  await shot(p, '314-a-version');
  const version = p;
  p = await fresh();
  await p.goto(links.draft.address);
  await shown(p);
  assert.equal(await p.textContent('#label'), 'Proposal “Pay by invoice”, not how things are');
  await shot(p, '315-a-proposal');
  did('saw what it’s a version or a proposal of');

  // -------------------------------------------------------------------- live
  p = await fresh();
  await p.goto(links.closed.address);
  await shown(p);
  await node(p, 'Bank,').click();
  const camera = await view(p);
  await api('POST', `${input.api}/requests`, { id: 'rename-1', base: (await (await fetch(`${input.api}/project`, { headers: { authorization: 'Bearer ' + input.token } })).json()).seq, deed: { do: 'change', label: 'Rename', commands: [{ op: 'patch', kind: 'object', id: 'bank', fields: { name: 'Another bank' } }] } });
  await p.waitForSelector('#side h2:has-text("Another bank")');
  await node(p, 'Another bank,').waitFor({ state: 'attached' });
  assert.deepEqual(await view(p), camera, 'the same is in view');
  assert.equal(await node(version, 'Bank,').count(), 1, 'a version stays');
  await api('DELETE', `${input.api}/links/${links.closed.link.id}`);
  await p.waitForSelector('h1:has-text("Nothing to see here")');
  await shot(p, '316-revoked');
  assert(!/bank|shop/i.test(await p.evaluate(() => document.title + document.body.innerHTML)), 'nothing is left in the page');
  did('followed a change, and lost it when it was revoked');

  // ---------------------------------------------------------------- a password
  p = await fresh();
  await p.goto(links.password.address);
  await p.waitForSelector('input[type=password]');
  assert(!/shop|order|checkout/i.test(await p.content()));
  await shot(p, '317-a-password');
  await p.fill('input[type=password]', 'wrong horse');
  await p.keyboard.press('Enter');
  await p.waitForSelector('[role=alert]:has-text("That isn’t the password."), [role=alert]:has-text("That isn\'t the password.")');
  await p.fill('input[type=password]', 'correct horse');
  await p.keyboard.press('Enter');
  await shown(p);
  assert(p.asked.every((u) => !u.includes('horse')) && !p.url().includes('horse'), 'it’s in no address');
  assert.equal((await p.context().cookies()).length, 0, 'and there’s no cookie');
  await p.reload();
  await shown(p);
  await api('PATCH', `${input.api}/links/${links.password.link.id}`, { password: 'battery staple' });
  await p.waitForSelector('input[type=password]');
  assert(!/shop|order/i.test(await p.evaluate(() => document.title + document.body.innerHTML)), 'a new password takes it away');
  did('entered a password, until it was changed');

  // ---------------------------------------------------------------- in a page
  p = await fresh({ viewport: { width: 1000, height: 800 } });
  await p.goto(input.parent + '/flow');
  let f = p.frameLocator('iframe');
  await f.locator('.first svg path').first().waitFor();
  const before = p.asked.filter((u) => u.startsWith(input.address));
  assert(!before.some((u) => /\/model|\/events|viewer\.js|\/view\/[^/]*$/.test(u)), 'only a picture is loaded: ' + before.join(' '));
  await shot(p, '318-in-a-page');
  await f.getByRole('button', { name: /play it/ }).click();
  await f.locator('#bar .told').waitFor();
  assert((await f.locator('#bar .told small').textContent()).includes('4a.1'), 'it begins at the step too');
  await f.getByRole('button', { name: /^Next step/ }).click();
  assert((await f.locator('#bar .told small').textContent()).includes('4a.2'));
  await shot(p, '319-a-flow-in-a-page');
  await p.setViewportSize({ width: 420, height: 800 });
  assert(await p.frames()[1].evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await shot(p, '320-in-a-narrow-page');
  did('played a flow in another page');

  p = await fresh({ viewport: { width: 1000, height: 800 } });
  await p.goto(input.parent + '/password');
  f = p.frameLocator('iframe');
  await f.getByText('This diagram needs a password').waitFor();
  await f.getByRole('button', { name: 'Enter it here' }).click();
  await f.locator('input[type=password]').waitFor();
  assert.equal(await f.getByRole('link', { name: 'Open it in a tab instead' }).count(), 1);
  await shot(p, '321-a-password-in-a-page');
  await f.locator('input[type=password]').fill('battery staple');
  await f.getByRole('button', { name: 'Look at it' }).click();
  await f.locator('#stage .base > g').first().waitFor({ state: 'attached' });
  assert.equal((await p.context().cookies()).length, 0);
  const [tab] = await Promise.all([p.context().waitForEvent('page'), f.locator('a.tool').click()]);
  await tab.waitForSelector('input[type=password]');
  did('entered a password in another page, without a cookie, and opened it in a tab');

  p = await fresh();
  p.quiet = true;
  await p.goto(input.parent + '/refused');
  await p.waitForTimeout(500);
  const inside = p.frames()[1];
  assert(!inside || !(await inside.content().catch(() => '')).includes('cover'), 'the browser doesn’t show it');
  did('was refused in a page that isn’t allowed');

  // ------------------------------------------------------ what to pass on
  p = await fresh();
  await p.goto(links.flow.address);
  await shown(p);
  await p.getByRole('button', { name: 'Share' }).click();
  await p.selectOption('#side select', 'medium');
  const code = await p.inputValue('#side textarea');
  assert(/^<iframe src="http[^"]*\/embed\/[^"]*#d=[^"]*" /.test(code) && code.includes('width="640" height="420"') && !code.includes('/view/'), code);
  await shot(p, '322-to-pass-on');
  did('copied the code for a page');

  // ----------------------------------------------- the same layout as in the app
  for (const dark of [false, true]) {
    const model = await (await fetch(links.landscape.address + '/model')).json();
    const d = model.diagrams.find((x) => x.name === 'Inside the shop');
    const svg = await (await fetch(`${links.landscape.address}/diagrams/${d.id}${dark ? '?dark' : ''}`)).text();
    const own = fs.readFileSync(path.join(input.own, dark ? 'dark.png' : 'light.png')).toString('base64');
    const x = await browser.newPage();
    const [far, sizes] = await x.evaluate(async ([s, o]) => {
      const load = (src) => new Promise((yes, no) => { const i = new Image(); i.onload = () => yes(i); i.onerror = no; i.src = src; });
      const app = await load('data:image/png;base64,' + o);
      const web = await load('data:image/svg+xml;charset=utf-8,' + encodeURIComponent(s));
      const data = (i) => { const c = document.createElement('canvas'); [c.width, c.height] = [app.width, app.height]; const g = c.getContext('2d'); g.drawImage(i, 0, 0, app.width, app.height); return g.getImageData(0, 0, app.width, app.height).data; };
      const [m, n] = [data(app), data(web)];
      const [w, h] = [app.width, app.height];
      // two programs draw the edges of things differently, so a dot counts if there's none like it right beside it either
      const like = (i, x, y) => [-1, 0, 1].some((dx) => [-1, 0, 1].some((dy) => {
        const j = ((y + dy) * w + x + dx) * 4;
        return [0, 1, 2].every((k) => Math.abs(m[i + k] - n[j + k]) < 70);
      }));
      let n_ = 0;
      for (let y = 1; y < h - 1; y++) for (let x = 1; x < w - 1; x++) if (!like((y * w + x) * 4, x, y)) n_++;
      return [n_ / (m.length / 4), [app.width / app.height, web.width / web.height]];
    }, [svg, own]);
    assert(Math.abs(sizes[0] - sizes[1]) < 0.01 && far < 0.001, `${(far * 100).toFixed(2)} % of the picture differ`);
    did(`compared with the app’s own picture${dark ? ' in the dark' : ''}: ${(far * 100).toFixed(2)} % of the dots have nothing like them there`);
    await x.close();
  }

  assert.deepEqual(wrong, [], 'nothing went wrong in the pages');
  await browser.close();
  console.log(`${done.length} things done`);
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
