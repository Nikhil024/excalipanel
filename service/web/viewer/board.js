// A board for whoever has a link to it: one picture, which is drawn by the server and comes again when somebody changed something. Nothing else of
// the board is ever asked for, and nothing of it can be changed from here.

const at = (id) => document.getElementById(id);
const here = location.pathname.replace(/\/$/, '');
const KEPT = `excalipanel-link ${here}`;
const view = { x: 0, y: 0, scale: 1, moved: false };
let session = null;
let dark = matchMedia('(prefers-color-scheme: dark)').matches;
let shown = null;

try {
  session = sessionStorage.getItem(KEPT);
} catch {
  // it's asked for again then
}

function remember(s) {
  session = s;
  try {
    sessionStorage.setItem(KEPT, s);
  } catch {
    // as above
  }
}

async function ask(path, options = {}) {
  const headers = { ...options.headers };
  if (session) headers['X-Excalipanel-Link'] = session;
  const r = await fetch(here + path, { ...options, headers, cache: 'no-store' });
  if (r.ok) return r;
  const v = await r.json().catch(() => ({}));
  throw Object.assign(new Error(v.message ?? 'The server can’t be reached just now.'), { word: v.error });
}

function message(...parts) {
  document.body.classList.add('waiting');
  document.querySelector('header').hidden = true;
  document.querySelector('main').hidden = true;
  at('message').hidden = false;
  at('message').replaceChildren(...parts);
}

function text(tag, s) {
  const e = document.createElement(tag);
  e.textContent = s;
  return e;
}

// --------------------------------------------------------------------------- the picture

function put() {
  at('picture').style.transform = `translate(${view.x}px, ${view.y}px) scale(${view.scale})`;
}

function fit() {
  const [b, p] = [at('board'), at('picture')];
  if (!p.naturalWidth) return;
  view.scale = Math.min(b.clientWidth / p.naturalWidth, b.clientHeight / p.naturalHeight, 1.5);
  view.x = (b.clientWidth - p.naturalWidth * view.scale) / 2;
  view.y = (b.clientHeight - p.naturalHeight * view.scale) / 2;
  view.moved = false;
  put();
}

function zoom(by, x = at('board').clientWidth / 2, y = at('board').clientHeight / 2) {
  const scale = Math.min(Math.max(view.scale * by, 0.05), 12);
  view.x = x - (x - view.x) * (scale / view.scale);
  view.y = y - (y - view.y) * (scale / view.scale);
  view.scale = scale;
  view.moved = true;
  put();
}

function move(x, y) {
  view.x += x;
  view.y += y;
  view.moved = true;
  put();
}

async function draw() {
  const svg = await (await ask(`/picture${dark ? '?dark' : ''}`)).blob();
  const url = URL.createObjectURL(svg);
  const p = at('picture');
  await new Promise((done, no) => {
    p.onload = done;
    p.onerror = () => no(new Error('The picture can’t be shown by this browser.'));
    p.src = url;
  });
  if (shown) URL.revokeObjectURL(shown);
  shown = url;
  document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  if (view.moved) put(); else fit();
}

// -------------------------------------------------------------------------------- what happens

function hands() {
  const b = at('board');
  const fingers = new Map();
  b.addEventListener('pointerdown', (e) => {
    fingers.set(e.pointerId, e);
    b.setPointerCapture(e.pointerId);
    b.classList.add('held');
  });
  b.addEventListener('pointermove', (e) => {
    const was = fingers.get(e.pointerId);
    if (!was) return;
    const other = [...fingers.values()].find((f) => f.pointerId !== e.pointerId);
    if (other) {
      const far = (a) => Math.hypot(a.clientX - other.clientX, a.clientY - other.clientY);
      const r = b.getBoundingClientRect();
      if (far(was) > 10) zoom(far(e) / far(was), (e.clientX + other.clientX) / 2 - r.left, (e.clientY + other.clientY) / 2 - r.top);
    } else {
      move(e.clientX - was.clientX, e.clientY - was.clientY);
    }
    fingers.set(e.pointerId, e);
  });
  for (const n of ['pointerup', 'pointercancel']) {
    b.addEventListener(n, (e) => {
      fingers.delete(e.pointerId);
      if (fingers.size === 0) b.classList.remove('held');
    });
  }
  b.addEventListener('wheel', (e) => {
    e.preventDefault();
    const r = b.getBoundingClientRect();
    zoom(Math.exp(-e.deltaY / (e.ctrlKey ? 120 : 480)), e.clientX - r.left, e.clientY - r.top);
  }, { passive: false });
  b.addEventListener('keydown', (e) => {
    const to = { ArrowLeft: () => move(60, 0), ArrowRight: () => move(-60, 0), ArrowUp: () => move(0, 60), ArrowDown: () => move(0, -60), '+': () => zoom(1.25), '=': () => zoom(1.25), '-': () => zoom(0.8), 0: fit }[e.key];
    if (to && !e.ctrlKey && !e.metaKey && !e.altKey) {
      e.preventDefault();
      to();
    }
  });
  at('in').addEventListener('click', () => zoom(1.25));
  at('out').addEventListener('click', () => zoom(0.8));
  at('fit').addEventListener('click', fit);
  at('dark').addEventListener('click', () => {
    dark = !dark;
    at('dark').setAttribute('aria-pressed', dark);
    draw().catch(shut);
  });
  addEventListener('resize', () => view.moved || fit());
}

/** Listens until there's nothing to be seen any more. `EventSource` can't send the session along. */
async function listen() {
  for (;;) {
    try {
      const r = (await ask('/events')).body.getReader();
      const read = new TextDecoder();
      let had = '';
      for (;;) {
        const { done, value } = await r.read();
        if (done) break;
        had += read.decode(value, { stream: true });
        const all = had.split('\n\n');
        had = all.pop();
        for (const one of all) {
          const name = /^event: ?(.*)$/m.exec(one)?.[1];
          if (name === 'closed') return begin();
          if (name === 'changed') {
            await draw();
            at('said').textContent = 'The board was changed';
          }
        }
      }
    } catch (e) {
      if (e.word) return shut(e);
    }
    await new Promise((done) => setTimeout(done, 3000));
    // it may have been changed meanwhile
    await draw().catch(() => {});
  }
}

function password(wrong) {
  const form = document.createElement('form');
  const label = text('label', 'This board needs a password');
  const input = document.createElement('input');
  Object.assign(input, { type: 'password', id: 'password', autocomplete: 'off', required: true });
  label.htmlFor = 'password';
  const b = text('button', 'Show it');
  b.className = 'first';
  const row = document.createElement('div');
  row.className = 'row';
  row.append(input, b);
  form.append(label, row);
  if (wrong) form.append(Object.assign(text('p', wrong), { className: 'bad', role: 'alert' }));
  form.addEventListener('submit', async (e) => {
    e.preventDefault();
    b.disabled = true;
    try {
      const r = await ask('/password', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ password: input.value }) });
      remember((await r.json()).session);
      await begin();
    } catch (x) {
      password(x.message);
    }
  });
  message(form);
  input.focus();
}

function shut(e) {
  if (e.word === 'password') return password();
  if (e.word === 'sso') {
    const a = text('a', 'Sign in');
    a.className = 'button';
    a.href = `${here}/sso`;
    return message(text('p', e.message), a);
  }
  message(text('p', e.message));
}

let begun = false;
async function begin() {
  const came = /^#sso=([\w-]+)$/.exec(location.hash)?.[1];
  if (came) {
    history.replaceState(null, '', here);
    try {
      remember((await (await ask('/sso', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ code: came }) })).json()).session);
    } catch {
      // it's asked for again below
    }
  }
  try {
    const about = await (await ask('/about')).json();
    document.title = at('title').textContent = about.name;
    at('picture').alt = `A picture of ${about.name}`;
    document.querySelector('header').hidden = false;
    document.querySelector('main').hidden = false;
    at('message').hidden = true;
    document.body.classList.remove('waiting');
    at('dark').setAttribute('aria-pressed', dark);
    if (!begun) hands();
    begun = true;
    await draw();
    await listen();
  } catch (e) {
    shut(e);
  }
}
begin();
