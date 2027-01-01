// Making elements out of what was sent. Texts only ever become text, so nothing in them can do anything.

export function el(tag, props = {}, ...children) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props || {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v);
    else if (k === 'class') e.className = v;
    else e.setAttribute(k, v === true ? '' : v);
  }
  e.append(...children.flat(9).filter((c) => c !== null && c !== undefined && c !== false));
  return e;
}

const NS = 'http://www.w3.org/2000/svg';

export function svg(tag, props = {}, ...children) {
  const e = document.createElementNS(NS, tag);
  for (const [k, v] of Object.entries(props)) if (v !== undefined && v !== null && v !== false) e.setAttribute(k, v);
  e.append(...children);
  return e;
}

const ICONS = {
  menu: 'M4 7h16M4 12h16M4 17h16',
  close: 'M6 6l12 12M18 6L6 18',
  next: 'M9 5l7 7-7 7',
  back: 'M15 5l-7 7 7 7',
  into: 'M5 12h13M12 6l6 6-6 6',
  plus: 'M12 5v14M5 12h14',
  minus: 'M5 12h14',
  fit: 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5',
  flow: 'M6 5v9a4 4 0 0 0 4 4h8M14 14l4 4-4 4M6 5m-2 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0',
  play: 'M8 5l11 7-11 7z',
  filter: 'M4 5h16l-6 8v6l-4-2v-4z',
  share: 'M10 14l10-10M14 4h6v6M18 14v6H4V6h6',
  dashboard: 'M4 4h7v9H4zM14 4h6v5h-6zM14 12h6v8h-6zM4 16h7v4H4z',
  link: 'M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1',
  moon: 'M20 14.5A8 8 0 0 1 9.5 4 8 8 0 1 0 20 14.5z',
  diagram: 'M4 5h7v5H4zM13 14h7v5h-7zM7.500 10v6.500H13',
  eye: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12zM12 12m-3 0a3 3 0 1 0 6 0a3 3 0 1 0-6 0',
  actor: 'M12 8m-3.500 0a3.500 3.500 0 1 0 7 0a3.500 3.500 0 1 0-7 0M5 20c0-4 3-6.500 7-6.500s7 2.500 7 6.500z',
  system: 'M4 4h16v16H4zM9 9h6v6H9z',
  app: 'M3 5h18v14H3zM3 9.500h18',
  store: 'M5 6c0-3 14-3 14 0v12c0 3-14 3-14 0zM5 6c0 3 14 3 14 0',
  component: 'M8 4h12v16H8zM4 8h7v3H4zM4 13h7v3H4z',
  code: 'M9 7l-5 5 5 5M15 7l5 5-5 5',
  node: 'M12 3l8 4.500v9L12 21l-8-4.500v-9zM4 7.500l8 4.500 8-4.500M12 12v9',
  infrastructure: 'M12 3l7 3v5c0 5-3 8-7 10-4-2-7-5-7-10V6zM12 8v5M12 16v.500',
  instance: 'M4 7h13v13H4zM8 7V4h12v12h-3',
  group: 'M4 4h3M10 4h4M17 4h3v3M20 10v4M20 17v3h-3M14 20h-4M7 20H4v-3M4 14v-4M4 7V4',
  document: 'M6 3h8l5 5v13H6zM14 3v5h5M9 13h7M9 17h5',
  contract: 'M5 4h14v16H5zM9 9l-2 3 2 3M15 9l2 3-2 3',
  channel: 'M3 8h18v8H3zM8 8v8M13 8v8M18 8v8',
  domain: 'M12 12m-8.500 0a8.500 8.500 0 1 0 17 0a8.500 8.500 0 1 0-17 0M3.500 12h17M12 3.500c5 5 5 12 0 17c-5-5-5-12 0-17',
};

export function icon(name, size = 18) {
  const i = svg('svg', { viewBox: '0 0 24 24', width: size, height: size, 'aria-hidden': 'true', class: 'icon' });
  i.append(svg('path', { d: ICONS[name] || ICONS.system }));
  return i;
}

export function button(label, props = {}, ...children) {
  return el('button', { type: 'button', 'aria-label': children.length ? undefined : label, title: children.length ? undefined : label, ...props }, ...(children.length ? children : [label]));
}

export function iconButton(label, name, props = {}) {
  return el('button', { type: 'button', 'aria-label': label, title: label, ...props, class: 'round ' + (props.class || '') }, icon(name));
}

const isWeb = (u) => /^https?:\/\//i.test(u);

export function outside(url, ...children) {
  // that it was looked at from here isn't told
  return isWeb(url) ? el('a', { href: url, target: '_blank', rel: 'noopener noreferrer nofollow' }, ...children) : el('span', {}, ...children);
}

// What a name in a text leads to, and what an attached file is shown as. The page says what these do.
export const ways = { go: () => {}, file: (id, name) => document.createTextNode(name) };

function spans(list) {
  return list.map((s) => {
    let e = document.createTextNode(s.text);
    const parts = s.text.split('\n');
    if (parts.length > 1) e = el('span', {}, parts.flatMap((p, i) => (i ? [el('br'), p] : [p])));
    if (s.code) e = el('code', {}, e);
    if (s.struck) e = el('s', {}, e);
    if (s.emphasis) e = el('em', {}, e);
    if (s.strong) e = el('strong', {}, e);
    // it breaks over lines like the words around it, which a button doesn't
    if (s.to) return el('a', { href: '#', onclick: (x) => { x.preventDefault(); ways.go(...s.to); } }, e);
    if (s.file) return ways.file(s.file, s.text);
    return s.link ? outside(s.link, e) : e;
  });
}

// A description, out of the pieces that the server made of it.
export function blocks(list) {
  return list.map((b) => {
    switch (b.block) {
      case 'heading': return el('h' + Math.min(6, b.level + 3), {}, spans(b.text));
      case 'paragraph': return el('p', {}, spans(b.text));
      case 'quote': return el('blockquote', {}, blocks(b.inside));
      case 'list': return el(b.first === null ? 'ul' : 'ol', { start: b.first ?? undefined }, b.items.map((i) => el('li', {}, blocks(i))));
      case 'code': return el('pre', { tabindex: 0 }, el('code', {}, b.code));
      default: return el('hr');
    }
  });
}

const STEPS = { introduction: 'Introduction', information: 'Information', conclusion: 'Conclusion', process: 'Process', alternate: 'Choice of paths', parallel: 'Parallel paths', subflow: 'Another flow' };
export const stepWord = (s) => (s.kind === 'message' ? (s.response ? 'Response' : 'Message') : STEPS[s.kind]);

// A step by its title, or else by what it's about.
export function stepName(s) {
  if (s.title) return s.title;
  if (s.kind === 'message' && s.who.length === 2) return s.along ? `${s.who[0]} to ${s.who[1]}: ${s.along}` : `${s.who[0]} to ${s.who[1]}`;
  if (s.kind === 'process' && s.who.length) return s.who[0];
  return stepWord(s);
}

export const statusWord = { live: 'Live', future: 'Future', deprecated: 'Deprecated', removed: 'Removed' };
export const day = (t) => new Date(t).toLocaleDateString('en-GB', { year: 'numeric', month: 'long', day: 'numeric' });
