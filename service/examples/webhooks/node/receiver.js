// Takes webhooks of Excalipanel, checks who they're from, and does each once.
//
//   npm install
//   WEBHOOK_SECRET=whsec_... node receiver.js [port]

import { createServer } from 'node:http';
import { Webhook, WebhookVerificationError } from 'standardwebhooks';

const LONGEST = 1024 * 1024;
const webhook = new Webhook(process.env.WEBHOOK_SECRET);
// Keep these in your database, together with what you do for them. An event can come again for up to 30 days
const done = new Set();

async function handle(event) {
  console.log(event.type, event.data.id, event.data.record?.name ?? '');
}

async function answer(request) {
  if (request.method !== 'POST') return 405;
  const parts = [];
  let length = 0;
  for await (const part of request) {
    length += part.length;
    if (length > LONGEST) return 413;
    parts.push(part);
  }
  // the body as it came, as it's this that's signed. JSON that's read and written again can be another one
  const body = Buffer.concat(parts);
  try {
    webhook.verify(body, request.headers);
  } catch (e) {
    if (!(e instanceof WebhookVerificationError)) throw e;
    console.log('refused:', e.message);
    return 400;
  }
  const id = request.headers['webhook-id'];
  if (done.has(id)) {
    console.log('again', id);
    return 204;
  }
  // if this fails the answer is no 2xx, and it comes again
  await handle(JSON.parse(body));
  done.add(id);
  return 204;
}

const server = createServer((request, response) => {
  answer(request).catch((e) => { console.error(e); return 500; }).then((status) => response.writeHead(status).end());
});
server.listen(Number(process.argv[2] ?? 9000), '127.0.0.1', () => console.log('listening on', server.address().port));
