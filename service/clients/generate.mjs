// Writes the parts of both clients that go by the description of the API: docs/architecture/api/openapi.json. What they have in common for every
// operation, such as errors and asking again, is written by hand next to it.
//
//   node service/clients/generate.mjs            writes them
//   node service/clients/generate.mjs --check    fails if they aren't as they should be
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const api = JSON.parse(readFileSync(join(here, '../../docs/architecture/api/openapi.json'), 'utf8'));
const schemas = api.components.schemas;
const HEAD = 'Made by service/clients/generate.mjs from the description of the API. Changes belong there.';

const upper = s => s[0].toUpperCase() + s.slice(1);
const camel = s => s.replace(/[-_.](\w)/g, (_, c) => c.toUpperCase());
const named = r => r.split('/').pop();
const said = s => (s || '').replace(/\*\//g, '* /').replace(/\s*\n\s*/g, ' ').trim();

// ------------------------------------------------------------------------------ what there is

const operations = [];
for (const [path, methods] of Object.entries(api.paths)) {
  for (const [method, o] of Object.entries(methods)) {
    const [status, good] = Object.entries(o.responses).find(([s]) => s.startsWith('2'));
    const kinds = Object.keys(good.content || {});
    const json = good.content?.['application/json']?.schema;
    const parts = o.operationId.split('.');
    operations.push({
      group: camel(parts.slice(0, -1).join('.')), name: camel(parts.at(-1)), id: o.operationId, title: said(o.summary), method: method.toUpperCase(), path, needs: o['x-needs'],
      places: o.parameters.filter(p => p.in === 'path').map(p => p.name),
      query: o.parameters.filter(p => p.in === 'query'),
      body: o.requestBody && Object.entries(o.requestBody.content)[0],
      file: kinds.length > 0 && !json, nothing: status === '204', gives: json,
      item: json?.$ref && /Page$/.test(named(json.$ref)) && schemas[named(json.$ref)].properties.items?.items,
      revision: o.parameters.some(p => p.$ref?.endsWith('/ExpectedRevision')),
    });
  }
}
operations.sort((a, b) => (a.id < b.id ? -1 : 1));
const groups = [...new Set(operations.map(o => o.group))];

/** The words of something that's one of some words, or nothing. */
function words(s) {
  if (s.const !== undefined) return typeof s.const === 'string' ? [s.const] : null;
  if (s.enum) return s.enum.every(w => typeof w === 'string') ? s.enum : null;
  const l = s.oneOf || s.anyOf;
  if (!l || s.properties) return null;
  const all = l.map(words);
  return all.every(Boolean) ? all.flat() : null;
}

// -------------------------------------------------------------------------------- TypeScript

function ts(s, deep = '') {
  if (s === true || s === undefined) return 'unknown';
  if (s.$ref) return named(s.$ref);
  const w = words(s);
  if (w) return w.map(x => JSON.stringify(x)).join(' | ');
  if (s.const !== undefined) return JSON.stringify(s.const);
  const some = s.anyOf || s.oneOf;
  const own = s.properties ? tsFields(s, deep) : null;
  if (some) {
    const u = [...new Set(some.map(x => ts(x, deep)))].join(' | ');
    return own ? `${own} & (${u})` : u;
  }
  if (s.allOf) return s.allOf.map(x => ts(x, deep)).join(' & ');
  if (own) return own;
  const types = [s.type].flat().filter(Boolean);
  if (!types.length) return 'unknown';
  return types.map(t => ({
    string: 'string', integer: 'number', number: 'number', boolean: 'boolean', null: 'null',
    array: s.prefixItems ? `[${s.prefixItems.map(x => ts(x, deep)).join(', ')}]` : `Array<${ts(s.items, deep)}>`,
    object: typeof s.additionalProperties === 'object' ? `Record<string, ${ts(s.additionalProperties, deep)}>` : 'Record<string, unknown>',
  }[t])).join(' | ');
}

function tsFields(s, deep) {
  const inner = deep + '  ';
  const rows = Object.entries(s.properties).map(([k, v]) => {
    const about = said(v.description);
    const key = /^\w+$/.test(k) ? k : JSON.stringify(k);
    return `${about ? `${inner}/** ${about} */\n` : ''}${inner}${key}${(s.required || []).includes(k) ? '' : '?'}: ${ts(v, inner)};`;
  });
  return `{\n${rows.join('\n')}\n${deep}}`;
}

function typescript() {
  // a group that's called as a record is has more to its name
  const classOf = (g) => (upper(g) in schemas ? `${upper(g)}Api` : upper(g));
  const out = [`// ${HEAD}`, '', "import type { Call, Changing, Looking, Sent } from './client.js';", ''];
  for (const [name, s] of Object.entries(schemas)) {
    if (s.description) out.push(`/** ${said(s.description)} */`);
    out.push(`export type ${name} = ${ts(s)};`, '');
  }
  out.push(`/** What there is to call, by name. */\nexport const operations = {`);
  for (const o of operations) out.push(`  '${o.id}': { method: '${o.method}', path: '${o.path}', file: ${o.file}, body: ${o.body ? `'${o.body[0]}'` : 'null'} },`);
  out.push('} as const;', '');
  for (const g of groups) {
    const cls = classOf(g);
    out.push(`export class ${cls} {`, '  constructor(private readonly call: Call) {}');
    for (const o of operations.filter(x => x.group === g)) {
      const place = o.places.map(p => `${p}: string`).join('; ');
      const query = o.query.map(p => `${/^\w+$/.test(p.name) ? p.name : JSON.stringify(p.name)}?: ${ts(p.schema)}`).join('; ');
      const at = [place, query].filter(Boolean).join('; ');
      const args = [], pass = [`'${o.id}'`];
      const free = !o.places.length;
      if (at) args.push(`at: { ${at} }${free && !o.body ? ' = {}' : ''}`);
      pass.push(at ? 'at' : '{}');
      if (o.body) args.push(`body: ${o.body[0] === 'application/json' ? ts(o.body[1].schema) : 'Sent'}`);
      pass.push(o.body ? 'body' : 'undefined');
      args.push(`options?: ${o.method === 'GET' ? 'Looking' : 'Changing'}`);
      pass.push('options');
      const gives = o.nothing ? 'void' : o.file ? 'Uint8Array' : ts(o.gives);
      out.push('', `  /** ${o.title}. Needs a key that can ${o.needs === 'admin' ? 'look after the organization' : o.needs}. */`);
      out.push(`  ${o.name === 'delete' ? 'delete' : o.name}(${args.join(', ')}): Promise<${gives}> {`, `    return this.call.one(${pass.join(', ')}) as Promise<${gives}>;`, '  }');
      if (o.item) {
        const all = o.query.filter(p => p.name !== 'cursor').map(p => `${p.name}?: ${ts(p.schema)}`).join('; ');
        out.push('', `  /** The same, one after the other, however many pages that takes. */`, `  ${o.name === 'list' ? 'all' : o.name + 'All'}(at: { ${[place, all].filter(Boolean).join('; ')} }${free ? ' = {}' : ''}, options?: Looking): AsyncIterable<${ts(o.item)}> {`,
          `    return this.call.all('${o.id}', at, options) as AsyncIterable<${ts(o.item)}>;`, '  }');
      }
    }
    out.push('}', '');
  }
  out.push('/** Everything, in groups. */', 'export abstract class Groups {', ...groups.map(g => `  readonly ${g}: ${classOf(g)};`), '', '  constructor(call: Call) {', ...groups.map(g => `    this.${g} = new ${classOf(g)}(call);`), '  }', '}', '');
  return { 'typescript/src/generated.ts': out.join('\n') };
}

// -------------------------------------------------------------------------------------- Java

const WORDS = new Set(['abstract', 'assert', 'boolean', 'break', 'byte', 'case', 'catch', 'char', 'class', 'const', 'continue', 'default', 'do', 'double', 'else', 'enum', 'extends', 'final', 'finally', 'float',
  'for', 'goto', 'if', 'implements', 'import', 'instanceof', 'int', 'interface', 'long', 'native', 'new', 'null', 'package', 'private', 'protected', 'public', 'return', 'short', 'static', 'super', 'switch',
  'synchronized', 'this', 'throw', 'throws', 'transient', 'true', 'false', 'try', 'void', 'volatile', 'while', 'record', 'var', 'yield', 'notify', 'wait', 'getClass', 'hashCode', 'toString', 'json']);
const word = s => (WORDS.has(camel(s)) ? camel(s) + '_' : camel(s));
/** Names that Java has for something else already. */
const JAVA = { Object: 'ModelObject', Path: 'FlowPath', Page: 'ItemPage', Record: 'ModelRecord' };
const cls = n => JAVA[n] || upper(camel(n));
const extra = new Map();

/** What a value is in Java: its type, and how it's read from JSON. Fields with a shape of their own get a class. */
function java(s, name) {
  const any = { type: 'JsonNode', read: k => `node("${k}")` };
  if (s === true || s === undefined) return any;
  if (s.$ref) {
    const t = named(s.$ref), of = schemas[t];
    if (!words(of) && !shape(of)) return java(of, t);
    return { type: cls(t), read: k => `read("${k}", ${cls(t)}.class)` };
  }
  const some = (s.anyOf || s.oneOf || []).filter(x => x.type !== 'null');
  const w = words(s);
  if (w && w.length > 1) {
    extra.set(name, s);
    return { type: cls(name), read: k => `read("${k}", ${cls(name)}.class)` };
  }
  if (some.length === 1 && !s.properties) return java(some[0], name);
  if (shape(s)) {
    extra.set(name, s);
    return { type: cls(name), read: k => `read("${k}", ${cls(name)}.class)` };
  }
  const t = [s.type].flat().filter(x => x && x !== 'null');
  if (t.length !== 1) return w ? { type: 'String', read: k => `read("${k}", String.class)` } : any;
  const plain = { string: 'String', integer: 'Long', number: 'Double', boolean: 'Boolean' }[t[0]];
  if (plain) return { type: plain, read: k => `read("${k}", ${plain}.class)` };
  if (t[0] === 'array' && !s.prefixItems) {
    const i = java(s.items, name + 'Item');
    // a point, which has no name for its numbers
    if (i.type === 'List<Double>') i.type = 'double[]';
    if (i.type.includes('<')) i.type = 'JsonNode';
    return { type: `List<${i.type}>`, read: k => `readList("${k}", ${i.type.replace(/<.*/, '')}.class)` };
  }
  if (t[0] === 'object' && typeof s.additionalProperties === 'object') {
    const i = java(s.additionalProperties, name + 'Value');
    if (i.type.includes('<')) i.type = 'JsonNode';
    return { type: `Map<String, ${i.type}>`, read: k => `readMap("${k}", ${i.type.replace(/<.*/, '')}.class)` };
  }
  return any;
}

/** All fields of something. If it's one of several kinds, those of all of them. */
function shape(s) {
  const all = {};
  const take = x => {
    if (x.$ref) return take(schemas[named(x.$ref)]);
    for (const [k, v] of Object.entries(x.properties || {})) if (!all[k] || v.const === undefined) all[k] = v.const === undefined ? v : { type: 'string', description: v.description };
    for (const y of [...(x.oneOf || []), ...(x.anyOf || []), ...(x.allOf || [])]) if (typeof y === 'object') take(y);
  };
  if (typeof s === 'object') take(s);
  return Object.keys(all).length ? all : null;
}

const PACKAGE = 'io.github.nikhil024.excalipanel';
const ABOVE = `// ${HEAD}\npackage ${PACKAGE}.model;\n`;

function javaClass(name, s) {
  const w = words(s);
  const about = said(s.description);
  const doc = about ? `/** ${about} */\n` : '';
  if (w) {
    const rows = w.map(x => `    ${x.replace(/\W/g, '_').toUpperCase()}("${x}")`).join(',\n');
    return `${ABOVE}\nimport com.fasterxml.jackson.annotation.JsonEnumDefaultValue;\nimport com.fasterxml.jackson.annotation.JsonValue;\n\n${doc}public enum ${cls(name)} {\n${rows},\n` +
      `    /** Something that this version of the client doesn't know yet. It can't be sent. */\n    @JsonEnumDefaultValue\n    UNKNOWN_TO_CLIENT("unknown-to-client");\n\n    private final String word;\n\n    ${cls(name)}(String word) {\n        this.word = word;\n    }\n\n` +
      `    /** As it's written in JSON. */\n    @JsonValue\n    public String word() {\n        return word;\n    }\n}\n`;
  }
  const c = cls(name);
  const rows = Object.entries(shape(s)).map(([k, v]) => {
    const t = java(v, name + upper(camel(k)));
    const d = said(v.description);
    return `${d ? `    /** ${d} */\n` : ''}    public ${t.type} ${word(k)}() {\n        return ${t.read(k)};\n    }\n\n    public ${c} ${word(k)}(${t.type} value) {\n        put("${k}", value);\n        return this;\n    }\n`;
  });
  return `${ABOVE}\nimport com.fasterxml.jackson.databind.JsonNode;\nimport java.util.List;\nimport java.util.Map;\n\n${doc}public final class ${c} extends Thing {\n${rows.join('\n')}}\n`;
}

function javaFiles() {
  const dir = `java/src/main/java/${PACKAGE.replaceAll('.', '/')}`;
  const files = {};
  const api = [`// ${HEAD}`, `package ${PACKAGE};`, '', 'import com.fasterxml.jackson.databind.JsonNode;', `import ${PACKAGE}.model.*;`, 'import java.util.List;', 'import java.util.Map;', '',
    '/** Everything that can be asked for, in groups. Each answer has the revision of the landscape, if it\'s about one. */', 'public abstract class Api {', '    abstract <T> Answer<T> one(Operation o, String[] places, Thing query, Object body, Options options, Class<T> gives);', '',
    '    abstract <T> Answer<List<T>> many(Operation o, String[] places, Thing query, Object body, Options options, Class<T> item);', '',
    '    abstract <T> Iterable<T> all(Operation o, String[] places, Thing query, Options options, Class<T> item);', '', '    record Operation(String method, String path, String body) {}', ''];
  for (const g of groups) {
    const G = cls(g) + 'Api';
    api.push(`    public final ${G} ${word(g)} = new ${G}();`);
  }
  for (const g of groups) {
    const G = cls(g) + 'Api';
    api.push('', `    public final class ${G} {`);
    for (const o of operations.filter(x => x.group === g)) {
      const asks = o.query.length ? upper(camel(o.id)) + 'Query' : null;
      if (asks) files[`${dir}/model/${asks}.java`] = javaClass(asks, { description: `What ${o.id} can be asked with.`, properties: Object.fromEntries(o.query.map(p => [p.name, { ...p.schema, description: p.description }])) });
      const body = o.body && (o.body[0] === 'application/json' ? java(o.body[1].schema, upper(camel(o.id)) + 'Body').type : 'byte[]');
      const gives = o.nothing ? 'Void' : o.file ? 'byte[]' : java(o.gives, upper(camel(o.id)) + 'Answer').type;
      const item = o.item && java(o.item, 'Item').type;
      const constant = `new Operation("${o.method}", "${o.path}", ${o.body ? `"${o.body[0]}"` : 'null'})`;
      const make = (name, query, options, ret, how) => {
        const args = [...o.places.map(p => `String ${word(p)}`), body && how === 'one' && `${body} body`, query && `${asks} query`, options && 'Options options'].filter(Boolean).join(', ');
        const places = `new String[] {${o.places.map(word).join(', ')}}`;
        const several = gives.match(/^List<(.*)>$/);
        const pass = how === 'one' ? `Api.this.${several ? 'many' : 'one'}(${constant}, ${places}, ${query ? 'query' : 'null'}, ${body ? 'body' : 'null'}, ${options ? 'options' : 'Options.NONE'}, ${several ? several[1] : gives.replace(/<.*/, '')}.class)`
          : `Api.this.all(${constant}, ${places}, ${query ? 'query' : 'null'}, ${options ? 'options' : 'Options.NONE'}, ${item}.class)`;
        api.push('', `        /** ${o.title}. Needs a key that can ${o.needs === 'admin' ? 'look after the organization' : o.needs}. */`, `        public ${ret} ${word(name)}(${args}) {`, `            return ${pass};`, '        }');
      };
      make(o.name, false, false, `Answer<${gives}>`, 'one');
      if (asks) make(o.name, true, false, `Answer<${gives}>`, 'one');
      make(o.name, false, true, `Answer<${gives}>`, 'one');
      if (asks) make(o.name, true, true, `Answer<${gives}>`, 'one');
      if (o.item) {
        const name = o.name === 'list' ? 'all' : o.name + 'All';
        make(name, false, false, `Iterable<${item}>`, 'all');
        if (asks) make(name, true, false, `Iterable<${item}>`, 'all');
      }
    }
    api.push('    }');
  }
  api.push('}', '');
  files[`${dir}/Api.java`] = api.join('\n');
  for (const [name, s] of Object.entries(schemas)) if (words(s) || shape(s)) files[`${dir}/model/${cls(name)}.java`] = javaClass(name, s);
  // what was only found inside of others, which can have more in it
  const done = new Set();
  while (extra.size > done.size) {
    for (const [name, s] of [...extra]) {
      if (done.has(name)) continue;
      done.add(name);
      files[`${dir}/model/${cls(name)}.java`] = javaClass(name, s);
    }
  }
  return files;
}

// ------------------------------------------------------------------------------------ writing

const files = { ...typescript(), ...javaFiles() };
if (Object.keys(files).some(f => f.endsWith('/model/Thing.java'))) throw new Error('A record can\'t be called Thing, as that\'s what all of them are here');
const model = join(here, `java/src/main/java/${PACKAGE.replaceAll('.', '/')}/model`);
const old = existsSync(model) ? readdirSync(model).filter(f => f !== 'Thing.java' && !Object.keys(files).some(k => k.endsWith('/model/' + f))) : [];
if (process.argv.includes('--check')) {
  const wrong = Object.entries(files).filter(([f, text]) => !existsSync(join(here, f)) || readFileSync(join(here, f), 'utf8').replaceAll('\r\n', '\n') !== text).map(x => x[0]);
  if (wrong.length || old.length) {
    console.error(`Run node service/clients/generate.mjs, as these are old: ${[...wrong, ...old].join(', ')}`);
    process.exit(1);
  }
} else {
  old.forEach(f => rmSync(join(model, f)));
  for (const [f, text] of Object.entries(files)) {
    mkdirSync(dirname(join(here, f)), { recursive: true });
    writeFileSync(join(here, f), text);
  }
}
console.log(`${operations.length} operations, ${Object.keys(files).length} files`);
