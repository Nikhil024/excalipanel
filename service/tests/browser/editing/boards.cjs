// Boards on a page, with two people who have the same one open.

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
    await c.click('Shop, Checkout example', { high: true });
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
};
