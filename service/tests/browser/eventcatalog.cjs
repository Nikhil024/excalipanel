// Tries a link in a page of a real EventCatalog. It isn't part of the tests, as that takes a catalog. `service/examples/eventcatalog`
// tells how.
//
//   node eventcatalog.cjs <file of EXCALIPANEL_KEEP> <address of the page> [folder for pictures]

const fs = require('fs');
const path = require('path');
const assert = require('assert');
const { execSync } = require('child_process');

const { chromium } = require(path.join(execSync('npm root -g').toString().trim(), 'playwright'));
const input = JSON.parse(fs.readFileSync(process.argv[2]));
const [, , , page, shots] = process.argv;
const link = input.links.flow.link;
const api = (method, body) => fetch(`${input.api}/links/${link.id}`, { method, headers: { authorization: 'Bearer ' + input.token, 'content-type': 'application/json' }, body: body && JSON.stringify(body) }).then((r) => assert(r.ok, `${method}: ${r.status}`));

(async () => {
  const browser = await chromium.launch();
  const p = await browser.newPage({ viewport: { width: 1300, height: 900 }, deviceScaleFactor: 2, reducedMotion: 'reduce' });
  const shot = async (name) => { if (shots) await p.screenshot({ path: path.join(shots, name + '.png') }); };
  // not allowed yet, so the browser doesn't show it
  await api('PATCH', { hosts: [] });
  await p.goto(page);
  const it = p.locator('iframe[src*="/embed/"]');
  await it.scrollIntoViewIfNeeded();
  await p.waitForTimeout(1500);
  const f = p.frameLocator('iframe[src*="/embed/"]');
  assert.equal(await f.locator('#cover').count(), 0, 'it’s refused until the page is allowed');
  await api('PATCH', { hosts: [new URL(page).origin] });
  await p.reload();
  await it.scrollIntoViewIfNeeded();
  await f.locator('.first svg path').first().waitFor();
  await shot('323-in-eventcatalog');
  await f.getByRole('button', { name: /play it/ }).click();
  await f.locator('#bar .told').waitFor();
  await f.getByRole('button', { name: /^Next step/ }).click();
  const wide = (await it.boundingBox()).width;
  await shot('324-played-in-eventcatalog');
  await p.setViewportSize({ width: 760, height: 900 });
  await it.scrollIntoViewIfNeeded();
  await p.waitForTimeout(500);
  const narrow = (await it.boundingBox()).width;
  assert(narrow < wide && narrow < 480, `${wide} to ${narrow}`);
  const frame = p.frames().find((x) => x.url().includes('/view/'));
  assert(await frame.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'nothing sticks out');
  await shot('325-narrow-in-eventcatalog');
  await p.setViewportSize({ width: 1300, height: 900 });
  await api('DELETE');
  await f.locator('h1:has-text("Nothing to see here")').waitFor();
  await it.scrollIntoViewIfNeeded();
  await shot('326-revoked-in-eventcatalog');
  await browser.close();
  console.log(`Refused at first, shown, played, ${Math.round(wide)} then ${Math.round(narrow)} wide, and gone once it was revoked`);
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
