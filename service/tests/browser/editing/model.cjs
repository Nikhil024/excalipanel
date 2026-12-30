// Objects, connections, diagrams and what's known about them.

module.exports = ({ scenario, values, named, shot, connect, add, input, assert }) => {
  scenario('objects and connections', ['objects_are_found_before_they_are_made', 'lines_are_connections_of_the_model', 'the_side_changes_the_object_everywhere'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await shot(c, '500-in-a-browser');
    await add(c, 'System', 'Ledger', [640, 640]);
    const ledger = await x.has(c, 'the new system', (m) => named(m.objects, 'Ledger'));
    assert.equal(ledger.kind, 'system');
    // one that's there already is offered before another is made
    const { x: px, y: py } = await c.at('System', { role: 'Button', low: true, exact: true });
    await c.drag([px, py], [330, 560]);
    await c.type('Support');
    await c.until('what is there already', (s) => s.nodes.some((n) => /Support/.test(n.label ?? '')));
    await c.press('Escape');
    await connect(c, 'Shop', 'Ledger', 'Books');
    const books = await x.has(c, 'the connection', (m) => named(m.connections, 'Books'));
    assert.deepEqual([books.from, books.to], ['shop', ledger.id]);
    // what's written at the side is so on every diagram
    await c.press('Escape');
    await c.select('Ledger');
    await c.write('Name', 'General ledger');
    await c.press('Enter');
    await c.write('Description', 'Where all of it is written down');
    await c.press('Tab');
    await x.has(c, 'name and description', (m) => {
      const o = m.objects[ledger.id];
      return o.name === 'General ledger' && (o.caption ?? o.description) === 'Where all of it is written down';
    });
    // the line is renamed where it's chosen
    await c.press('Escape');
    const line = await c.until('the line', (s) => s.app.elements.find((e) => e.part?.connection === books.id));
    await c.p.mouse.click(...line.on);
    await c.write('Name', 'Books sales');
    await c.press('Enter');
    await x.has(c, 'the name of the line', (m) => m.connections[books.id].name === 'Books sales');
    // back and forth
    await c.press('Escape');
    await c.press('Control+z');
    await x.has(c, 'the old name', (m) => m.connections[books.id].name === 'Books');
    await c.press('Control+Shift+z');
    await x.has(c, 'the new one again', (m) => m.connections[books.id].name === 'Books sales');
  });

  scenario('places and sizes', ['places_and_sizes_are_of_one_diagram', 'what_is_needed_cant_be_deleted', 'objects_go_back_one_at_a_time'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    const was = (await x.model()).diagrams;
    await c.drag(await c.spot('Mail service', 0.5, 0.12), [640, 640]);
    const now = await x.has(c, 'the move', (m) => m.diagrams.business.placements['business-mail'].x !== was.business.placements['business-mail'].x && m.diagrams);
    assert.deepEqual(now.support.placements, was.support.placements, 'only here');
    // a corner is dragged
    await c.press('Escape');
    await c.select('Shop');
    const { rect: r } = await c.box('Shop');
    await c.drag([r[0] + r[2] + 5, r[1] + r[3] + 5], [r[0] + r[2] + 65, r[1] + r[3] + 45]);
    await x.has(c, 'the size', (m) => m.diagrams.business.placements['business-shop'].width > 290);
    // with the keyboard
    await c.press('Escape');
    await c.select('Bank');
    for (let i = 0; i < 4; i++) await c.press('Shift+ArrowDown');
    await x.has(c, 'the nudges', (m) => m.diagrams.business.placements['business-bank'].y === was.business.placements['business-bank'].y + 20);
    // off the diagram, and it's still in the model
    await c.press('Delete');
    await c.click('Do it');
    await x.has(c, 'one place less', (m) => !m.diagrams.business.placements['business-bank'] && m.objects.bank && m.connections.pays);
    await c.press('Control+z');
    await x.has(c, 'it back with its line', (m) => m.diagrams.business.placements['business-bank'] && m.diagrams.business.edges['business-pays']);
    // for good only after being told what goes along
    await c.press('Escape');
    await c.select('Bank');
    await c.click('More', { role: 'Button', exact: true, right: true });
    await c.click('Delete from the model…');
    await c.at('Delete everywhere');
    await shot(c, '506-what-goes-along');
    await c.click('Cancel');
    assert((await x.model()).objects.bank);
    await c.click('More', { role: 'Button', exact: true, right: true });
    await c.click('Delete from the model…');
    await c.click('Delete everywhere');
    if (await c.has('Do it')) await c.click('Do it');
    await x.has(c, 'it being gone', (m) => !m.objects.bank && !m.connections.pays && !m.connections.charges);
    await c.press('Control+z');
    await x.has(c, 'it back', (m) => m.objects.bank && m.connections.pays && m.connections.charges);
  });

  scenario('into something and out again', ['diagrams_belong_to_what_has_something_inside', 'objects_are_opened_on_a_diagram'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.p.mouse.dblclick(...(await c.spot('Shop', 0.5, 0.12)));
    await c.until('what is inside', (s) => s.app.diagram === 'Inside the shop');
    await c.press('Control+Alt+ArrowUp');
    await c.until('being back', (s) => s.app.diagram === 'Business');
    await c.select('Shop');
    await c.press('Control+Alt+ArrowDown');
    await c.until('what is inside', (s) => s.app.diagram === 'Inside the shop');
    // one that has none yet asks whether to make one
    await c.p.mouse.dblclick(...(await c.spot('Receipts worker', 0.5, 0.12)));
    await c.click('Create');
    await add(c, 'Component', 'Mail queue', [600, 400]);
    const d = await x.has(c, 'a diagram inside', (m) => values(m.diagrams).find((d) => d.scope === 'worker'));
    assert.equal(d.level, 'component');
    await x.has(c, 'the component in it', (m) => named(m.objects, 'Mail queue')?.parent === 'worker');
    await c.click('Shop', { role: 'Button', exact: true, nth: 0, left: true });
    await c.until('the way back', (s) => s.app.diagram === 'Inside the shop');
  });

  scenario('several at once', ['several_are_changed_at_once', 'duplicates_are_objects_of_their_own'], async (x) => {
    const c = await x.open('ann', { diagram: 'Support' });
    const was = await x.model();
    const n = (o) => values(o).length;
    await c.p.mouse.click(700, 760);
    await c.press('Control+a');
    await c.press('Control+d');
    await x.has(c, 'copies of their own', (m) => n(m.objects) > n(was.objects) && n(m.connections) > n(was.connections) && named(m.objects, 'Shop 2'));
    await c.press('Control+z');
    await x.has(c, 'one step back', (m) => n(m.objects) === n(was.objects) && n(m.connections) === n(was.connections));
    // both get a tag in one go
    await c.press('Escape');
    await c.select('Support agent');
    await c.select('Shop', { more: true });
    await c.choose('Add a tag', 'Card data');
    const tag = named(was.tags, 'Card data').id;
    await x.has(c, 'the tag at both', (m) => m.objects.agent.tags.includes(tag) && m.objects.shop.tags.includes(tag));
  });

  scenario('tags, teams and technologies', ['tags_are_given_to_several_and_filtered', 'objects_have_the_icon_of_a_technology', 'technologies_of_ones_own_have_pictures', 'teams_own_objects_and_nothing_else'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.select('Shop');
    await c.choose('Add a tag', 'Risk');
    await x.has(c, 'a new tag', (m) => m.objects.shop.tags.includes(named(m.tags, 'Risk')?.id));
    await c.choose('Add a technology', 'AWS Lambda');
    await x.has(c, 'a technology', (m) => m.objects.shop.technologies?.includes(named(m.technologies, 'AWS Lambda')?.id));
    await c.choose('Add a team', 'Payments');
    await x.has(c, 'one more team', (m) => m.objects.shop.teams.length === 2);
    await shot(c, '505-tags-and-technologies');
    await c.click('Remove Payments', { right: true });
    await x.has(c, 'one team', (m) => m.objects.shop.teams.length === 1);
    // a team, on its page
    await x.page(c, 'Teams');
    await c.click('New team');
    await c.type('Platform');
    await c.press('Enter');
    await x.has(c, 'the team', (m) => named(m.teams, 'Platform'));
    // a technology with a picture that's chosen in the browser's window
    await x.page(c, 'Technologies');
    await c.click('New technology');
    await c.type('Ledger');
    await c.press('Enter');
    const own = await x.has(c, 'the technology', (m) => named(m.technologies, 'Ledger'));
    const wait = c.p.waitForEvent('filechooser');
    await c.click('Choose a picture…');
    const chooser = await wait;
    assert(!chooser.isMultiple());
    await chooser.setFiles({ name: 'logo.png', mimeType: 'image/png', buffer: picture() });
    const file = await x.has(c, 'its picture', (m) => m.technologies[own.id].custom && m.technologies[own.id].icon);
    const got = await fetch(`${input.address}/api/landscapes/${x.id}/images/${file}`, { headers: { authorization: 'Bearer ' + input.ben.token } });
    assert(got.ok && got.headers.get('content-type') === 'image/png', 'others get it');
    // one that isn't a picture is refused
    const again = c.p.waitForEvent('filechooser');
    await c.click('Choose', { role: 'Button', nth: 0 });
    await (await again).setFiles({ name: 'bad.png', mimeType: 'image/png', buffer: Buffer.from('MZ not a picture') });
    await c.until('why not', (s) => /isn't a picture/.test(s.app.toast ?? ''));
  });

  scenario('documentation and links', ['documentation_is_written_and_read_safely', 'links_lead_to_pages_and_files_and_nowhere_else'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await c.select('Shop');
    await c.click('Write in a window…');
    await c.press('Control+a');
    await c.type('Runs in two places');
    await c.press('Control+a');
    await c.press('Control+b');
    await c.press('End');
    await c.press('Enter');
    await c.type('and never sleeps');
    await shot(c, '507-writing');
    await c.press('Escape');
    await x.has(c, 'the text', (m) => /\*\*Runs in two places\*\*\nand never sleeps/.test(m.objects.shop.description));
    await c.click('Add a link');
    await c.type(input.address + '/health');
    await c.write('Name', 'Handbook', { low: true });
    await c.press('Enter');
    await x.has(c, 'the link', (m) => m.objects.shop.links?.[0]?.url === input.address + '/health');
    // it opens in a tab of its own, once it's confirmed
    await c.click('Handbook', { right: true });
    const next = c.p.context().waitForEvent('page');
    await c.click('Open', { role: 'Button', exact: true, low: true });
    const page = await next;
    assert(await page.evaluate(() => window.opener === null));
    await page.close();
  });

  scenario('drawing on a diagram', ['drawing_tools_leave_the_model_whole', 'sticky_notes_are_placed_and_written_on', 'pictures_go_along'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    const was = await x.model();
    const drawn = (m) => m.diagrams.business.drawing;
    await c.press('n');
    await c.drag([560, 560], [740, 690]);
    await c.type('Refunds go by phone');
    await c.press('Escape');
    await c.press('Escape');
    await x.has(c, 'a note', (m) => drawn(m).some((e) => e.text?.replaceAll('\n', ' ') === 'Refunds go by phone'));
    await c.press('r');
    await c.drag([120, 700], [260, 780]);
    await c.press('Escape');
    await x.has(c, 'a rectangle', (m) => drawn(m).length > drawn(was).length + 2);
    // a picture from the computer, with the window of the browser
    const wait = c.p.waitForEvent('filechooser');
    await c.press('9');
    const chooser = await wait;
    assert(chooser.isMultiple());
    await chooser.setFiles({ name: 'a.png', mimeType: 'image/png', buffer: picture() });
    const image = await x.has(c, 'the picture', (m) => drawn(m).find((e) => e.type === 'image'));
    // Ben, who has it open too, gets to see it
    const ben = await x.open('ben', { diagram: 'Business' });
    await ben.until('the picture', (s) => s.app.elements.some((e) => e.id === image.id));
    // nothing of the model changed by that
    const now = await x.model();
    assert.deepEqual([now.objects, now.connections], [was.objects, was.connections]);
    await c.press('Escape');
    await c.press('Control+z');
    await x.has(c, 'it being taken back', (m) => !drawn(m).some((e) => e.type === 'image'));
    await ben.until('it being gone', (s) => !s.app.elements.some((e) => e.id === image.id));
  });

  scenario('the page with all diagrams', ['diagrams_are_managed_on_a_page', 'diagrams_are_copied_and_moved', 'domains_are_managed'], async (x) => {
    const c = await x.open('ann', { diagram: 'Business' });
    await x.page(c, 'Diagrams');
    await c.click('More for Support');
    await c.click('Name and description…');
    await c.write('Name', 'Help desk', { low: true });
    await c.click('Save', { role: 'Button', exact: true });
    await x.has(c, 'the name', (m) => m.diagrams.support.name === 'Help desk');
    await shot(c, '504-all-diagrams');
    await c.click('More for Help desk');
    await c.click('Put in a new group…');
    await c.type('Operations');
    await c.press('Enter');
    await x.has(c, 'the group', (m) => m.diagrams.support.group === named(m.diagramGroups, 'Operations')?.id);
    await c.click('More for Help desk');
    await c.click('Duplicate');
    await x.has(c, 'a copy', (m) => values(m.diagrams).filter((d) => d.name.startsWith('Help desk')).length === 2);
    await c.press('Control+z');
    await x.has(c, 'no copy', (m) => values(m.diagrams).filter((d) => d.name.startsWith('Help desk')).length === 1);
    await c.click('New domain', { role: 'Button', exact: true, right: true });
    await c.type('Shipping');
    await c.press('Enter');
    await x.has(c, 'the domain', (m) => named(m.domains, 'Shipping'));
  });

  scenario('tables', ['the_model_shows_itself'], async (x) => {
    const c = await x.open('ann');
    await x.page(c, 'Objects');
    await c.click('Expand all');
    await c.click('Orders DB, Store');
    await c.write('Name', 'Orders database', { right: true });
    await c.press('Enter');
    await x.has(c, 'the name', (m) => m.objects.db.name === 'Orders database');
    await shot(c, '508-objects');
    for (const [page, there] of [['Connections', 'Reads and writes'], ['Dependencies', 'Dependencies'], ['Model viewer', 'Shop'], ['Overview', 'Overview'], ['Health check', 'Health check'], ['Tags', 'Card data']]) {
      await x.page(c, page);
      await c.until(page, (s) => s.app.page);
      await c.says(there);
    }
  });
};

/** A small picture, as a file. */
function picture() {
  const zlib = require('zlib');
  const [w, h] = [40, 30];
  const raw = Buffer.alloc((w * 3 + 1) * h, 90);
  for (let y = 0; y < h; y++) raw[y * (w * 3 + 1)] = 0;
  const part = (type, data) => {
    const b = Buffer.concat([Buffer.from(type), data]);
    const n = Buffer.alloc(4);
    n.writeUInt32BE(data.length);
    const crc = Buffer.alloc(4);
    crc.writeUInt32BE(zlib.crc32(b));
    return Buffer.concat([n, b, crc]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(w, 0);
  head.writeUInt32BE(h, 4);
  head.set([8, 2, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), part('IHDR', head), part('IDAT', zlib.deflateSync(raw)), part('IEND', Buffer.alloc(0))]);
}
module.exports.picture = picture;
