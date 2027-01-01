// What goes through a part of a diagram: the lines that lead to it and away from it, one after the other. The same as `through` in
// src/architecture/through.rs, which a test compares it with.
//
// A line has the turn at which something goes along it: below 0 for what comes to the part, above for what goes away from it. `along` is
// `onward`, `back`, `both` or `still`.

const isAround = (a, b) => a.id !== b.id && a.x <= b.x && a.y <= b.y && a.x + a.width >= b.x + b.width && a.y + a.height >= b.y + b.height
  && (a.width > b.width || a.height > b.height);

const WHOLE = { outgoing: 'onward', both: 'both', none: 'still' };

export function through(diagram, connections, part, onlyNext) {
  const placements = new Map();
  const edges = new Map();
  const lines = diagram.edges.filter((e) => connections.has(e.connection)).map((e) => ({ id: e.id, from: e.from, to: e.to, direction: connections.get(e.connection).direction }));
  let after = [];
  let before = [];
  const box = diagram.placements.find((p) => p.id === part);
  const line = lines.find((l) => l.id === part);
  if (box) {
    after = [box.id, ...diagram.placements.filter((p) => isAround(box, p)).map((p) => p.id)];
    before = [...after];
    const own = new Set(after);
    lines.filter((l) => own.has(l.from) && own.has(l.to)).forEach((l) => edges.set(l.id, { step: 0, along: WHOLE[l.direction] }));
  } else if (line) {
    edges.set(line.id, { step: 0, along: WHOLE[line.direction] });
    if (line.direction === 'outgoing') [after, before] = [[line.to], [line.from]];
    else if (line.direction === 'both') [after, before] = [[line.from, line.to], [line.from, line.to]];
    [line.from, line.to].forEach((p) => placements.set(p, 0));
  } else {
    return { placements, edges };
  }
  [...after, ...before].forEach((p) => placements.set(p, 0));

  const at = new Map();
  for (const l of lines) {
    for (const p of new Set([l.from, l.to])) {
      if (!at.has(p)) at.set(p, []);
      at.get(p).push(l);
    }
  }
  for (const [sign, seeds] of [[1, after], [-1, before]]) {
    const seen = new Map(seeds.map((p) => [p, 0]));
    const next = [...seeds];
    // next to it, and nothing goes on from there by that
    const beside = [];
    for (let i = 0; i < next.length; i++) {
      const p = next[i];
      const n = seen.get(p);
      if (onlyNext && n > 0) break;
      for (const l of at.get(p) || []) {
        const starts = p === l.from;
        // a line without a direction only shows what's next to an object
        const goes = l.direction === 'outgoing' ? starts === (sign > 0) : l.direction === 'both' || (n === 0 && !!box);
        if (!goes || l.from === l.to) continue;
        const along = l.direction === 'none' ? 'still' : starts === (sign > 0) ? 'onward' : 'back';
        const h = edges.get(l.id);
        if (!h || Math.abs(h.step) > n + 1) edges.set(l.id, { step: sign * (n + 1), along });
        else if (Math.abs(h.step) === n + 1 && h.along !== along) h.along = 'both'; // it goes there and comes back
        const other = starts ? l.to : l.from;
        if (l.direction === 'none') beside.push(other);
        else if (!seen.has(other)) {
          seen.set(other, n + 1);
          next.push(other);
        }
      }
    }
    beside.filter((p) => !seen.has(p)).forEach((p) => seen.set(p, 1));
    for (const [p, n] of seen) {
      if (!placements.has(p) || n < Math.abs(placements.get(p))) placements.set(p, sign * n || 0);
    }
  }
  // frames around what's lit
  const lit = diagram.placements.filter((p) => placements.has(p.id)).map((p) => [p, placements.get(p.id)]);
  for (const q of diagram.placements.filter((p) => !placements.has(p.id))) {
    const near = lit.filter(([p]) => isAround(q, p)).map((l) => l[1]).sort((a, b) => Math.abs(a) - Math.abs(b) || a - b);
    if (near.length) placements.set(q.id, near[0]);
  }
  return { placements, edges };
}

// The turns of all that goes along lines, from what's furthest away.
export const turnsOf = ({ edges }) => [...new Set([...edges.values()].filter((h) => h.along !== 'still').map((h) => h.step))].sort((a, b) => a - b);
