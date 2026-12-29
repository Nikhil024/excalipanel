// Goes through all that an assistant does, with the official MCP client: it's let in, lists the tools, and calls one of them.
//
//   npm install @modelcontextprotocol/sdk@1
//   node try.mjs https://diagrams.example.com/mcp
//
// It prints an address to open in a browser, and goes on once you've let it in. EXCALIPANEL_YES=<command> has a command open it instead.
import { createServer } from 'node:http';
import { spawnSync } from 'node:child_process';
import { Client } from '@modelcontextprotocol/sdk/client/index.js';
import { StreamableHTTPClientTransport } from '@modelcontextprotocol/sdk/client/streamableHttp.js';
import { UnauthorizedError } from '@modelcontextprotocol/sdk/client/auth.js';

const url = new URL(process.argv[2]);
const web = createServer().listen(0, '127.0.0.1');
await new Promise(r => web.once('listening', r));
const back = `http://127.0.0.1:${web.address().port}/callback`;
const came = new Promise(r => web.on('request', (q, a) => {
  a.end('Go back to the terminal.');
  r(new URL(q.url, back).searchParams);
}));

let client, tokens, verifier;
const provider = {
  redirectUrl: back,
  clientMetadata: { client_name: 'Example assistant', redirect_uris: [back], grant_types: ['authorization_code', 'refresh_token'], response_types: ['code'], token_endpoint_auth_method: 'none' },
  clientInformation: () => client,
  saveClientInformation: c => { client = c; },
  tokens: () => tokens,
  saveTokens: t => { tokens = t; },
  codeVerifier: () => verifier,
  saveCodeVerifier: v => { verifier = v; },
  redirectToAuthorization: u => {
    if (process.env.EXCALIPANEL_YES) spawnSync(process.env.EXCALIPANEL_YES, [u.href], { stdio: 'inherit' });
    else console.log('Open this in a browser:\n' + u.href);
  },
};

let transport = new StreamableHTTPClientTransport(url, { authProvider: provider });
let mcp = new Client({ name: 'example', version: '1.0.0' });
try {
  await mcp.connect(transport);
} catch (e) {
  if (!(e instanceof UnauthorizedError)) throw e;
  const q = await came;
  if (q.get('error')) throw new Error(`Not let in: ${q.get('error')}`);
  await transport.finishAuth(q.get('code'));
  transport = new StreamableHTTPClientTransport(url, { authProvider: provider });
  mcp = new Client({ name: 'example', version: '1.0.0' });
  await mcp.connect(transport);
}
const { tools } = await mcp.listTools();
console.log('Tools:', tools.map(t => t.name).join(', '));
const answer = await mcp.callTool({ name: 'list_projects', arguments: {} });
for (const p of JSON.parse(answer.content[0].text).projects) console.log(`${p.name} (${p.project}) at revision ${p.revision}, ${p.changes_allowed ? 'can be changed' : 'can only be read'}`);
await mcp.close();
web.close();
