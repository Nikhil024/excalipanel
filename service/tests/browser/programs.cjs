// The pages for keys and assistants, as somebody uses them. With a server from `a_server_to_look_at` in pages.rs:
//
//   node programs.cjs <what EXCALIPANEL_LOOK says> <folder for pictures> [<folder with node_modules that has the MCP client>]
//
// With the last one the official MCP client is let in, by service/examples/assistant/try.mjs.
const { chromium } = require('playwright');
const { spawn, execFileSync } = require('child_process');
const assert = require('assert');
const fs = require('fs'), path = require('path');

(async () => {
  const [, , file, shots, modules] = process.argv;
  const v = JSON.parse(fs.readFileSync(file, 'utf8'));
  const b = await chromium.launch();
  const wrong = [];
  const as = async (who, props) => {
    const c = await b.newContext({ viewport: { width: 1180, height: 900 }, deviceScaleFactor: 2, ...props });
    await c.addCookies([{ name: 'excalipanel-session', value: v.people[who], url: v.address }]);
    const p = await c.newPage();
    p.on('pageerror', e => wrong.push(e.message));
    p.on('console', m => m.type() === 'error' && !/status of 4/.test(m.text()) && wrong.push(m.text()));
    return p;
  };
  const shot = (p, name, whole) => p.screenshot({ path: path.join(shots, name + '.png'), fullPage: !!whole });
  const said = async (p, words) => p.getByText(words).first().waitFor();

  // an admin lets programs and assistants in
  const ann = await as('ann');
  await ann.goto(`${v.address}/o/${v.organization}/programs`);
  await said(ann, 'aren’t let in');
  assert(await ann.getByRole('button', { name: 'New key…' }).isDisabled());
  await ann.goto(`${v.address}/o/${v.organization}/settings`);
  await ann.getByLabel('Other programs can get at landscapes').check();
  await said(ann, 'Saved');
  await ann.getByLabel('What members can let an AI assistant do in their name').selectOption('write');
  await said(ann, 'Saved');
  await ann.getByRole('region', { name: 'Assistants' }).scrollIntoViewIfNeeded();
  await shot(ann, '400-settings-for-programs');

  // and makes keys
  await ann.goto(`${v.address}/o/${v.organization}/programs`);
  const make = async (name, level, days) => {
    await ann.getByRole('button', { name: 'New key…' }).click();
    await ann.getByLabel('What it’s for').fill(name);
    await ann.getByLabel('What it does').selectOption(level);
    await ann.getByLabel('Works for').selectOption(days);
    await ann.getByRole('group', { name: 'Landscapes' }).getByRole('checkbox').first().check();
    if (level === 'write') await shot(ann, '401-a-new-key');
    await ann.getByRole('button', { name: 'Make it' }).click();
    const key = await ann.getByLabel('The key').inputValue();
    assert(key.startsWith('exk_'));
    // for the picture, as real ones are nobody's business
    if (level === 'write') {
      await ann.getByLabel('The key').evaluate(i => { i.value = 'exk_only-shown-once-and-not-a-real-one-in-this-picture'; });
      await shot(ann, '402-shown-once');
    }
    await ann.getByRole('button', { name: 'I have it' }).click();
    await ann.locator('dialog').waitFor({ state: 'detached' });
    return key;
  };
  const sync = await make('Nightly sync', 'write', '365');
  const report = await make('Weekly report', 'read', '90');
  const ask = (key, method, at, body) => fetch(`${v.address}/api/v1${at}`, { method, headers: { Authorization: `Bearer ${key}`, 'Content-Type': 'application/json' }, body: body && JSON.stringify(body) });
  const at = `/landscapes/${v.landscape}/objects`;
  for (let i = 0; i < 12; i++) assert.equal((await ask(i % 3 ? sync : report, 'GET', at)).status, 200);
  assert.equal((await ask(report, 'POST', at, { name: 'Stock', kind: 'system' })).status, 403);
  assert.equal((await ask(sync, 'POST', at, { name: 'Stock', kind: 'system' })).status, 201);
  await ann.reload();
  await said(ann, 'Used in the last 30 days');
  await shot(ann, '403-keys-and-their-use');

  // an assistant is let in by somebody else
  if (modules) {
    const at = path.join(fs.mkdtempSync(path.join(require('os').tmpdir(), 'assistant-')), 'try.mjs');
    fs.copyFileSync(path.join(__dirname, '../../examples/assistant/try.mjs'), at);
    fs.symlinkSync(path.join(modules, 'node_modules'), path.join(path.dirname(at), 'node_modules'));
    const run = spawn('node', [at, v.address + '/mcp'], { stdio: ['ignore', 'pipe', 'inherit'], env: { ...process.env, NO_PROXY: '127.0.0.1', no_proxy: '127.0.0.1' } });
    let out = '';
    run.stdout.on('data', d => { out += d; });
    const ended = new Promise(r => run.on('exit', r));
    while (!/\nhttp\S+\n/.test(out)) await new Promise(r => setTimeout(r, 100));
    const to = out.match(/\n(http\S+)\n/)[1];
    // before signing in it says what it's about
    const nobody = await (await b.newContext()).newPage();
    await nobody.goto(to);
    await said(nobody, 'An assistant wants to work with your landscapes');
    assert((await nobody.getByRole('link', { name: /Sign in with/ }).getAttribute('href')).includes(encodeURIComponent('client_id=')));
    const ben = await as('ben');
    await ben.goto(to);
    await said(ben, 'Let Example assistant in?');
    await said(ben, 'a program on this computer');
    assert(!await ben.getByLabel('It may also change them').isChecked());
    await ben.getByLabel('It may also change them').check();
    await shot(ben, '404-letting-an-assistant-in');
    const phone = await as('ben', { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true, colorScheme: 'dark' });
    await phone.goto(to);
    await said(phone, 'Let Example assistant in?');
    assert(await phone.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    await shot(phone, '405-on-a-phone');
    // a made-up place to go back to gets nothing
    await phone.goto(to.replace(/redirect_uri=[^&]*/, 'redirect_uri=' + encodeURIComponent('https://evil.example.com/')));
    await said(phone, 'This can’t be let in');
    await ben.getByRole('button', { name: 'Let it in' }).click();
    assert.equal(await ended, 0);
    console.log(out.trim().split('\n').slice(-2).join('\n'));
    assert(/Tools: .*change_model/.test(out) && /can be changed/.test(out));
    await ben.goto(v.address + '/account');
    await said(ben, 'Example assistant');
    await ben.getByRole('region', { name: 'Assistants' }).scrollIntoViewIfNeeded();
    await shot(ben, '406-what-somebody-let-in');
    await ann.reload();
    await said(ann, 'An assistant that Ben let in');
    await ben.getByRole('button', { name: /End what Example assistant/ }).click();
    await said(ben, 'You haven’t let any in');
  }

  // what can be asked for, which anybody can read
  const page = await (await b.newContext({ viewport: { width: 1180, height: 900 }, deviceScaleFactor: 2 })).newPage();
  page.on('pageerror', e => wrong.push(e.message));
  await page.goto(v.address + '/reference');
  await said(page, 'What programs can ask for');
  const all = Object.values((await (await fetch(v.address + '/api/v1/openapi.json')).json()).paths).flatMap(Object.keys).length;
  assert.equal(await page.locator('details.operation:not([id^=type-])').count(), all);
  await shot(page, '411-all-operations');
  await page.getByLabel('Find an operation').fill('connections create');
  await page.locator('[id="connections.create"] summary').click();
  await said(page, 'What’s sent');
  assert.equal(await page.locator('details.operation:not([hidden]):not([id^=type-])').count(), 1);
  await page.evaluate(() => scrollTo(0, 0));
  await shot(page, '412-one-operation', true);
  // each of them opens, and what it leads to is there
  await page.getByLabel('Find an operation').fill('');
  const broken = await page.evaluate(() => {
    document.querySelectorAll('details.operation').forEach(e => { e.open = true; });
    return new Promise(r => setTimeout(() => r([...document.querySelectorAll('a[href^="#type-"]')].map(a => a.getAttribute('href').slice(1)).filter(i => !document.getElementById(i))), 800));
  });
  assert.deepEqual([...new Set(broken)], []);

  // the end of a key
  await ann.getByRole('button', { name: 'Revoke Nightly sync' }).click();
  await ann.getByRole('button', { name: 'Revoke', exact: true }).click();
  await said(ann, 'Revoked');
  assert.equal((await ask(sync, 'GET', at)).status, 401);
  await b.close();
  assert.deepEqual(wrong, []);
  console.log('All of it works');
})().catch(e => { console.error(e); process.exit(1); });
