// What's shown clearly, dimmed or hidden, going by tags, technologies, status and teams. The same as `Overlay` in
// src/architecture/overlay.rs, which a test compares it with. It's only a way to look at what's there: whatever a link
// mustn't show was never sent.
//
// Something to go by is written as `tag:id`. What's focused has to fit one of each kind that there's any of. What's hidden has
// to fit one at all.

const KINDS = ['tag', 'technology', 'status', 'team'];
const kindOf = (f) => f.slice(0, f.indexOf(':'));

function facetsOf(x, isObject) {
  const all = [...x.tags.map((t) => 'tag:' + t), ...x.technologies.map((t) => 'technology:' + t)];
  if (isObject) all.push(...x.teams.map((t) => 'team:' + t));
  // groups have no status
  if (x.kind !== 'group') all.push('status:' + x.status);
  return new Set(all);
}

export const ofObject = (o) => facetsOf(o, true);
export const ofConnection = (c) => facetsOf(c, false);

function fits(focus, has) {
  return KINDS.every((k) => {
    const some = [...focus].filter((f) => kindOf(f) === k);
    return !some.length || some.some((f) => has.has(f));
  });
}

const hides = (hide, has) => [...hide].some((f) => has.has(f));

// The objects that are hidden, with what's in them.
export function hidden(objects, hide) {
  const out = new Set();
  if (!hide.size) return out;
  const own = new Set([...objects.values()].filter((o) => o.kind !== 'group' && hides(hide, ofShown(o, objects))).map((o) => o.id));
  for (const o of objects.values()) {
    let now = o;
    for (let i = 0; now && i < 100 && !own.has(now.id); i++) now = objects.get(now.parent);
    if ((now && own.has(now.id)) || (o.kind === 'group' && hides(hide, ofShown(o, objects)))) out.add(o.id);
  }
  return out;
}

// An instance also has what the thing has that it's an instance of, all but its status.
export function ofShown(o, objects) {
  const has = ofObject(o);
  const of = objects.get(o.of);
  if (of) ofObject(of).forEach((f) => kindOf(f) !== 'status' && has.add(f));
  return has;
}

// How each placement and edge is seen, `dim` or `gone`. Those that aren't in there are clear. `ways` are the edges that go through
// something that's hidden, which then isn't named.
export function seenOn(diagram, objects, connections, focus, hide) {
  const seen = new Map();
  const ways = new Set();
  if (!focus.size && !hide.size) return { seen, ways };
  const gone = hidden(objects, hide);
  const fit = new Set();
  for (const p of diagram.placements) {
    const o = objects.get(p.object);
    if (!o) continue;
    if (gone.has(o.id)) seen.set(p.id, 'gone');
    else if (fits(focus, ofShown(o, objects))) fit.add(p.id);
    else seen.set(p.id, 'dim');
  }
  for (const e of diagram.edges) {
    const c = connections.get(e.connection);
    if (!c) continue;
    const has = ofConnection(c);
    const ends = seen.get(e.from) === 'gone' || seen.get(e.to) === 'gone' || gone.has(c.from) || gone.has(c.to);
    const between = focus.size && fit.has(e.from) && fit.has(e.to);
    if (ends || hides(hide, has)) seen.set(e.id, 'gone');
    else if (!fits(focus, has) && !between) seen.set(e.id, 'dim');
    if (c.via && gone.has(c.via)) ways.add(e.id);
  }
  return { seen, ways };
}
