// What somebody does first with a server at home, with a real browser: `node nas.cjs <address> <mail> <password> <what> [folder for pictures]`. Run by nas.sh.
const path = require('path');
const assert = require('assert');
const { chromium } = (() => { try { return require('playwright'); } catch { return require(path.join(require('child_process').execSync('npm root -g').toString().trim(), 'playwright')); } })();

const [address, mail, password, what, shots] = process.argv.slice(2);
(async () => {
  const browser = await chromium.launch({ args: [`--host-resolver-rules=MAP ${new URL(address).hostname} 127.0.0.1`, '--proxy-server=direct://'] });
  // whether the certificate is right is looked at by nas.sh
  const c = await browser.newContext({ ignoreHTTPSErrors: true, viewport: { width: 1180, height: 760 }, deviceScaleFactor: 2, colorScheme: 'light' });
  // a screen with twice the dots that's made up doesn't tell the size of a canvas right, unlike a real one
  await c.addInitScript(() => delete ResizeObserverEntry.prototype.devicePixelContentBoxSize);
  const p = await c.newPage();
  p.setDefaultTimeout(15000);
  await p.goto(address);
  if (shots) await p.screenshot({ path: path.join(shots, '470-at-home.png') });
  if (what === 'choose') {
    // with an address to choose a password at, in the place of the mail address
    await p.goto(mail);
    await p.reload();
    await p.getByLabel('Password', { exact: true }).fill(password);
    await p.getByLabel('The same password again').fill(password);
    await p.click('button.main');
  } else {
    await p.waitForSelector('button.main:text-is("Sign in"), a:has-text("Sign in with")');
    if (await p.locator('a:has-text("Sign in with")').count()) {
      // Dex, for whoever set it up before there were accounts here
      await p.click('a:has-text("Sign in with")');
      await p.fill('input[name=login]', mail);
      await p.fill('input[name=password]', password);
      await p.click('button[type=submit]');
    } else {
      await p.getByLabel('Mail address').fill(mail);
      await p.getByLabel('Password').fill(password);
      await p.click('button:text-is("Sign in")');
    }
  }
  if (what === 'refused') {
    await p.waitForSelector("text=/Invalid|isn't right/");
    console.log('refused');
  } else {
    await p.waitForSelector('h1:has-text("Hello")');
    const api = (method, at, body) => p.evaluate(async ([m, a, b]) => { const r = await fetch('/api' + a, { method: m, headers: { 'x-excalipanel': '1', 'content-type': 'application/json' }, body: b && JSON.stringify(b) }); return { status: r.status, json: await r.json().catch(() => null) }; }, [method, at, body]);
    if (what === 'begin') {
      const o = (await api('POST', '/organizations', { name: 'Home' })).json.id;
      const project = JSON.parse(require('fs').readFileSync(path.join(__dirname, '../../../assets/architecture/checkout.excalipanel')));
      assert.equal((await api('POST', `/organizations/${o}/landscapes`, { request: 'first', project })).status, 201);
    }
    const me = (await api('GET', '/me')).json;
    const o = me.organizations[0] && me.organizations[0].id;
    const landscapes = o ? (await api('GET', `/organizations/${o}/landscapes`)).json : [];
    const you = o ? (await api('GET', `/organizations/${o}/doors`)).json.you : {};
    const place = o ? (await api('GET', `/organizations/${o}/whereabouts`)).json : {};
    console.log(JSON.stringify({ name: me.name, organizations: me.organizations.map((x) => x.name), landscapes: landscapes.map((l) => l.name), from: you.address, place: place.place, encrypted: !!place.encryption, database: !!place.database, others: (place.others || []).map((x) => x.who) }));
    if (what === 'begin') {
      // the app itself in this browser, from the same image
      await p.goto(`${address}/edit/${landscapes[0].id}`);
      await p.waitForSelector('canvas');
      await p.waitForTimeout(8000);
      const gone = await p.locator('text=/couldn|went wrong|not here/i').count();
      if (shots) await p.screenshot({ path: path.join(shots, '480-edited-from-home.png') });
      if (gone) throw new Error('the editor says that something is wrong');
    }
    if (o && shots) { await p.goto(`${address}/o/${o}`); await p.waitForSelector('.list'); await p.screenshot({ path: path.join(shots, '479-first-landscape.png') }); }
  }
  await browser.close();
})().catch((e) => { console.error(String(e).slice(0, 600)); process.exit(1); });
