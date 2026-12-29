// Makes a landscape, reads and changes it, and exports it. It's also the test of the client, so it checks what it gets.
//
//   npm install && npx tsc
//   EXCALIPANEL_ADDRESS=https://diagrams.example.com EXCALIPANEL_KEY=exk_… node examples/tour.ts
//
// The key has to be one for admins, for all landscapes, as only that makes and deletes landscapes. What it makes is gone in the end.
import assert from 'node:assert/strict';
import { ConflictError, Excalipanel, NotAllowedError, NotFoundError, SignInError, WrongError, finished, revisionOf } from 'excalipanel-client';

const address = process.env.EXCALIPANEL_ADDRESS ?? '';
const api = new Excalipanel({ address, key: process.env.EXCALIPANEL_KEY ?? '' });

const landscape = (await api.landscapes.create({ name: 'Tour of the client' })).id;
try {
  // make
  const shop = await api.objects.create({ landscape }, { name: 'Shop', kind: 'system', labels: { cmdb: '4711' } });
  const orders = await api.objects.create({ landscape }, { name: 'Orders', kind: 'app', parent: shop.id, caption: 'Takes orders' });
  const ledger = await api.objects.create({ landscape }, { name: 'Ledger', kind: 'store', parent: shop.id, status: 'future' });
  const books = await api.connections.create({ landscape }, { name: 'Books', from: orders.id, to: ledger.id, direction: 'none', status: 'deprecated' });
  assert.deepEqual([books.direction, books.status], ['none', 'deprecated']);

  // read, page by page
  const names: string[] = [];
  for await (const o of api.objects.all({ landscape, limit: 2 })) names.push(o.name);
  assert.deepEqual(names, ['Ledger', 'Orders', 'Shop']);
  assert.equal((await api.objects.list({ landscape, label: 'cmdb:4711' })).items[0]?.id, shop.id);
  const needs = await api.objects.dependencies({ landscape, object: orders.id });
  assert.equal(needs.items.length, 1);

  // change, and only if nobody else changed the same
  const read = await api.objects.get({ landscape, object: orders.id });
  await api.objects.update({ landscape, object: orders.id }, { caption: 'Takes and checks orders' });
  const expectedRevision = revisionOf(read);
  await assert.rejects(api.objects.update({ landscape, object: orders.id }, { caption: 'Old' }, { expectedRevision }), e => e instanceof ConflictError && e.error === 'both');
  const both = await api.objects.update({ landscape, object: orders.id }, { status: 'future' }, { expectedRevision });
  assert.deepEqual([both.caption, both.status], ['Takes and checks orders', 'future']);
  // null brings back what it is by default
  const plain = await api.connections.update({ landscape, connection: books.id }, { direction: null, status: null });
  assert.deepEqual([plain.direction ?? 'outgoing', plain.status ?? 'live'], ['outgoing', 'live']);

  // asking twice does it once
  const once = { idempotencyKey: crypto.randomUUID() };
  const mail = { name: 'Mail', kind: 'system' as const };
  assert.equal((await api.objects.create({ landscape }, mail, once)).id, (await api.objects.create({ landscape }, mail, once)).id);

  // what goes wrong
  await assert.rejects(new Excalipanel({ address, key: 'exk_nothing' }).landscapes.list(), SignInError);
  await assert.rejects(api.objects.get({ landscape, object: 'nothing' }), NotFoundError);
  await assert.rejects(api.objects.update({ landscape, object: shop.id }, { tags: ['nothing'] }), e => e instanceof WrongError && e.details.wrong?.field === 'tags');
  if (process.env.EXCALIPANEL_READ_KEY) {
    const reader = new Excalipanel({ address, key: process.env.EXCALIPANEL_READ_KEY });
    assert.equal((await reader.objects.get({ landscape, object: shop.id })).name, 'Shop');
    await assert.rejects(reader.objects.delete({ landscape, object: shop.id }), NotAllowedError);
  }

  // export: a table at once, and a file as a job
  const table = new TextDecoder().decode(await api.objects.csv({ landscape }));
  assert.match(table, /Takes and checks orders/);
  const job = await finished(api, landscape, await api.exports.begin({ landscape }, { format: 'json' }));
  const file = JSON.parse(new TextDecoder().decode(await api.jobs.result({ landscape, job: job.id })));
  assert.equal(file.objects.length, 4);
  const back = await finished(api, landscape, await api.imports.begin({ landscape }, JSON.stringify(file)));
  assert.equal(back.counts?.new, 0);
  console.log(`Made ${names.length + 1} objects, and exported ${JSON.stringify(file).length} bytes`);
} finally {
  await api.landscapes.delete({ landscape });
}
await assert.rejects(api.landscapes.get({ landscape }), NotFoundError);
