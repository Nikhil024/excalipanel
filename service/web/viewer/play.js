// Telling a flow, step by step. The same as `Player` in src/architecture/flows.rs, which a test compares it with.
// `flows` is a map of flows by id, as they're sent. A flow that isn't in there can't be followed.

function find(steps, id) {
  for (let i = 0; i < steps.length; i++) {
    if (steps[i].id === id) return { way: [], at: i };
  }
  for (let i = 0; i < steps.length; i++) {
    const paths = pathsOf(steps[i]);
    for (let j = 0; j < paths.length; j++) {
      const f = find(paths[j].steps, id);
      if (f) return { way: [[i, j], ...f.way], at: f.at };
    }
  }
  return null;
}

function findPath(steps, id) {
  for (let i = 0; i < steps.length; i++) {
    const paths = pathsOf(steps[i]);
    for (let j = 0; j < paths.length; j++) {
      if (paths[j].id === id) return { way: [], at: i, path: j };
      const f = findPath(paths[j].steps, id);
      if (f) return { ...f, way: [[i, j], ...f.way] };
    }
  }
  return null;
}

const list = (steps, way) => way.reduce((l, [i, j]) => l[i].paths[j].steps, steps);

export const pathsOf = (s) => s.paths || [];

export function stepOf(steps, id) {
  const f = find(steps, id);
  return f && list(steps, f.way)[f.at];
}

// The steps with paths that a step is inside of, each with the path it's on. The outermost comes first.
export function around(steps, id) {
  const f = find(steps, id);
  if (!f) return [];
  let l = steps;
  return f.way.map(([i, j]) => {
    const at = { step: l[i], path: l[i].paths[j] };
    l = at.path.steps;
    return at;
  });
}

// All steps in the order they're told.
export function all(steps) {
  return steps.flatMap((s) => [s, ...pathsOf(s).flatMap((p) => all(p.steps))]);
}

const copy = (t) => ({ flow: t.flow, at: t.at, chosen: new Map(t.chosen), seen: new Set(t.seen) });

function land(t, s) {
  if (s.kind === 'parallel') pathsOf(s).forEach((p) => t.seen.delete(p.id));
  t.at = s.id;
}

const unseen = (paths, t) => paths.find((p) => p.steps.length && !t.seen.has(p.id));

function advance(steps, t) {
  const s = stepOf(steps, t.at);
  if (!s) return false;
  let onto;
  if (s.kind === 'alternate') {
    const paths = pathsOf(s);
    onto = paths.find((p) => t.chosen.get(s.id) === p.id) || paths[0];
    if (onto) t.chosen.set(s.id, onto.id);
  } else if (s.kind === 'parallel') {
    onto = unseen(pathsOf(s), t);
  }
  if (onto && onto.steps.length) {
    land(t, onto.steps[0]);
    return true;
  }
  return leave(steps, t);
}

function leave(steps, t) {
  let at = t.at;
  for (;;) {
    const f = find(steps, at);
    if (!f) return false;
    const next = list(steps, f.way)[f.at + 1];
    if (next) {
      land(t, next);
      return true;
    }
    const out = around(steps, at).pop();
    if (!out) return false;
    if (out.step.kind === 'parallel') {
      t.seen.add(out.path.id);
      const first = unseen(pathsOf(out.step), t);
      if (first) {
        land(t, first.steps[0]);
        return true;
      }
    }
    at = out.step.id;
  }
}

function start(flows, id) {
  const f = flows.get(id);
  return f && f.steps.length ? { flow: id, at: f.steps[0].id, chosen: new Map(), seen: new Set() } : null;
}

export class Player {
  // Nothing for a flow without steps.
  static begin(flows, id) {
    const t = start(flows, id);
    if (!t) return null;
    const p = new Player();
    p.flows = flows;
    p.stack = [t];
    p.back = [];
    return p;
  }

  get now() { return this.stack[this.stack.length - 1]; }
  get flow() { return this.now.flow; }
  get at() { return this.now.at; }
  get steps() { return this.flows.get(this.flow)?.steps || []; }
  get step() { return stepOf(this.steps, this.at); }
  // The flow that this one was followed from.
  get from() { return this.stack.length > 1 ? this.stack[this.stack.length - 2].flow : null; }

  isValid() {
    return this.stack.every((t) => this.flows.has(t.flow) && stepOf(this.flows.get(t.flow).steps, t.at));
  }

  hasSeen(path) { return this.now.seen.has(path); }
  chosen(step) { return this.now.chosen.get(step); }

  go(to) {
    if (!to) return false;
    this.back.push(this.stack);
    this.stack = to;
    return true;
  }

  onward() {
    const to = this.stack.map(copy);
    const t = to[to.length - 1];
    const f = this.flows.get(t.flow);
    if (!f) return null;
    return advance(f.steps, t) ? to : this.returned();
  }

  returned() {
    const to = this.stack.map(copy);
    to.pop();
    const t = to[to.length - 1];
    if (!t || !this.flows.has(t.flow)) return null;
    leave(this.flows.get(t.flow).steps, t);
    return to;
  }

  next() { return this.go(this.onward()); }
  hasNext() { return !!this.onward(); }
  previous() {
    if (!this.back.length) return false;
    this.stack = this.back.pop();
    return true;
  }
  hasPrevious() { return this.back.length > 0; }

  // Takes a path of the step it's at, or of one it's on a path of.
  take(id) { return this.go(this.onto(id)); }

  onto(id) {
    const to = this.stack.map(copy);
    const t = to[to.length - 1];
    const steps = this.flows.get(t.flow)?.steps;
    const f = steps && findPath(steps, id);
    if (!f) return null;
    const s = list(steps, f.way)[f.at];
    const p = s.paths[f.path];
    if (s.id !== t.at) {
      const on = around(steps, t.at).find((a) => a.step.id === s.id);
      if (!on) return null;
      t.seen.add(on.path.id);
    }
    t.chosen.set(s.id, p.id);
    if (p.steps.length) {
      land(t, p.steps[0]);
    } else {
      t.seen.add(p.id);
      t.at = s.id;
      if (s.kind === 'alternate' && !leave(steps, t)) return this.returned();
    }
    return to;
  }

  // The parallel step it's at, or on a path of.
  parallel() {
    const s = this.step;
    if (s && s.kind === 'parallel') return s;
    const l = around(this.steps, this.at).map((a) => a.step).filter((x) => x.kind === 'parallel');
    return l.length ? l[l.length - 1] : null;
  }

  // Leaves the parallel paths, and goes on with what comes after them.
  rejoin() {
    const p = this.parallel();
    if (!p) return false;
    const to = this.stack.map(copy);
    const t = to[to.length - 1];
    t.at = p.id;
    return this.go(leave(this.steps, t) ? to : this.returned());
  }

  // The flow that the step it's at leads to, or why it can't be followed.
  leadsTo() {
    const s = this.step;
    if (!s || s.kind !== 'subflow' || !s.flow) return { why: 'unset' };
    if (this.stack.some((t) => t.flow === s.flow)) return { why: 'within' };
    const f = this.flows.get(s.flow);
    if (!f) return { why: 'gone' };
    return f.steps.length ? { flow: f } : { why: 'empty' };
  }

  follow() {
    const { flow } = this.leadsTo();
    return this.go(flow ? [...this.stack.map(copy), start(this.flows, flow.id)] : null);
  }

  comeBack() { return this.go(this.returned()); }

  // Goes to any step. Going back from there leads through the steps before it.
  jump(id) {
    const steps = this.steps;
    if (!stepOf(steps, id)) return false;
    const t = start(this.flows, this.flow);
    t.chosen = new Map(this.now.chosen);
    around(steps, id).forEach((a) => t.chosen.set(a.step.id, a.path.id));
    const outer = this.stack.slice(0, -1);
    const withIt = () => [...outer.map(copy), copy(t)];
    let entered = 0;
    this.back.forEach((b, i) => { if (b.length < this.stack.length) entered = i + 1; });
    this.back.length = entered;
    for (let i = all(steps).length; i > 0 && t.at !== id; i--) {
      this.back.push(withIt());
      if (!advance(steps, t)) break;
    }
    t.at = id;
    this.stack = withIt();
    return true;
  }
}
