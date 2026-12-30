// What a page has in its frame at first: only a picture. The rest is loaded once somebody clicks on it.

import { parsePicture } from './canvas.js';
import { button, el, icon } from './words.js';

const base = new URL('../view/' + location.pathname.split('/').pop(), location.href);
const asked = new URLSearchParams(location.hash.slice(1));
const cover = document.getElementById('cover');
const words = document.getElementById('words');

const dark = asked.get('c') ? asked.get('c') === 'dark' : matchMedia('(prefers-color-scheme: dark)').matches;
document.documentElement.dataset.theme = dark ? 'dark' : 'light';

const get = (path) => fetch(base.pathname + path, { credentials: 'omit', cache: 'no-store' });
const inTab = () => el('a', { href: base.href + location.hash, target: '_blank', rel: 'noopener', class: 'button' }, 'Open in a tab');
// it stays in the frame, and has nothing to do with the page around it
const open = () => location.replace(base.href + location.hash);

function offer(title, about, label) {
  words.replaceChildren(el('strong', {}, title), ...(about ? [el('br'), about] : []));
  cover.append(el('div', { class: 'row' }, button(label, { class: 'first', onclick: open }, icon('play'), label), inTab()));
}

async function begin() {
  const r = await get('/about');
  const a = await r.json();
  if (r.status === 401 && a.error === 'sso') {
    // nobody signs in inside of another page
    words.replaceChildren(el('strong', {}, 'Sign in to look at this diagram'));
    return cover.append(el('div', { class: 'row' }, inTab()));
  }
  if (r.status === 401) return offer('This diagram needs a password', '', 'Enter it here');
  if (!r.ok) {
    words.textContent = a.message;
    return;
  }
  const label = a.label ? (a.label.kind === 'version' ? `Version “${a.label.name}”` : `Proposal “${a.label.name}”`) : '';
  document.title = a.title;
  offer(a.title, label, a.what === 'flow' || asked.get('f') ? 'Show and play it' : 'Look around in it');
  const d = asked.get('d') || a.start.diagram;
  if (!d) return;
  const p = await get(`/diagrams/${encodeURIComponent(d)}${dark ? '?dark' : ''}`);
  if (!p.ok) return;
  const { root, box, fill } = parsePicture(await p.text());
  root.setAttribute('viewBox', `0 0 ${box.width} ${box.height}`);
  root.removeAttribute('width');
  root.removeAttribute('height');
  // links in it are only for later
  root.querySelectorAll('a').forEach((x) => x.removeAttribute('href'));
  document.getElementById('picture').style.background = fill;
  document.getElementById('picture').append(root);
}

begin().catch(() => {
  words.textContent = 'The server can’t be reached now. Try it again later.';
});
