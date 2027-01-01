// The pages about boards and about what teams may do, and a board by link, worked as people do. `boards_in_a_browser.rs` starts it.

const fs = require('fs');
const path = require('path');
const assert = require('assert');
const { chromium } = require('playwright');

const input = JSON.parse(fs.readFileSync(process.argv[2]));
const shots = process.argv[3];
const pause = (ms) => new Promise((r) => setTimeout(r, ms));

const wrong = [];
let browser;
const open = async (browser, who, at, o = {}) => {
  const x = await browser.newContext({ viewport: { width: 1300, height: 900 }, reducedMotion: 'reduce', acceptDownloads: true, ...o });
  if (who) await x.addCookies([{ name: 'excalipanel-session', value: input[who], url: input.address, httpOnly: true, sameSite: 'Lax' }]);
  const p = await x.newPage();
  p.on('pageerror', (e) => wrong.push(String(e)));
  p.on('console', (m) => m.type() === 'error' && !/40[134]/.test(m.text()) && wrong.push(m.text()));
  await p.goto(at.startsWith('http') ? at : input.address + at);
  return p;
};
const shot = async (p, name, o = {}) => {
  await pause(250);
  if (shots) await p.screenshot({ path: path.join(shots, name + '.png'), ...o });
};
/** Nothing sticks out to the side. */
const fits = async (p) => assert(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth + 1), 'it fits');

(async () => {
  browser = await chromium.launch();
  const o = '/o/' + input.organization;

  // the list, with pictures
  let p = await open(browser, 'ben', o + '/boards');
  await p.getByRole('heading', { name: 'Checkout workshop' }).waitFor();
  await p.waitForFunction(() => [...document.querySelectorAll('.board img')].filter((i) => i.naturalWidth > 0).length >= 2);
  await shot(p, '880-boards-of-an-organization');
  await fits(p);
  await p.getByRole('searchbox').fill('wrong');
  assert.equal(await p.getByRole('heading', { name: 'Checkout workshop' }).count(), 0);
  await p.getByRole('searchbox').fill('');

  // a file becomes a board
  const file = path.join(path.dirname(process.argv[2]), 'From a file.excalidraw');
  fs.writeFileSync(file, JSON.stringify({ type: 'excalidraw', version: 2, elements: [{ type: 'rectangle', id: 'a', x: 0, y: 0, width: 200, height: 90, strokeColor: '#1971c2', backgroundColor: '#a5d8ff' }], files: {} }));
  await p.locator('input[type=file]').setInputFiles(file);
  const d = p.getByRole('dialog');
  await d.getByLabel('Folder').fill('From elsewhere');
  await d.getByLabel('Only for me at first').check();
  await d.getByRole('button', { name: 'Make it' }).click();
  await p.waitForURL(/\/boards\//);
  await p.getByRole('heading', { name: 'From a file' }).waitFor();
  const made = p.url();
  await p.getByText('Made it').waitFor();

  // whom it's for: a team, and somebody by name
  await p.getByLabel('Add a team').selectOption({ label: 'Orders' });
  await p.getByLabel('What Orders may do').selectOption('edit');
  await p.getByRole('cell', { name: 'by Orders' }).first().waitFor();
  await p.getByLabel('Name somebody').selectOption({ label: 'Cleo' });
  await p.getByLabel('What Cleo may do').waitFor();

  // a link, with a password
  await p.getByRole('button', { name: 'New link…' }).click();
  await p.getByRole('dialog').getByLabel('Name').fill('For the auditors');
  await p.getByRole('dialog').getByLabel('Password').fill('correct horse');
  await p.getByRole('dialog').getByRole('button', { name: 'Make it' }).click();
  const address = await p.getByLabel('Address').inputValue();
  await p.getByRole('button', { name: 'Done' }).click();
  await p.getByText('For the auditors').waitFor();
  await p.evaluate(() => scrollTo(0, 0));
  await shot(p, '881-the-page-of-a-board', { fullPage: true });
  await fits(p);

  // somebody without an account
  const g = await open(browser, null, address);
  await g.getByLabel('This board needs a password').fill('wrong horse');
  await g.getByRole('button', { name: 'Show it' }).click();
  await g.getByText('That isn\'t the password.').waitFor();
  await g.getByLabel('This board needs a password').fill('correct horse');
  await g.getByRole('button', { name: 'Show it' }).click();
  await g.waitForFunction(() => document.getElementById('picture').naturalWidth > 0);
  assert.equal(await g.title(), 'From a file');

  // the other one, without a password, which changes while somebody looks
  const w = await open(browser, null, input.link);
  await w.waitForFunction(() => document.getElementById('picture').naturalWidth > 0);
  await shot(w, '883-by-link');
  const before = await w.evaluate(() => document.getElementById('picture').src);
  const r = await fetch(`${input.address}/api/boards/${input.board}/changes`, { method: 'POST', headers: { authorization: 'Bearer ' + input.ben, 'content-type': 'application/json' }, body: JSON.stringify({ id: 'more', base: 1, elements: [{ type: 'ellipse', id: 'more', x: 0, y: 300, width: 200, height: 90, strokeColor: '#2f9e44', backgroundColor: '#b2f2bb' }] }) });
  assert(r.ok);
  await w.waitForFunction((b) => document.getElementById('picture').src !== b, before);
  await w.locator('#board').focus();
  await w.keyboard.press('+');
  await w.keyboard.press('ArrowLeft');
  await w.getByRole('button', { name: 'Dark' }).click();
  await w.waitForFunction(() => document.documentElement.dataset.theme === 'dark');
  await w.getByRole('button', { name: 'All of it' }).click();
  const edge = (id) => w.evaluate((i) => getComputedStyle(document.getElementById(i)).borderColor, id);
  assert.notEqual(await edge('dark'), await edge('out'), 'it looks turned on');
  await shot(w, '882-by-link-in-the-dark');
  // and the link is taken back
  await p.goto(`${input.address}/boards/${input.board}`);
  await p.getByRole('button', { name: /^Revoke / }).first().click();
  await p.getByRole('button', { name: 'Revoke', exact: true }).click();
  await w.getByText('This link doesn\'t work').waitFor();

  // deleted, and back again
  await p.goto(made);
  await p.getByRole('button', { name: 'Delete…' }).click();
  await p.getByRole('button', { name: 'Delete', exact: true }).click();
  await p.waitForURL(/\/boards$/);
  await p.getByText('Deleted (1)').click();
  await p.getByRole('button', { name: 'Have From a file back' }).click();
  await p.getByRole('heading', { name: 'From a file' }).waitFor();

  // what a team may do, where teams are, where people are, and at the landscape
  const a = await open(browser, 'ann', o + '/teams');
  await a.getByRole('button', { name: 'What Orders may do' }).click();
  await a.getByLabel('What Orders may do with Checkout example').selectOption('edit');
  await shot(a, '888-what-a-team-may-do');
  await a.getByRole('button', { name: 'Save' }).click();
  await a.getByText('Everybody in it may edit Checkout example.').waitFor();
  await a.goto(input.address + o + '/people');
  await a.getByRole('button', { name: /1 more by teams/ }).first().click();
  await a.getByText('Edit, by Orders').waitFor();
  await shot(a, '889-more-by-teams');
  await a.getByRole('button', { name: 'Cancel' }).click();
  await a.goto(`${input.address}/landscapes/${input.landscape}`);
  await a.getByRole('heading', { name: 'Who may do what' }).waitFor();
  await shot(a, '894-who-may-do-what', { fullPage: true });
  await fits(a);

  // small, and dark
  const s = await open(browser, 'ben', `/boards/${input.board}`, { viewport: { width: 390, height: 800 }, colorScheme: 'dark' });
  await s.getByRole('heading', { name: 'Who it’s for' }).waitFor();
  await fits(s);
  await s.goto(input.address + o + '/boards');
  await s.getByRole('heading', { name: 'Checkout workshop' }).waitFor();
  await s.waitForFunction(() => [...document.querySelectorAll('.board img')].some((i) => i.naturalWidth > 0));
  await fits(s);
  await shot(s, '895-small-and-dark');
  // signing out forgets keys of AI services, also if the server doesn't answer
  await s.evaluate(() => localStorage.setItem('excalipanel-key somebody claude', 'x'));
  await s.route('**/api/sign-out', (r) => r.fulfill({ status: 503, json: { error: 'locked', message: 'Not now.' } }));
  await s.getByRole('button', { name: 'Sign out' }).click();
  await s.waitForFunction(() => !Object.keys(localStorage).some((k) => k.startsWith('excalipanel-key')));

  assert.deepEqual(wrong, []);
  await browser.close();
  console.log('all of it is fine');
})().catch(async (e) => {
  console.error(e, wrong);
  let i = 0;
  for (const x of browser?.contexts() ?? []) for (const p of x.pages()) await p.screenshot({ path: path.join(path.dirname(process.argv[2]), `failed-${i++}.png`) }).catch(() => {});
  console.error(`pictures are in ${path.dirname(process.argv[2])}`);
  process.exit(1);
});
