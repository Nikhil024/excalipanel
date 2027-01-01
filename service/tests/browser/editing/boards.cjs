// Boards on a page, with two people who have the same one open, and an AI service that's asked by the page itself.

const http = require('http');

module.exports = ({ scenario, api, control, shot, input, assert, pause }) => {
  const { Canvas } = require('../canvas.cjs');

  const drawn = async (b) => (await api('ann', 'GET', `/boards/${b}/drawing`)).elements;
  const words = async (b) => (await drawn(b)).filter((e) => e.type === 'text').map((e) => e.originalText.replaceAll('\n', ' ')).sort();

  const board = async (who, v) => (await api(who, 'POST', `/organizations/${input.organization}/boards`, { request: String(Math.random()).slice(2), ...v })).id;

  /** Somebody in a browser of their own, with a board. */
  const open = async (x, b, who, o = {}) => {
    const p = await (await x.context(who, o)).newPage();
    const c = new Canvas(p);
    await p.goto(`${input.address}/edit/board/${b}`);
    await c.until('the board', (s) => s.app.link === 'Online' && s.app.board, 60000);
    await pause(300);
    return c;
  };

  /** Clicks what leads to another page. */
  const leave = async (c, label, o) => {
    const { x, y } = await c.reach(label, o);
    await c.p.mouse.click(x, y);
  };

  const has = async (c, b, want) => {
    const end = Date.now() + 12000;
    for (;;) {
      const w = await words(b);
      if (JSON.stringify(w) === JSON.stringify([...want].sort())) return c.quiet();
      if (Date.now() > end) throw new Error(`there's ${w}, and not ${want}`);
      await pause(80);
    }
  };

  const box = async (c, from, text) => {
    await c.press('Escape');
    await c.press('r');
    await c.drag(from, [from[0] + 180, from[1] + 90]);
    await c.press('Enter');
    await c.type(text);
    await c.press('Escape');
    await c.press('Escape');
  };
  const element = (c, text) => c.element(text, (e) => e.text?.replaceAll('\n', ' ') === text);

  scenario('two people on one board', ['two_people_draw_on_one_board', 'undo_takes_back_only_ones_own'], async (x) => {
    const b = await board('ben', { name: 'Checkout workshop' });
    const [ann, ben] = [await open(x, b, 'ann'), await open(x, b, 'ben')];
    // that somebody else was faster is an answer like any other, which browsers still write down
    for (const c of [ann, ben]) c.expected = /409 .*\/changes/;
    await box(ann, [420, 240], 'Order');
    await ann.quiet();
    const began = Date.now();
    await element(ben, 'Order');
    assert(Date.now() - began < 1500, 'it comes at once');
    // both at the same time, on different things
    await Promise.all([box(ann, [420, 440], 'Pay by card'), box(ben, [780, 240], 'Ask the bank')]);
    await has(ann, b, ['Order', 'Pay by card', 'Ask the bank']);
    await element(ann, 'Ask the bank');
    await element(ben, 'Pay by card');
    // where the other one is
    await ben.p.mouse.move(900, 420);
    await ben.p.mouse.move(905, 425);
    await ann.says('Ben is here');
    await pause(600);
    await shot(ann, '884-a-board-in-a-browser');
    // Ann takes back hers, which leaves what Ben did since
    await box(ben, [780, 440], 'And if not?');
    await has(ben, b, ['Order', 'Pay by card', 'Ask the bank', 'And if not?']);
    await element(ann, 'And if not?');
    for (let i = 0; i < 2; i++) await ann.press('Control+z');
    await has(ann, b, ['Order', 'Ask the bank', 'And if not?']);
    await ben.until('hers to go', (s) => !s.app.elements.some((e) => e.text === 'Pay by card'));
    // both write in the same text
    const spot = async (c, t) => { const e = await element(c, t); return [e.rect[0] + e.rect[2] / 2, e.rect[1] + e.rect[3] / 2]; };
    const writes = async (c, t) => {
      await c.press('Escape');
      const [px, py] = await spot(c, 'Order');
      await c.p.mouse.dblclick(px, py);
      await c.until('writing', (s) => s.app.writing);
      await c.p.keyboard.press('End');
      await c.type(t);
    };
    await writes(ann, ' again');
    await writes(ben, ' later');
    await ann.press('Escape');
    await ann.quiet();
    await pause(500);
    await ben.press('Escape');
    await ben.quiet();
    const end = (await words(b)).find((w) => w.startsWith('Order'));
    assert(end.includes('again') && end.includes('later'), end);
    await ann.until('the same', (s) => s.app.elements.some((e) => e.text?.replaceAll('\n', ' ') === end));
    // whoever may only look sees it, and has nothing to draw with
    const cleo = await open(x, b, 'cleo');
    await element(cleo, 'Ask the bank');
    await cleo.says('Only to look at');
    assert((await cleo.seen()).app.view);
    await cleo.press('r');
    await cleo.drag([500, 600], [600, 700]);
    assert.equal((await drawn(b)).length, 6);
  });

  scenario('a board without a connection', ['a_board_without_a_connection'], async (x) => {
    const b = await board('ben', { name: 'Ideas' });
    const ann = await open(x, b, 'ann');
    ann.expected = /ERR_|Failed to load/;
    await box(ann, [420, 240], 'Before');
    await ann.quiet();
    await control({ do: 'cut' });
    await ann.says('Not connected');
    await box(ann, [420, 440], 'Meanwhile');
    await ann.says('unsent: 2');
    assert.equal(await ann.p.evaluate(() => { const e = new Event('beforeunload', { cancelable: true }); window.dispatchEvent(e); return e.defaultPrevented; }), true, 'the browser asks before it is lost');
    await control({ do: 'mend' });
    await ann.click('Try now');
    await has(ann, b, ['Before', 'Meanwhile']);
    // it's deleted under her
    await api('ben', 'DELETE', `/boards/${b}`);
    await ann.says('isn\'t there any more');
    await shot(ann, '885-gone');
  });

  scenario('a board becomes objects', ['from_a_landscape_and_into_one'], async (x) => {
    const b = await board('ben', { name: 'Next year' });
    const c = await open(x, b, 'ben');
    await box(c, [420, 240], 'Loyalty points');
    await c.quiet();
    await c.click('What to do with this board');
    await c.click('Put an object of a landscape on it…');
    await c.write('Part of its name', 'shop');
    // other landscapes of this test have one as well, further down than what's seen of the list
    await c.click('Shop, Checkout example', { high: true, bottom: 620 });
    await c.quiet();
    await c.says('Go to it');
    assert((await drawn(b)).some((e) => e.customData?.excalipanelObject?.object === 'shop'));
    assert(!JSON.stringify(await drawn(b)).includes('Shop'), 'its name is nowhere on the board');
    await shot(c, '886-an-object-on-a-board');
    await c.press('Escape');
    await c.click('What to do with this board');
    await c.click('Make objects of what\'s drawn…');
    // several landscapes of this test are called the same
    const to = c.p.waitForURL((u) => u.pathname.startsWith('/edit/') && u.searchParams.get('board') === b);
    await leave(c, 'Checkout example', { high: true });
    await to;
    await c.says('What do these shapes stand for?');
    await c.click('All new objects');
    await shot(c, '887-what-they-stand-for-in-a-browser');
    await c.click('Make objects', { role: 'Button' });
    const l = new URL(c.p.url()).pathname.split('/')[2];
    for (let i = 0; ; i++) {
      const m = (await api('ann', 'GET', `/landscapes/${l}/project`)).project.model;
      if (Object.values(m.objects).some((o) => o.name === 'Loyalty points')) break;
      assert(i < 80, 'the object never came');
      await pause(100);
    }
    await c.quiet();
  });

  /** An AI service on this computer, that lets pages ask it or not. It notes what it was sent. */
  const service = (lets, say) => new Promise((done) => {
    const asked = [];
    const s = http.createServer((q, r) => {
      const all = [];
      q.on('data', (d) => all.push(d));
      q.on('end', () => {
        if (q.method !== 'OPTIONS') asked.push({ url: q.url, headers: q.headers, body: Buffer.concat(all).toString() });
        if (lets) {
          r.setHeader('access-control-allow-origin', q.headers.origin ?? '*');
          r.setHeader('access-control-allow-headers', 'authorization, content-type');
        }
        r.setHeader('content-type', 'application/json');
        r.end(q.method === 'POST' ? JSON.stringify({ choices: [{ finish_reason: 'stop', message: { content: JSON.stringify(say) } }] }) : '{}');
      });
    });
    s.listen(0, '127.0.0.1', () => done({ at: `http://localhost:${s.address().port}/v1`, asked, stop: () => s.close() }));
  });

  const KEY = 'sk-only-for-this-test-4711';

  scenario('texts by a service of ones own', ['suggestions_are_taken_over_one_by_one', 'a_page_may_ask_one_service_at_most'], async (x) => {
    const good = await service(true, { suggestions: [{ record: 'O1', description: 'Takes orders and shows what there is.' }] });
    const shy = await service(false, {});
    const c = await x.open('ann', { diagram: 'Business' });
    // nothing of the key ever goes to the server of the page
    const ours = [];
    c.p.on('request', (r) => r.url().startsWith(input.address) && ours.push(r.url() + JSON.stringify(r.headers()) + (r.postData() ?? '')));
    const settings = async () => {
      await c.press('Control+,');
      await c.click('AI', { role: 'Button', exact: true });
    };
    await settings();
    await c.click('Let AI explain models and suggest texts for them');
    await c.click('Service', { role: 'ComboBox' });
    await c.click('Other, compatible with OpenAI');
    await c.write('Address', good.at);
    await c.write('Model', 'some-model');
    await c.write('API key', KEY);
    await c.click('Use it');
    await c.says('Here, as long as this page is open');
    assert(!(await c.p.evaluate(() => JSON.stringify(localStorage))).includes(KEY), 'it isn\'t remembered unless somebody wants that');
    await shot(c, '890-a-service-for-this-page');
    // without having said so the browser doesn't let the page ask it
    assert.equal(await c.p.evaluate((u) => fetch(u).then(() => 'let', () => 'not let'), good.at), 'not let');
    c.expected = /Content Security Policy|Refused to connect|Fetch API cannot load|CORS policy|ERR_FAILED|violates/;
    await c.click('Have this browser remember the key');
    assert((await c.p.evaluate(() => JSON.stringify(localStorage))).includes(KEY));
    await c.click('Let it ask this service');
    await c.says('Load the page again, so that your browser knows.');
    const again = async () => {
      await leave(c, 'Load the page again', { role: 'Button', exact: true });
      await pause(800);
      await c.until('the landscape', (s) => s.app.link === 'Online' && s.app.diagram, 60000);
      await x.show(c, 'Business');
    };
    await again();
    assert.equal((await c.seen()).app.asks, new URL(good.at).origin);
    await c.select('Shop');
    await c.click('Suggest texts…');
    await c.says('This goes to');
    await shot(c, '891-what-goes-out');
    assert.equal(good.asked.length, 0, 'nothing is sent before it was seen');
    await c.click('Send', { role: 'Button', exact: true });
    await c.says('Takes orders and shows what there is.');
    await shot(c, '892-suggested-in-a-browser');
    await c.click('Take it over: Description suggested for Shop');
    await x.has(c, 'the text', (m) => m.objects.shop.description === 'Takes orders and shows what there is.');
    assert.equal(good.asked.length, 1);
    assert.equal(good.asked[0].headers.authorization, `Bearer ${KEY}`);
    assert(!good.asked[0].headers.cookie && !good.asked[0].headers['x-excalipanel'] && good.asked[0].body.includes('Shop'));
    // one that lets no page ask it: that's said, and it never gets the question
    await c.press('Escape');
    await settings();
    await c.says('Here, and remembered by this browser');
    await c.write('Address', shy.at);
    // the key was for the other one, so it's forgotten
    assert(!(await c.p.evaluate(() => JSON.stringify(localStorage))).includes(KEY));
    await c.write('API key', KEY);
    await c.click('Use it');
    await c.click('Have this browser remember the key');
    await c.click('Let it ask this service');
    await c.says('Load the page again, so that your browser knows.');
    await again();
    await c.select('Shop');
    await c.click('Explain…');
    await c.click('Send', { role: 'Button', exact: true });
    await c.says('doesn\'t let pages in a browser ask it');
    await shot(c, '893-it-lets-no-page-ask');
    assert(shy.asked.every((a) => !a.body && !JSON.stringify(a.headers).includes(KEY)), 'neither the key nor the question got there');
    assert(ours.length > 20 && !ours.some((r) => r.includes(KEY)), 'the key was never sent to the server');
    // the organization thinks better of it
    await api('ann', 'PATCH', `/organizations/${input.organization}`, { settings: { ai: false } });
    await c.p.reload();
    await c.until('the landscape', (s) => s.app.link === 'Online' && s.app.diagram, 60000);
    assert.equal((await c.seen()).app.asks ?? null, null);
    await api('ann', 'PATCH', `/organizations/${input.organization}`, { settings: { ai: true } });
    good.stop();
    shy.stop();
  });
};
