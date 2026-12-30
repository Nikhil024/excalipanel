// What only a browser has: keys that it takes, its clipboard, fingers, being signed out, tabs in the background, and so on.

const { picture } = require('./model.cjs');

module.exports = ({ scenario, api, control, values, named, shot, add, rename, connect, input, assert, pause }) => {
  const look = (m) => m.diagrams.business;

  scenario('keys', ['diagrams_are_made_with_the_keyboard'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.p.evaluate(() => {
      window.kept = {};
      // what's left to the browser isn't prevented by anybody
      window.addEventListener('keydown', (e) => setTimeout(() => (window.kept[[e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.code].filter(Boolean).join('+')] = !e.defaultPrevented)), true);
    });
    const kept = (k) => c.p.evaluate((k) => window.kept[k], k);
    await c.p.mouse.move(700, 780);
    // the browser would look for something, save the page, print it, make a bookmark, go to the address, open a file
    for (const [keys, code, there] of [
      ['Control+f', 'Ctrl+KeyF', 'Find on canvas'], ['Control+s', 'Ctrl+KeyS', null], ['Control+Shift+p', 'Ctrl+Shift+KeyP', null], ['Control+/', 'Ctrl+Slash', null], ['Alt+d', 'Alt+KeyD', null], ['Alt+f', 'Alt+KeyF', null],
      ['Control+,', 'Ctrl+Comma', 'Preferences'],
    ]) {
      await c.press(keys);
      assert.equal(await kept(code), false, `${keys} is for the app`);
      if (there) await c.says(there);
      await c.press('Escape');
      await c.press('Escape');
      if ((await c.seen()).app.page) await x.show(c, 'Business');
      if (await c.has('Close', { exact: true, low: true })) await c.press('Escape');
    }
    // these are the browser's, as people expect them to do what they always do
    for (const [keys, code] of [['F12', 'F12'], ['F11', 'F11']]) {
      await c.p.evaluate(([code]) => document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: code, code, bubbles: true, cancelable: true })), [keys, code]);
      assert.equal(await kept(code), true, `${keys} isn't`);
    }
    // zoom is that of the diagram, and not of the page
    const zoom = async () => (await c.seen()).app.zoom;
    const was = await zoom();
    await c.press('Control+=');
    assert((await zoom()) > was);
    await c.press('Control+0');
    await c.until('100 %', (s) => s.app.zoom === 1);
    assert.equal(await c.p.evaluate(() => window.visualViewport.scale), 1);
    // the flows are open by now, and what's known about an object is where they are
    await c.press('Alt+f');
    if (!(await c.has('Search the model...'))) await c.click('Side panel');
    // objects and what's between them without the mouse
    await x.show(c, 'Business');
    await c.press('Shift+a');
    await c.type('Warehouse');
    await c.press('Enter');
    await x.has(c, 'the object', (m) => named(m.objects, 'Warehouse'));
    await c.press('Escape');
    await c.select('Warehouse');
    await c.press('c');
    await c.type('Bank');
    await c.press('Enter');
    await c.type('Pays');
    await c.press('Enter');
    await x.has(c, 'the connection', (m) => values(m.connections).some((e) => e.from === named(m.objects, 'Warehouse').id && e.to === 'bank'));
    // a name with letters that are shortcuts elsewhere, and some that take more than one key
    await rename(c, 'Warehouse', 'Größe & Ñandú 9');
    await x.has(c, 'the name', (m) => named(m.objects, 'Größe & Ñandú 9'));
  });

  scenario('copying and pasting', ['objects_are_pasted_whole', 'copy_paste_duplicate', 'text_is_pasted_as_it_is'], async (x) => {
    const context = await x.context('ann');
    await context.grantPermissions(['clipboard-read', 'clipboard-write'], { origin: input.address });
    const c = await x.open('ann', { context, diagram: 'Business' });
    const count = (m) => Object.keys(look(m).placements).length;
    const drawn = (m) => look(m).drawing.length;
    const was = await x.model();
    // a note, within the tab
    await c.press('n');
    await c.drag([560, 560], [700, 690]);
    await c.type('Call them');
    await c.press('Escape');
    await c.press('Control+c');
    await c.press('Escape');
    await c.p.mouse.move(300, 760);
    await c.press('Control+v');
    await x.has(c, 'two notes', (m) => look(m).drawing.filter((e) => e.text?.replaceAll('\n', ' ') === 'Call them').length === 2);
    await c.press('Control+x');
    await x.has(c, 'one of them cut', (m) => look(m).drawing.filter((e) => e.text?.replaceAll('\n', ' ') === 'Call them').length === 1);
    // an object, to another tab, where it's what it is
    await c.press('Escape');
    await c.select('Mail service');
    await c.press('Control+c');
    const other = await x.open('ann', { context, diagram: 'Support' });
    const before = Object.keys((await x.model()).diagrams.support.placements).length;
    await other.p.mouse.move(640, 700);
    await other.press('Control+v');
    await x.has(other, 'something on the other diagram', (m) => Object.keys(m.diagrams.support.placements).length > before || m.diagrams.support.drawing.some((e) => e.text?.includes('Mail service')));
    await other.p.close();
    // text from elsewhere becomes a text, also in a field
    await c.p.bringToFront();
    await c.p.evaluate(() => navigator.clipboard.writeText('From elsewhere'));
    await c.press('Escape');
    await c.p.mouse.move(300, 760);
    await c.press('Control+v');
    await x.has(c, 'the text', (m) => look(m).drawing.some((e) => e.type === 'text' && e.text === 'From elsewhere'));
    await c.press('Escape');
    await c.select('Bank');
    await c.click('Caption', { role: 'TextInput' });
    await c.press('Control+a');
    await c.press('Control+v');
    await c.press('Tab');
    await x.has(c, 'the text in the field', (m) => m.objects.bank.caption === 'From elsewhere');
    await c.click('Caption', { role: 'TextInput' });
    await c.press('Control+a');
    await c.press('Control+c');
    assert.equal(await c.p.evaluate(() => navigator.clipboard.readText()), 'From elsewhere');
    // a picture from the clipboard, and one as a drawing to it
    await c.press('Escape');
    await c.p.evaluate(async (b) => navigator.clipboard.write([new ClipboardItem({ 'image/png': new Blob([new Uint8Array(b)], { type: 'image/png' }) })]), [...picture()]);
    await c.p.mouse.move(300, 560);
    await c.press('Control+v');
    await x.has(c, 'the picture', (m) => look(m).drawing.some((e) => e.type === 'image'));
    await c.press('Alt+Shift+c');
    await c.until('it being copied', (s) => /clipboard/.test(s.app.toast ?? ''));
    await pause(400);
    assert(await c.p.evaluate(async () => (await navigator.clipboard.read())[0].types.includes('image/png')));
    // by the menu, where the browser asks the page to read it
    await c.p.evaluate(() => navigator.clipboard.writeText('By the menu'));
    await c.press('Escape');
    await c.p.mouse.click(300, 780, { button: 'right' });
    await c.click('Paste', { exact: true });
    await x.has(c, 'that text', (m) => look(m).drawing.some((e) => e.text === 'By the menu'));
    assert(count(await x.model()) >= count(was) && drawn(await x.model()) > drawn(was));
  });

  scenario('dropping files', ['drawings_are_mapped_by_hand'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    const drop = (files) => c.p.evaluate((files) => {
      const t = new DataTransfer();
      for (const f of files) t.items.add(new File([new Uint8Array(f.bytes)], f.name, { type: f.type }));
      const canvas = document.getElementById('app');
      for (const e of ['dragover', 'drop']) canvas.dispatchEvent(new DragEvent(e, { dataTransfer: t, bubbles: true, cancelable: true, clientX: 300, clientY: 560 }));
    }, files);
    await c.p.mouse.move(300, 560);
    await drop([{ name: 'a.png', type: 'image/png', bytes: [...picture()] }]);
    await x.has(c, 'the picture', (m) => look(m).drawing.some((e) => e.type === 'image'));
    const drawing = { type: 'excalidraw', version: 2, elements: [{ id: 'a', type: 'rectangle', x: 0, y: 0, width: 160, height: 80 }, { id: 'b', type: 'text', x: 20, y: 20, width: 90, height: 25, text: 'Archive', fontSize: 20, fontFamily: 5 }] };
    await drop([{ name: 'old.excalidraw', type: '', bytes: [...Buffer.from(JSON.stringify(drawing))] }]);
    // it asks what these stand for, or they're only drawn
    await c.until('what was in it', (s) => s.nodes.some((n) => /Archive/.test(n.label ?? n.value ?? '')) || s.app.elements.some((e) => e.text === 'Archive'));
    // something that can't be read is said, and nothing breaks
    await c.press('Escape');
    await drop([{ name: 'a.exe', type: '', bytes: [77, 90, 1, 2] }]);
    await c.until('why not', (s) => /can't be read|Couldn't/.test(s.app.toast ?? ''));
  });

  scenario('without a connection', ['work_goes_on_without_a_connection', 'lost_answers_do_nothing_twice'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    c.expected = /ERR_|Failed to (fetch|load)/;
    const asks = () => c.p.evaluate(() => !window.dispatchEvent(new Event('beforeunload', { cancelable: true })));
    assert.equal(await asks(), false, 'nothing would be lost');
    await control({ do: 'cut' });
    await c.until('being offline', (s) => s.app.link?.startsWith('Offline'));
    await rename(c, 'Shop', 'Store');
    await rename(c, 'Bank', 'My bank');
    await c.says('Not connected, unsent: 2');
    await shot(c, '518-not-connected');
    assert.equal(await asks(), true, 'the browser asks before that is gone');
    // meanwhile Ben does something else, and the same
    await control({ do: 'mend' });
    await control({ do: 'cut' });
    await control({ do: 'mend' });
    const { seq } = await api('ben', 'GET', `/landscapes/${x.id}/project`);
    await c.until('all to be sent', (s) => s.app.link === 'Online' && s.app.unsent === 0, 60000);
    const m = await x.model();
    assert.deepEqual([m.objects.shop.name, m.objects.bank.name], ['Store', 'My bank']);
    assert.equal((await api('ben', 'GET', `/landscapes/${x.id}/project`)).seq - seq <= 2, true, 'each once');
    assert.equal(await asks(), false);
    // once more, with somebody who changed the same
    await control({ do: 'cut' });
    await c.until('being offline', (s) => s.app.link?.startsWith('Offline'));
    await rename(c, 'Store', "Ann's");
    await control({ do: 'mend' });
    const now = (await api('ben', 'GET', `/landscapes/${x.id}/project`)).seq;
    await api('ben', 'POST', `/landscapes/${x.id}/requests`, { id: 'ben-' + Date.now(), base: now, deed: { do: 'change', label: 'Rename', commands: [{ op: 'patch', kind: 'object', id: 'shop', fields: { name: "Ben's" } }] } }).catch(() => {});
    await c.until('it to be settled', (s) => s.app.link === 'Online' && s.app.unsent === 0, 60000);
    const name = (await x.model()).objects.shop.name;
    const aside = (await c.seen()).app.aside;
    assert(name === "Ben's" ? aside === 1 : name === "Ann's" && aside === 0, `${name}, ${aside} put aside`);
  });

  scenario('signed out in between', ['the_app_asks_to_sign_in_once_more', 'nothing_is_left_of_another_account'], async (x) => {
    // a session of its own, which can be ended
    const context = await x.browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: 'reduce' });
    await control({ do: 'signs in', who: 'Ann' });
    const p = await context.newPage();
    await p.goto(`${input.address}/edit/${x.id}`);
    await p.waitForURL(`${input.address}/edit/${x.id}`);
    await p.close();
    const c = await x.open('ann', { context, diagram: 'Business' });
    c.expected = /401/;
    const token = async () => (await context.cookies()).find((k) => k.name === 'excalipanel-session')?.value;
    const end = async () => fetch(`${input.address}/api/sign-out`, { method: 'POST', headers: { authorization: `Bearer ${await token()}` } });
    await end();
    await rename(c, 'Shop', 'Store');
    await c.says("You aren't signed in as Ann any more");
    await rename(c, 'Bank', 'My bank');
    await c.says('is still here, as long as');
    await shot(c, '519-signed-out');
    assert.equal((await x.model()).objects.shop.name, 'Shop');
    // Ben signs in with the same browser. Nothing of Ann's is sent as his
    await control({ do: 'signs in', who: 'Ben' });
    const next = context.waitForEvent('page');
    await c.click('Sign in in another tab');
    const tab = await next;
    await tab.getByRole('heading', { name: 'This is another account' }).waitFor();
    await c.p.bringToFront();
    await c.click('Try again');
    await pause(1500);
    await c.says("You aren't signed in as Ann any more");
    assert.equal((await x.model()).objects.shop.name, 'Shop');
    // and then Ann does
    await control({ do: 'signs in', who: 'Ann' });
    await tab.bringToFront();
    await tab.getByRole('link', { name: 'Sign in with the other one' }).click();
    await tab.getByText('You can close this tab now').waitFor();
    await tab.close();
    await c.p.bringToFront();
    await c.click('Try again');
    await x.has(c, 'what waited', (m) => m.objects.shop.name === 'Store' && m.objects.bank.name === 'My bank');
    await c.gone("You aren't signed in as Ann any more");
    const { elements, ...log } = (await c.seen()).app;
    assert.equal(log.aside, 0);
  });

  scenario('rights that are taken', ['rights_are_asked_for_again'], async (x) => {
    const c = await x.open('ben', { diagram: 'Business' });
    c.expected = /40[34]/;
    const give = (access) => api('ann', 'PATCH', `/organizations/${input.organization}/members/${input.ben.id}`, { grants: { [x.id]: access } });
    await give('view');
    await c.until('only looking', (s) => s.app.view);
    await c.says('Shared, only to look at');
    const was = await x.model();
    await c.select('Bank');
    await c.press('Delete');
    await c.drag(await c.spot('Shop', 0.5, 0.12), [640, 640]);
    await pause(500);
    assert.deepEqual(await x.model(), was);
    // and again
    await give('edit');
    await c.until('being let again', (s) => !s.app.view);
    await rename(c, 'Shop', 'Store');
    await x.has(c, 'the name', (m) => m.objects.shop.name === 'Store');
    await give('none');
    await c.says('To your landscapes');
    assert.equal((await c.seen()).app.elements.length, 0, 'nothing of it is on the screen');
    await give(null);
  });

  scenario('what is not there', [], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    const none = async (words) => {
      const s = await c.seen();
      const all = s.nodes.map((n) => n.label ?? n.value ?? '');
      for (const w of words) assert(!all.some((l) => w.test(l)), `${w} is there: ${all.find((l) => w.test(l))}`);
    };
    const nothing = [/Library/, /Shared landscapes/, /Publish/, /updates?$/i, /^New$/, /New architecture project/, /^Open$/, /recent/i, /Duplicate as/, /Read a picture/, /Explain/, /Close Business/];
    await none(nothing);
    for (const m of ['File', 'Edit', 'Tools', 'Help']) {
      await c.click(m, { role: 'Button', exact: true, left: true, top: true });
      await pause(150);
      await none(nothing);
      await c.press('Escape');
    }
    await c.click('Landscape', { role: 'Button', exact: true });
    await c.says('To your landscapes');
    await none(nothing);
    await c.press('Escape');
    await c.press('Control+/');
    await c.says('Recently used').catch(() => {});
    await none(nothing);
    await c.press('Escape');
    await c.press('Control+,');
    await c.says('Appearance');
    await none([/^AI$/, /^Updates$/]);
    await c.click('Keyboard shortcuts', { role: 'Button' });
    await none([/^New$/, /New architecture project/, /^Library$/]);
    await c.press('Escape');
    // nothing that anybody could be known by is where a script could find it, nor in an address
    const kept = await c.p.evaluate(() => ({ local: { ...localStorage }, session: { ...sessionStorage }, cookie: document.cookie, at: location.href, asked: performance.getEntriesByType('resource').map((r) => r.name) }));
    assert.deepEqual([Object.keys(kept.local), kept.session, kept.cookie], [['excalipanel-settings'], {}, '']);
    for (const secret of [input.ann.token, input.ann.id, '"Ann', 'Checkout', 'Bank', 'ann@example.com']) assert(!JSON.stringify(kept).includes(secret), secret);
    assert(kept.asked.every((u) => u.startsWith(input.address)), 'nothing comes from elsewhere');
    // closing the only tab of the app is left to the browser
    await c.press('Alt+Shift+w');
    await pause(300);
    assert.equal((await c.seen()).app.diagram, 'Business');
  });

  scenario('wheel, fingers and screens', ['zooming_keeps_the_point_under_the_mouse'], async (x) => {
    // a browser on a screen with twice the dots, and not only a page that's told so
    const { chromium } = require('playwright');
    const browser = await chromium.launch({ args: ['--force-device-scale-factor=2', '--window-size=1200,800'] });
    try {
      const context = await browser.newContext({ hasTouch: true, viewport: null, reducedMotion: 'reduce' });
      await context.addCookies([{ name: 'excalipanel-session', value: input.ann.token, url: input.address, httpOnly: true, sameSite: 'Lax' }]);
      await fingers(x, await x.open('ann', { context, diagram: 'Business' }), context);
    } finally {
      await browser.close();
    }
  });

  const fingers = async (x, c, context) => {
    const at = async () => (await c.box('Shop')).rect;
    const s = (await c.seen()).app;
    assert.equal(s.dots, 2, 'as sharp as the screen');
    assert.deepEqual(await c.p.evaluate(() => [document.getElementById('app').width, document.getElementById('app').height]), [2400, 1600]);
    const was = await at();
    await c.p.mouse.move(500, 600);
    await c.p.mouse.wheel(0, 100);
    await pause(500);
    const moved = await at();
    assert(moved[1] < was[1] - 40, 'it moves');
    await c.p.keyboard.down('Control');
    await c.p.mouse.wheel(0, -200);
    await c.p.keyboard.up('Control');
    await c.until('being closer', (s) => s.app.zoom > 1);
    await c.press('Control+0');
    // two fingers, as the browser tells of them
    const cdp = await context.newCDPSession(c.p);
    const touch = (type, points) => cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points.map(([x, y], id) => ({ x, y, id })) });
    await touch('touchStart', [[500, 560], [560, 560]]);
    for (let i = 1; i <= 8; i++) {
      await touch('touchMove', [[500 - i * 12, 560], [560 + i * 12, 560]]);
      await pause(30);
    }
    await touch('touchEnd', []);
    await c.until('being closer', (s) => s.app.zoom > 1.2);
    assert.equal(await c.p.evaluate(() => window.visualViewport.scale), 1, 'only the diagram');
    await c.press('Control+0');
    await c.press('Shift+1');
    await pause(400);
    // one finger moves an object
    const y = (m) => look(m).placements['business-mail'].y;
    const before = y(await x.model());
    const [px, py] = await c.spot('Mail service', 0.5, 0.15);
    await touch('touchStart', [[px, py]]);
    for (let i = 1; i <= 8; i++) {
      await touch('touchMove', [[px, py - i * 6]]);
      await pause(30);
    }
    await touch('touchEnd', []);
    await x.has(c, 'where it was put', (m) => y(m) < before - 10);
    // another size of the window
    const { windowId } = await cdp.send('Browser.getWindowForTarget');
    await cdp.send('Browser.setWindowBounds', { windowId, bounds: { width: 800, height: 600 } });
    await c.until('the new size', (s) => s.app.canvas[2] <= 800 && s.app.canvas[3] <= 600);
    await pause(300);
    assert.deepEqual(await c.p.evaluate(() => [document.getElementById('app').width, document.documentElement.scrollWidth]), [1600, 800]);
  };

  scenario('presenting', ['frames_are_presented'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.press('f');
    await c.drag([80, 520], [520, 820]);
    await c.press('Escape');
    await x.has(c, 'a frame, which is a slide', (m) => look(m).drawing.some((e) => e.type === 'frame'));
    const full = () => c.p.evaluate(() => Boolean(document.fullscreenElement));
    await c.press('Alt+Shift+p');
    await c.until('it to fill the screen', full);
    // the browser ends that by itself, and doesn't tell of the key
    await c.p.evaluate(() => document.exitFullscreen());
    await c.until('the editor', async (s) => !(await full()) && s.nodes.some((n) => n.label === 'File'));
  });

  scenario('light and dark', ['diagrams_are_readable_in_the_dark'], async (x) => {
    const context = await x.context('ann', { colorScheme: 'dark' });
    const c = await x.open('ann', { context, diagram: 'Business' });
    assert.equal((await c.seen()).app.dark, true, 'as the system has it');
    await shot(c, '501-in-the-dark');
    await c.p.emulateMedia({ colorScheme: 'light' });
    await c.until('the light', (s) => !s.app.dark);
    // what somebody chooses is remembered in this browser
    await c.press('Alt+Shift+d');
    await c.until('the dark', (s) => s.app.dark);
    await c.p.reload();
    await c.until('the landscape', (s) => s.app.link === 'Online' && s.app.diagram, 60000);
    assert.equal((await c.seen()).app.dark, true);
  });

  scenario('a tab in the background', [], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    // as the browser tells it when another tab is in front
    await c.p.evaluate(() => {
      Object.defineProperty(document, 'hidden', { get: () => window.away, configurable: true });
      Object.defineProperty(document, 'visibilityState', { get: () => (window.away ? 'hidden' : 'visible'), configurable: true });
      window.away = true;
      document.dispatchEvent(new Event('visibilitychange'));
    });
    const { seq } = await api('ben', 'GET', `/landscapes/${x.id}/project`);
    await api('ben', 'POST', `/landscapes/${x.id}/requests`, { id: 'ben-' + Date.now(), base: seq, deed: { do: 'change', label: 'Rename', commands: [{ op: 'patch', kind: 'object', id: 'shop', fields: { name: 'Kiosk' } }] } });
    await pause(2500);
    await c.p.evaluate(() => {
      window.away = false;
      document.dispatchEvent(new Event('visibilitychange'));
    });
    await c.box('Kiosk');
    assert.equal((await c.seen()).app.link, 'Online');
  });

  scenario('with somebody at a computer', ['two_people_work_on_one_diagram', 'cursors_of_others'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await control({ do: 'desk', landscape: x.id, diagram: 'Business' });
    await c.says('Ben is here');
    // Ann moves the mail service while Ben renames the shop
    const y = (m) => look(m).placements['business-mail'].y;
    const was = y(await x.model());
    await c.drag(await c.spot('Mail service', 0.5, 0.12), [640, 640]);
    await control({ do: 'desk renames', from: 'Shop', to: 'Store' });
    await c.box('Store');
    await x.has(c, 'both', (m) => y(m) !== was && m.objects.shop.name === 'Store');
    let there = await control({ do: 'desk has' });
    for (let i = 0; i < 50 && y(there) === was; i++) there = await control({ do: 'desk has' });
    assert(y(there) !== was, 'Ben sees it');
    await shot(c, '500-with-somebody-at-a-computer');
    // Ann takes back what she did, and Ben's stays. Then the other way round
    await c.press('Escape');
    await c.press('Control+z');
    await x.has(c, 'her move taken back', (m) => y(m) === was && m.objects.shop.name === 'Store');
    await control({ do: 'desk undoes' });
    await c.box('Shop');
    // while Ann holds something, what Ben does waits
    const [px, py] = await c.spot('Bank', 0.5, 0.12);
    await c.drag([px, py], [px, py + 60], { hold: true });
    await control({ do: 'desk moves', what: 'Shopper', down: 90 });
    await c.p.mouse.up();
    await x.has(c, 'both moves', (m) => look(m).placements['business-bank'].y > 150 && look(m).placements['business-shopper'].y > 150);
    there = await control({ do: 'desk has' });
    for (let i = 0; i < 50 && look(there).placements['business-bank'].y < 150; i++) there = await control({ do: 'desk has' });
    const now = await x.model();
    assert.deepEqual([there.objects, there.connections, look(there).placements], [now.objects, now.connections, look(now).placements], 'they have the same');
    await control({ do: 'desk closes' });
    await c.gone('Ben is here');
  });

  scenario('without https', [], async (x) => {
    // as on a server at home that's reached by its name: browsers have less for such pages
    const { chromium } = require('playwright');
    const port = new URL(input.address).port;
    const browser = await chromium.launch({ args: ['--host-resolver-rules=MAP nas.test 127.0.0.1'] });
    try {
      const address = `http://nas.test:${port}`;
      const context = await browser.newContext({ viewport: { width: 1500, height: 900 }, reducedMotion: 'reduce' });
      await context.addCookies([{ name: 'excalipanel-session', value: input.ann.token, url: address, httpOnly: true, sameSite: 'Lax' }]);
      const c = await x.open('ann', { context, address, diagram: 'Business' });
      assert.equal(await c.p.evaluate(() => isSecureContext || Boolean(navigator.clipboard)), false);
      await c.press('n');
      await c.drag([560, 560], [700, 690]);
      await c.type('Call them');
      await c.press('Escape');
      await c.press('Control+c');
      await c.press('Escape');
      await c.p.mouse.move(300, 760);
      await c.press('Control+v');
      await x.has(c, 'two notes', (m) => look(m).drawing.filter((e) => e.text?.replaceAll('\n', ' ') === 'Call them').length === 2);
      await c.press('Alt+Shift+c');
      await c.until('why not', (s) => /only let pages with https/.test(s.app.toast ?? ''));
    } finally {
      await browser.close();
    }
  });
};
