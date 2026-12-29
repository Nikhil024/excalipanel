// Pictures of what's done in a terminal: real commands against a server from `a_server_to_look_at` in pages.rs, and what they really print. Keys are
// taken out of it.
//
//   node terminal.cjs <what EXCALIPANEL_LOOK says> <folder for pictures> [<folder with excalipanel-sync>]
const { chromium } = require('playwright');
const { execFileSync, spawnSync } = require('child_process');
const assert = require('assert');
const fs = require('fs'), os = require('os'), path = require('path');

const [, , file, shots, programs] = process.argv;
const v = JSON.parse(fs.readFileSync(file, 'utf8'));
const examples = path.join(__dirname, '../../examples'), clients = path.join(__dirname, '../../clients');
const own = async (method, at, body) => {
  const r = await fetch(v.address + '/api' + at, { method, headers: { Authorization: `Bearer ${v.people.ann}`, 'Content-Type': 'application/json' }, body: body && JSON.stringify(body) });
  assert(r.ok, `${at}: ${r.status}`);
  return r.status === 204 ? null : r.json();
};

(async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'terminal-'));
  await own('PATCH', '/organizations/' + v.organization, { settings: { integrations: true, assistants: 'read' } });
  const keys = {};
  for (const [k, level] of [['KEY', 'admin'], ['READ_KEY', 'read']]) keys[k] = (await own('POST', `/organizations/${v.organization}/keys`, { name: k === 'KEY' ? 'Terminal' : 'Reader', level })).key;
  const env = { ...process.env, EXCALIPANEL_ADDRESS: v.address, EXCALIPANEL_KEY: keys.KEY, EXCALIPANEL_READ_KEY: keys.READ_KEY, EXCALIPANEL_LANDSCAPE: v.landscape, NO_PROXY: '127.0.0.1', no_proxy: '127.0.0.1',
    HOME: work, CLAUDE_CONFIG_DIR: work, PATH: (programs ? programs + ':' : '') + process.env.PATH, api: `${v.address}/api/v1`, l: `${v.address}/api/v1/landscapes/${v.landscape}`, O: v.organization };
  delete env.JAVA_TOOL_OPTIONS;
  delete env._JAVA_OPTIONS;
  // `api GET $l/objects` is what curl does with the key, and jq is there to read it
  fs.writeFileSync(path.join(work, 'rc'), `api() { curl -sS --noproxy '*' -X "$1" -H "Authorization: Bearer $EXCALIPANEL_KEY" -H 'Content-Type: application/json' "\${@:2}"; }\n`);
  const run = (cmd, dir) => {
    const r = spawnSync('bash', ['-c', `. "${work}/rc"; ${cmd}`], { env, cwd: dir || work, encoding: 'utf8' });
    let out = r.stdout + r.stderr;
    for (const [from, to] of [[keys.KEY, 'exk_…'], [keys.READ_KEY, 'exk_…'], [v.address, 'https://diagrams.example.com'], [work, '~']]) out = out.replaceAll(from, to);
    return out.split('\n').filter(l => !/^Picked up /.test(l)).join('\n').trimEnd() + (r.status ? `\n(exit ${r.status})` : '');
  };
  const first = q => run(`api GET "$l/${q}" | jq -r '.items[0].id'`);
  Object.assign(env, { SHOP: first('objects?text=Shop&type=system'), DIAGRAM: first('diagrams?text=Business'), FLOW: first('flows') });
  const b = await chromium.launch();
  const page = await b.newPage({ viewport: { width: 1180, height: 400 }, deviceScaleFactor: 2 });
  /** Runs each and makes one picture. A command can be shown shorter than it is, as [shown, run]. */
  const picture = async (name, title, all, dir) => {
    // what's shown is what was meant, and not the lack of something that isn't called that
    const parts = all.map(c => {
      const [shown, real] = Array.isArray(c) ? c : [c, c];
      const out = run(real, dir);
      assert(!/^null$|:null[,}]/m.test(out), `${shown}\n${out}`);
      return { shown, out };
    });
    await page.setContent(`<!doctype html><meta charset="utf-8"><style>
      body{margin:0;padding:22px;background:#e9e9f1;font:15px/1.5 "DejaVu Sans Mono",monospace}
      .w{background:#17171c;color:#dcdce6;border-radius:10px;overflow:hidden;box-shadow:0 6px 24px #0003}
      .t{background:#2a2a33;color:#a6a6b3;padding:8px 16px;font:13px sans-serif}
      pre{margin:0;padding:14px 18px;white-space:pre-wrap;overflow-wrap:anywhere;font:inherit}
      b{color:#a8a5ff;font-weight:600}</style><div class="w"><div class="t"></div><pre></pre></div>`);
    await page.evaluate(([title, parts]) => {
      document.querySelector('.t').textContent = title;
      const pre = document.querySelector('pre');
      for (const p of parts) {
        const c = document.createElement('b');
        c.textContent = '$ ' + p.shown;
        pre.append(c, '\n' + (p.out ? p.out + '\n' : '') + '\n');
      }
      pre.lastChild.textContent = pre.lastChild.textContent.trimEnd();
    }, [title, parts]);
    await page.locator('body').screenshot({ path: path.join(shots, name + '.png') });
    return parts.map(p => p.out);
  };
  const compact = '-c';
  await picture('417-people-by-a-program', 'I03: people and landscapes', [
    `api POST $api/organizations/$O/invitations -d '{"emails": ["fay@example.com"], "role": "editor", "everywhere": "view"}' | jq ${compact} '.items[] | {email, outcome}'`,
    `api GET $api/organizations/$O/members | jq ${compact} '.items[] | {name, role, everywhere}'`,
    `api POST $l/duplicate -d '{"name": "Checkout, next year"}' | jq ${compact} '{name, organization}'`,
    `api GET $api/landscapes | jq ${compact} '.items[] | {name, revision}'`,
    `api PATCH $api/organizations/$O/members/$(api GET $api/organizations/$O/members | jq -r '.items[] | select(.name=="Ann").user') -d '{"role": "viewer"}' | jq .message`,
  ]);
  await picture('418-the-model-by-hand', 'I04: the model', [
    `api POST $l/objects -d '{"id": "books", "name": "Books", "kind": "system"}' | jq ${compact} .`,
    `api POST $l/objects -d '{"id": "ledger", "name": "Ledger", "kind": "store", "parent": "books"}' | jq ${compact} '{id, kind, parent}'`,
    `api POST $l/objects -d '{"id": "queue", "name": "Orders queue", "kind": "store", "parent": "books"}' | jq ${compact} '{id, kind, parent}'`,
    `api POST $l/connections -d '{"id": "sends", "name": "Sends orders", "from": "'$SHOP'", "to": "ledger", "via": "queue"}' | jq ${compact} '{id, from, to, via}'`,
    `api GET "$l/objects/ledger/dependencies?direction=incoming" | jq ${compact} '.items[] | {name, incoming, outgoing}'`,
    `api PATCH $l/objects/ledger -d '{"parent": "ledger"}' | jq ${compact} '{error, message}'`,
    `api GET $l/objects.csv | head -4`,
  ]);
  await picture('419-history-and-numbers', 'I09: history, numbers and search', [
    `api GET "$l/history?limit=3" | jq ${compact} '.items[] | {name, program, label, records}'`,
    `api GET "$l/statistics/by-type" | jq ${compact} '.'`,
    `api GET "$api/search?text=ledger" | jq ${compact} '.items[] | {kind, name}'`,
  ]);
  // a picture is fetched as somebody does it
  const got = run(`j=$(api POST $l/diagrams/$DIAGRAM/pictures -d '{"format": "png", "theme": "dark", "width": 1600, "flow": "'$FLOW'"}' | jq -r .id); for i in 1 2 3 4 5 6 7 8 9 10; do s=$(api GET $l/jobs/$j | jq -r .state); [ $s = done ] && break; sleep 0.3; done; api GET $l/jobs/$j/result -o picture.png; echo $s`);
  assert(/done/.test(got), got);
  fs.copyFileSync(path.join(work, 'picture.png'), path.join(shots, '420-a-picture-from-a-job.png'));
  if (programs) {
    fs.copyFileSync(path.join(examples, 'ci/landscape.yaml'), path.join(work, 'landscape.yaml'));
    await picture('421-in-a-pipeline', 'I11: a landscape that\u2019s kept in step with a file', [
      'excalipanel-sync diff landscape.yaml', 'excalipanel-sync import landscape.yaml', 'excalipanel-sync import landscape.yaml',
      `sed 's/type: system/type: house/' landscape.yaml > wrong.yaml; excalipanel-sync check wrong.yaml`, 'EXCALIPANEL_KEY= excalipanel-sync diff landscape.yaml',
    ]);
  }
  const out = await picture('422-both-clients', 'I12 and I13: the same tour with both clients', [
    ['node examples/tour.ts', `cd ${clients}/typescript && node examples/tour.ts`],
    ['java -cp "target/classes:target/dependency/*" examples/Tour.java', `cd ${clients}/java && java -cp "target/classes:target/dependency/*" examples/Tour.java`],
  ]);
  assert(out.every(o => /Made 4 objects/.test(o)), out.join('\n'));
  await picture('423-assistants-connect', 'I17: Claude Code, with a key that reads', [
    ['claude mcp add --transport http excalipanel https://diagrams.example.com/mcp --header "Authorization: Bearer $EXCALIPANEL_READ_KEY"', 'claude mcp add --transport http excalipanel $EXCALIPANEL_ADDRESS/mcp --header "Authorization: Bearer $EXCALIPANEL_READ_KEY"'],
    'claude mcp list',
  ]);
  await picture('424-for-an-assessment', 'I18: what an assessment is given', [
    ['python3 assessment.py make landscape.json > context.json', `python3 ${examples}/assessment/assessment.py make ${examples}/assessment/landscape.json > context.json`],
    [`jq '.parts[0], .connections[0]' context.json`, `jq ${compact} '.parts[0], .connections[0]' context.json`],
    ['python3 assessment.py read context.json', `python3 ${examples}/assessment/assessment.py read context.json`],
  ]);
  await b.close();
})().catch(e => { console.error(e); process.exit(1); });
