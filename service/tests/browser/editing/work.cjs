// Flows, proposals, versions, decisions, comments, and getting things out.

const fs = require('fs');

module.exports = ({ scenario, api, values, named, shot, add, rename, connect, input, assert, pause }) => {
  const all = (steps) => (steps ?? []).flatMap((s) => [s, ...(s.paths ?? []).flatMap((p) => all(p.steps))]);

  scenario('flows are written', ['flows_of_a_diagram', 'steps_that_tell', 'messages_and_responses', 'steps_are_edited', 'a_choice_of_paths'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.click('Flows', { exact: true, left: true });
    await c.click('New flow');
    await c.type('Buy something');
    await c.press('Enter');
    const f = await x.has(c, 'the flow', (m) => named(m.flows, 'Buy something'));
    assert.equal(f.diagram, 'business');
    const steps = (m) => all(m.flows[f.id].steps);
    await c.click('Introduction');
    await c.type('Buying something');
    await c.press('Tab');
    // what's selected on the diagram is what a step is about
    await c.select('Shopper');
    await c.select('Shop', { more: true });
    await c.click('Add “');
    await c.type('Orders');
    await c.press('Tab');
    await x.has(c, 'a message', (m) => steps(m).some((s) => s.kind === 'message' && s.title === 'Orders' && s.connection === 'buys'));
    await c.click('Conclusion');
    await c.type('Done');
    await c.press('Tab');
    await c.click('Step 2:');
    await c.click('Add alternatives to this step');
    await x.has(c, 'two ways', (m) => steps(m).some((s) => s.paths?.length === 2 && s.paths[0].steps[0].title === 'Orders'));
    await shot(c, '502-a-flow');
    await c.press('Control+z');
    await x.has(c, 'one way again', (m) => !steps(m).some((s) => s.paths));
    await c.click('Step 2:');
    await c.write('Details', 'With a card');
    await c.press('Tab');
    await x.has(c, 'the details', (m) => steps(m).some((s) => s.detail === 'With a card'));
    // told from the beginning
    await c.click('All flows');
    await c.click('Play Buy something');
    await c.says('Buying something');
    await c.press('ArrowRight');
    await c.says('Orders');
    await c.press('Escape');
    await c.until('the end of it', (s) => !s.app.view);
  });

  scenario('a flow is told', ['a_flow_is_told'], async (x) => {
    const c = await x.open('ann', { diagram: 'Inside the shop' });
    const was = await x.model();
    await c.click('Flows', { exact: true, left: true });
    await c.click('Play Place an order');
    await c.until('it being told', (s) => s.app.view);
    await c.click('Next step');
    await c.click('Next step');
    await shot(c, '503-a-flow-is-told');
    await c.press('ArrowLeft');
    await c.press('Escape');
    await c.until('the end of it', (s) => !s.app.view);
    assert.deepEqual(await x.model(), was, 'telling changes nothing');
  });

  scenario('a proposal is merged', ['a_proposal_is_drawn_up', 'a_proposal_is_merged'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await x.page(c, 'Proposals');
    await c.click('New proposal');
    await c.write('Name', 'Own payments');
    await c.write('Description', 'Pay without the bank');
    await c.click('Start');
    await c.until('the proposal', (s) => !s.nodes.some((n) => n.label === 'Start'));
    const d = await x.has(c, 'the proposal', (_, p) => (p.drafts ?? []).find((d) => d.name === 'Own payments'));
    await x.show(c, 'Business');
    await add(c, 'System', 'Own ledger', [640, 640]);
    await connect(c, 'Shop', 'Own ledger', 'Pays with');
    await rename(c, 'Bank', 'Card network');
    const draft = (p) => p.drafts.find((e) => e.id === d.id);
    await x.has(c, 'what is proposed', (m, p) => named(draft(p).model.objects, 'Own ledger') && draft(p).model.objects.bank.name === 'Card network' && !named(m.objects, 'Own ledger') && m.objects.bank.name === 'Bank');
    await c.click('Mark what differs');
    await shot(c, '509-a-proposal');
    await c.click('Before', { role: 'Button', exact: true });
    await c.until('how it is', (s) => s.app.elements.some((e) => e.text === 'Bank'));
    await c.click('Proposed', { role: 'Button', exact: true });
    // meanwhile Ben names the bank himself
    const seq = (await api('ann', 'GET', `/landscapes/${x.id}/project`)).seq;
    await api('ben', 'POST', `/landscapes/${x.id}/requests`, { id: 'ben-' + Date.now(), base: seq, deed: { do: 'change', label: 'Rename Bank', commands: [{ op: 'patch', kind: 'object', id: 'bank', fields: { name: 'House bank' } }] } });
    await c.click('Changes', { role: 'Button', exact: true });
    await c.says('Own ledger');
    await c.click('Merge…');
    await c.says('Still to decide: 1');
    await shot(c, '510-to-decide');
    await c.click('Card network: Proposed');
    await c.click('Merge', { role: 'Button', exact: true, low: true });
    await x.has(c, 'it merged', (m, p) => named(m.objects, 'Own ledger') && m.objects.bank.name === 'Card network' && draft(p).status === 'merged' && (p.versions ?? []).length > 0);
  });

  scenario('versions and history', ['versions_can_only_be_looked_at', 'it_goes_back_with_a_reason'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await x.page(c, 'History');
    await c.click('Keep a version…');
    await c.write('Name', 'Before the summer');
    await c.click('Keep it');
    await x.has(c, 'the version', (_, p) => p.versions?.[0]?.name === 'Before the summer');
    await x.show(c, 'Business');
    await rename(c, 'Shop', 'Web store');
    await x.page(c, 'History');
    await c.click('Version “Before the summer”');
    await c.says('Changed: Web store, Object');
    await c.click('Look at it');
    await c.until('how it was', (s) => s.app.view && s.app.elements.some((e) => e.text === 'Shop') && !s.app.elements.some((e) => e.text === 'Web store'));
    await shot(c, '511-an-older-version');
    // neither with the keyboard nor by dragging
    const was = await x.model();
    await c.select('Bank');
    await c.press('Delete');
    await c.drag(await c.spot('Bank', 0.5, 0.12), [640, 640]);
    await pause(600);
    assert.deepEqual(await x.model(), was);
    await c.click('Back to now');
    await c.until('how it is', (s) => !s.app.view && s.app.elements.some((e) => e.text === 'Web store'));
    // all of it goes back, with a reason
    await x.page(c, 'History');
    await c.click('Version “Before the summer”');
    await c.click('Go back to this…');
    await c.write('Why', 'Customers were lost');
    await c.click('Go back', { role: 'Button', exact: true, low: true });
    await x.has(c, 'it back', (m, p) => m.objects.shop.name === 'Shop' && p.versions.length === 2);
  });

  scenario('decisions', ['decisions_are_written_and_kept'], async (x) => {
    const c = await x.open('ann');
    await x.page(c, 'Decisions');
    await c.click('New decision');
    await c.write('Title', 'Orders go through a queue');
    await c.write('Summary', 'So that a slow bank does not stop the shop');
    await c.write('Context', 'Payments took **8 seconds** at Christmas.');
    await c.write('Decision', 'We use Kafka.');
    await c.press('Tab');
    await c.click('Add a diagram');
    await c.type('Inside the shop');
    await c.press('Enter');
    const d = await x.has(c, 'the decision', (m) => {
      const d = values(m.decisions)[0];
      return d?.title === 'Orders go through a queue' && d.diagrams?.includes('inside') && /Kafka/.test(d.decision) && d;
    }, 60000);
    assert.equal(d.author, 'Ann');
    await shot(c, '512-a-decision');
    await c.click('Accept');
    await x.has(c, 'it accepted', (m) => m.decisions[d.id].status === 'accepted');
    await c.until('nothing to write in', (s) => !s.nodes.some((n) => n.label === 'Title' && /TextInput/.test(n.role)));
  });

  scenario('comments', ['a_question_is_asked_and_settled'], async (x) => {
    const cleo = await (await x.context('cleo')).newPage();
    await cleo.goto(`${input.address}/edit/${x.id}`);
    await cleo.getByText('You may only look at this').waitFor();
    const ann = await x.open('ann', { diagram: 'Business' });
    await ann.click('Comment on something');
    await ann.p.mouse.click(...(await ann.spot('Bank', 0.3, 0.15)));
    await ann.type('Which bank is this, @be');
    await ann.says('Mention Ben');
    await ann.press('Tab');
    await ann.type('?');
    await shot(ann, '513-a-comment');
    await ann.click('Send');
    const threads = () => api('ben', 'GET', `/landscapes/${x.id}/threads`);
    let t;
    for (let i = 0; i < 80 && !t; i++) {
      t = (await threads())[0];
      await pause(100);
    }
    assert(t && t.anchor.object === 'bank' && t.messages[0].text === `Which bank is this, <@${input.ben.id}> ?`, JSON.stringify(t));
    // Ben answers from elsewhere, and it's there at once
    await api('ben', 'POST', `/landscapes/${x.id}/threads/${t.id}/messages`, { id: 'answer-' + Date.now(), text: 'The one for cards' });
    await ann.says('The one for cards');
    await ann.click('Resolve');
    for (let i = 0; i < 80 && !t.resolved; i++) {
      t = (await threads())[0];
      await pause(100);
    }
    assert(t.resolved);
    assert(!JSON.stringify(await x.project()).includes('Which bank'), 'none of it is in the landscape');
  });

  scenario('links for others, and locks', ['links_for_others_are_made', 'locked_things_are_shown_as_such'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.click('Landscape', { role: 'Button', exact: true });
    await c.click('Links for others…');
    await c.click('New link…');
    await c.click('Make the link');
    const links = async () => api('ann', 'GET', `/landscapes/${x.id}/links`);
    let made = [];
    for (let i = 0; i < 80 && !made.length; i++) {
      made = await links().then((l) => l.links ?? l);
      await pause(100);
    }
    assert(made.length === 1, JSON.stringify(made));
    await c.until('its address', (s) => s.nodes.some((n) => `${n.value ?? ''}${n.label ?? ''}`.includes(`${input.address}/view/`)));
    await c.press('Escape');
    // only its owners change the shop from here on, and Ben isn't one of them
    await c.press('Escape');
    await c.select('Shop');
    await c.click('Only its owners change it');
    await x.has(c, 'the lock', (m) => m.objects.shop.locked);
    const ben = await x.open('ben', { diagram: 'Business' });
    await ben.select('Shop');
    await ben.says('Locked by its owners: Storefront');
    const was = (await x.model()).objects.shop;
    await ben.press('Enter');
    await pause(300);
    await ben.press('Escape');
    assert.deepEqual((await x.model()).objects.shop, was);
  });

  scenario('search', ['everything_is_found_with_where_it_is', 'what_is_found_is_opened', 'texts_and_frames_are_found'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.press('Control+Shift+f');
    await c.type('sold out');
    await c.says('Says that it is sold out');
    await shot(c, '514-search');
    await c.press('Enter');
    await c.until('the step that was found', (s) => s.app.diagram === 'Inside the shop');
    await c.says('Says that it is sold out');
    await c.press('Control+Shift+f');
    await c.type('payment client');
    await c.press('Enter');
    await c.until('the object that was found', (s) => s.app.diagram === 'Orders API' && s.app.elements.some((e) => e.selected && e.part?.object === 'payer'));
    // texts on the canvas, which the browser would look for itself
    await x.show(c, 'Business');
    await c.press('Control+f');
    await c.type('another domain');
    await c.says('1');
  });

  scenario('filters', ['a_diagram_is_filtered'], async (x) => {
    const c = await x.open('ann', { diagram: 'Inside the shop' });
    const was = await x.model();
    await c.click('Filters');
    await c.says('All is shown. Objects: 6, connections: 5');
    await c.click('Focus Future');
    await c.click('Focus Payments');
    await c.p.mouse.move(1000, 780);
    await c.says('What fits: objects 1, connections 0');
    await c.click('Hide Single point of failure');
    await c.p.mouse.move(1000, 780);
    await shot(c, '515-filters');
    // what's hidden can't be selected with the rest
    await c.p.mouse.click(1000, 780);
    await c.press('Control+a');
    await c.until('the rest being selected', (s) => s.app.elements.some((e) => e.selected) && !s.app.elements.some((e) => e.selected && e.part?.object === 'db'));
    await c.press('Escape');
    await c.click('Clear', { role: 'Button', exact: true });
    await c.says('All is shown. Objects: 6, connections: 5');
    assert.deepEqual(await x.model(), was, 'nothing in it changed');
  });

  scenario('getting it out', ['exports_are_asked_for', 'exports_of_drawings_still_work'], async (x) => {
    const c = await x.open('ann', { diagram: 'Inside the shop' });
    const file = async (f) => {
      const wait = c.p.waitForEvent('download');
      await f();
      const d = await wait;
      return { name: d.suggestedFilename(), bytes: fs.readFileSync(await d.path()) };
    };
    const landscape = async (entry) => {
      await c.click('Landscape', { role: 'Button', exact: true });
      await c.click(entry);
    };
    await landscape('Export…');
    await c.click('PDF', { exact: true });
    await shot(c, '516-export');
    const pdf = await file(() => c.click('Save…', { role: 'Button' }));
    assert(pdf.bytes.subarray(0, 4).toString() === '%PDF' && pdf.name === 'Checkout example.pdf', pdf.name);
    await landscape('Export…');
    await c.click('Model (JSON)');
    const json = await file(() => c.click('Save…', { role: 'Button' }));
    assert(JSON.parse(json.bytes).format && json.name.endsWith('.json'), json.name);
    // the pictures of the editor
    await c.press('Control+Shift+e');
    await c.says('PNG');
    const png = await file(() => c.click('Save PNG'));
    assert(png.bytes.subarray(1, 4).toString() === 'PNG' && png.name === 'Inside the shop.png', png.name);
    // and all of it as a file for the app on a computer, which the server makes
    const copy = await file(() => landscape('Make a copy as a file…'));
    const p = JSON.parse(copy.bytes);
    assert(copy.name === 'Checkout example.excalipanel' && p.model.objects.shop.name === 'Shop', copy.name);
    await c.until('still the same', (s) => s.app.link === 'Online' && s.app.tabs === 1);
  });

  scenario('a model is imported', ['models_are_imported'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.click('Landscape', { role: 'Button', exact: true });
    await c.click('Import a model…');
    const wait = c.p.waitForEvent('filechooser');
    await c.click('Choose a file…');
    const yaml = Buffer.from('format: excalipanel-model\nversion: 1\nname: Stock\ndomains:\n  - { id: goods, name: Goods }\nobjects:\n  - { id: stock, name: Stock, type: system, domain: goods }\n  - { id: count, name: Counter, type: app, parent: stock }\n');
    await (await wait).setFiles({ name: 'stock.yaml', mimeType: 'text/yaml', buffer: yaml });
    await c.says('stock.yaml');
    await shot(c, '517-import');
    await c.click('Import', { role: 'Button', exact: true, low: true });
    await x.has(c, 'what was imported', (m) => named(m.objects, 'Counter')?.parent === named(m.objects, 'Stock')?.id && named(m.domains, 'Goods'));
  });
};
