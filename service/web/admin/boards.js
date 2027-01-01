// The boards of an organization, and the page of one of them: what they're called, whom they're for, and links to them. What's drawn on them is
// for the app, here only pictures of it are shown.
'use strict';

const boardInApp = id => `excalipanel://open?server=${encodeURIComponent(about.address || location.origin)}&board=${encodeURIComponent(id)}`;

/** A picture of a board, as it's shown in the colors that the page has. Nothing if there's nothing on it. */
function boardPicture(b) {
  const dark = matchMedia('(prefers-color-scheme: dark)').matches;
  const i = h('img', { src: `/api/boards/${b.id}/picture?${dark ? 'dark&' : ''}at=${b.revision}`, alt: '', loading: 'lazy' });
  i.addEventListener('error', () => i.remove());
  return h('div', { class: 'board' }, i);
}

const openBoard = (b, main) => [
  about.editor && h('a', { class: 'button' + (main ? ' main' : ''), href: '/edit/board/' + b.id, 'aria-label': `Open ${b.name} in the browser` }, 'Open in the browser'),
  h('a', { class: 'button' + (main && !about.editor ? ' main' : ''), href: boardInApp(b.id), 'aria-label': `Open ${b.name} in the app` }, 'Open in the app'),
];

/** The name and the folder of a board, and where it is. */
function boardFields(b, landscapes, folders) {
  const name = h('input', { required: true, maxLength: 120, value: b.name || '' });
  const folder = h('input', { maxLength: 200, value: b.folder || '', list: 'folders', placeholder: 'Workshops / Spring' });
  const places = [['', 'Beside the landscapes'], ...landscapes.filter(l => l.access === 'edit' || l.id === b.landscape).map(l => [l.id, 'In ' + l.name])];
  const where = pick(places, b.landscape || '');
  return [[field('Name', name), field('Folder', folder, 'It can be empty. With a / between them, folders are in others.'), h('datalist', { id: 'folders' }, folders.map(f => h('option', { value: f }))),
    field('Where it is', where, 'In a landscape it’s for whoever may see that. Beside them it’s for whoever may see all landscapes.')],
  () => ({ name: name.value, folder: folder.value, landscape: where.value })];
}

function readDrawing(f) {
  return f.text().then(t => {
    try {
      return JSON.parse(t);
    } catch {
      throw new Error(`${f.name} isn’t an Excalidraw drawing.`);
    }
  });
}

async function boardsPage({ o, to, isAdmin }) {
  const [boards, gone, landscapes] = await Promise.all([get(to + '/boards'), o.role === 'viewer' ? [] : get(to + '/boards?deleted'), get(to + '/landscapes')]);
  const folders = [...new Set(boards.map(b => b.folder).filter(Boolean))].sort((a, b) => a.localeCompare(b));
  const landscape = b => (landscapes.find(l => l.id === b.landscape) || {}).name;
  const make = file => {
    const [inside, read] = boardFields({ name: file ? file.name.replace(/\.(excalidraw|json)$/i, '') : '' }, landscapes, folders), request = newId();
    const closed = check('Only for me at first, and for admins', false, 'You can name others once it’s there.');
    ask(file ? `Put ${file.name} here as a board` : 'New board', [...inside, closed], 'Make it', async () => {
      const drawing = file && await readDrawing(file);
      const b = await api('POST', to + '/boards', { request, ...read(), landscape: read().landscape || null, closed: closed.input.checked, drawing });
      location.href = '/boards/' + b.id;
    });
  };
  const upload = h('input', { type: 'file', accept: '.excalidraw,.json', hidden: true, onchange: () => { if (upload.files[0]) make(upload.files[0]); upload.value = ''; } });
  const card = b => h('li', { class: 'card' }, h('a', { href: '/boards/' + b.id, tabIndex: -1, 'aria-hidden': 'true' }, boardPicture(b)),
    h('div', {}, h('h3', {}, h('a', { href: '/boards/' + b.id }, b.name)),
      h('p', { class: 'weak' }, [landscape(b) && `In ${landscape(b)}`, b.closed && 'Only for some', b.access === 'view' && 'Only to look at'].filter(Boolean).join('. ') || 'For all who see the landscapes'),
      h('p', { class: 'weak' }, `Changed ${within(when(b.changed))} by ${b.changedBy || 'somebody'}`)),
    h('div', { class: 'row' }, openBoard(b)));
  const search = h('input', { type: 'search', oninput: () => show() });
  const box = h('div', {});
  const show = () => {
    const wanted = search.value.trim().toLowerCase();
    const fits = boards.filter(b => `${b.name} ${b.folder} ${landscape(b) || ''}`.toLowerCase().includes(wanted));
    const groups = [...folders, ''].map(f => [f, fits.filter(b => b.folder === f)]).filter(g => g[1].length > 0);
    box.replaceChildren(...(groups.length === 0 ? [nothing(boards.length === 0 ? 'No boards yet. A board is a free drawing that several people draw on at once, and that can become objects of a landscape later.' : 'None is called that.')]
      : groups.map(([f, all]) => h('section', { 'aria-label': f || 'In no folder' }, folders.length > 0 && h('h3', {}, f || 'In no folder'), h('ul', { class: 'boards' }, all.map(card))))));
  };
  show();
  return [h('section', { 'aria-label': 'Boards' }, h('div', { class: 'head' }, h('h2', {}, 'Boards'), o.role !== 'viewer' && h('div', { class: 'row' }, upload, act('Upload a drawing…', {}, () => upload.click()), act('New board…', { class: 'main' }, () => make()))),
    boards.length > 0 && field('Search', search), box),
  gone.length > 0 && h('details', {}, h('summary', {}, `Deleted (${gone.length})`), h('p', { class: 'weak' }, 'Each is gone for good 30 days after it was deleted.'), h('ul', { class: 'list' }, gone.map(b => h('li', {},
    h('div', { class: 'what' }, h('span', {}, b.name), h('p', { class: 'weak' }, `Deleted ${within(when(b.deleted))}`)), act('Have it back', { 'aria-label': `Have ${b.name} back` }, async () => { await api('POST', `/boards/${b.id}/restore`, {}); await render(); say(`${b.name} is back`); })))))];
}

async function boardPage(id) {
  const b = await get('/boards/' + id);
  const o = me.organizations.find(x => x.id === b.organization) || { id: b.organization, name: '', role: 'viewer' };
  const may = w => b.may.includes(w);
  const [landscapes, boards] = await Promise.all([get(`/organizations/${o.id}/landscapes`), get(`/organizations/${o.id}/boards`)]);
  const l = landscapes.find(x => x.id === b.landscape);
  const folders = [...new Set(boards.map(x => x.folder).filter(Boolean))];
  show(b.name, h('div', {}, h('p', {}, h('a', { href: `/o/${o.id}/boards` }, `Boards of ${o.name}`), b.folder && ` / ${b.folder}`), h('h1', {}, b.name)),
    h('p', {}, `${may('change') ? 'You can draw on it' : 'You can look at it'}. ${l ? `It’s in the landscape ${l.name}. ` : ''}Made by ${b.madeBy || 'somebody'}, changed ${within(when(b.changed))}${b.changedBy ? ` by ${b.changedBy}` : ''}.`),
    h('a', { href: about.editor ? '/edit/board/' + b.id : boardInApp(b.id), 'aria-label': `Open ${b.name}`, class: 'large' }, boardPicture(b)),
    h('section', { 'aria-label': 'What to do' }, h('div', { class: 'row' }, openBoard(b, true),
      may('change') && act('Change…', {}, () => {
        const [inside, read] = boardFields(b, landscapes, folders);
        ask(`Change ${b.name}`, inside, 'Save', async () => {
          const v = read();
          if (v.landscape === (b.landscape || '')) delete v.landscape;
          await api('PATCH', '/boards/' + id, v);
          await render();
        });
      }),
      o.role !== 'viewer' && act('Make a copy…', {}, () => {
        const [inside, read] = boardFields({ ...b, name: b.name + ' copy', landscape: l && l.access === 'edit' ? b.landscape : '' }, landscapes, folders), request = newId();
        ask(`Copy ${b.name}`, [h('p', {}, 'A board of its own with all that’s on this one now. Links to this one don’t show it.'), ...inside], 'Copy it', async () => {
          const v = read();
          const n = await api('POST', `/organizations/${o.id}/boards`, { request, from: id, ...v, landscape: v.landscape || null, closed: b.closed });
          location.href = '/boards/' + n.id;
        });
      }),
      h('a', { class: 'button', href: `/api/boards/${id}/file`, download: b.name + '.excalidraw' }, 'Download it'),
      may('manage') && act('Delete…', { class: 'danger' }, () => ask(`Delete ${b.name}?`, h('p', {}, 'Nobody can open it any more, and links to it show nothing. For 30 days you can have it back from the list of boards.'), 'Delete', async () => { await api('DELETE', '/boards/' + id); location.href = `/o/${o.id}/boards`; }, true)))),
    may('manage') && await boardAccess(b, o, l),
    may('share') && await boardLinks(b));
}

async function boardAccess(b, o, l) {
  const at = `/boards/${b.id}/access`;
  const [v, teams, people] = await Promise.all([get(at), get(`/organizations/${o.id}/teams`), get(`/organizations/${o.id}/people`)]);
  const set = async what => { await api('PUT', at, what); await render(); };
  const closed = check('Only for those who are named here, and for admins', v.closed, l ? `Else it’s for whoever may see ${l.name}, with what they may do there.` : 'Else it’s for whoever may see all landscapes, with what they may do there.', on => set({ closed: on }).catch(async e => { await render(); failed(e); }));
  const rest = people.filter(p => p.role !== 'admin' && !v.people.some(x => x.user === p.user && x.why.some(r => r.by === 'own')));
  const add = pick([['', 'Name somebody…'], ...rest.map(p => [p.user, p.name])], '', { 'aria-label': 'Name somebody', onchange: () => set({ people: { [add.value]: 'view' } }).catch(failed) });
  const own = v.people.filter(p => p.why.some(r => r.by === 'own'));
  const maker = p => p.name === b.madeBy && p.why.some(r => r.by === 'own' && r.access === 'edit');
  return accessPart('Who it’s for', v, teams, (team, access) => set({ teams: { [team]: access } }), [closed, h('h3', {}, 'Named'), own.length === 0 && h('p', { class: 'weak' }, 'Nobody by themselves.'),
    h('ul', { class: 'given' }, own.map(p => {
      const has = p.why.find(r => r.by === 'own').access;
      const s = pick([['view', 'View'], ['edit', 'Edit'], ['none', 'Nothing'], ['-', 'As if not named']], has, { 'aria-label': `What ${p.name} may do`, onchange: () => set({ people: { [p.user]: s.value === '-' ? null : s.value } }).catch(async e => { await render(); failed(e); }) });
      return h('li', {}, h('span', {}, p.name), maker(p) ? h('span', { class: 'weak' }, 'Made it') : s);
    })), rest.length > 0 && h('div', { class: 'row' }, add)]);
}

async function boardLinks(b) {
  const at = `/boards/${b.id}/links`;
  const { on, links } = await get(at);
  const fields = k => {
    const name = h('input', { maxLength: 120, value: k.name || '' });
    const password = h('input', { type: 'password', autocomplete: 'new-password', placeholder: k.password ? 'As it is' : 'None' });
    const ends = h('input', { type: 'date', value: k.ends ? new Date(k.ends).toISOString().slice(0, 10) : '' });
    return [[field('Name', name, 'Only for you, to tell links apart.'), field('Password', password, 'At least 8 letters or signs. Tell it in another way than the link.'), field('Ends after', ends, 'It can be empty.')],
      () => ({ name: name.value, password: password.value, ends: ends.value ? new Date(ends.value + 'T23:59:59').getTime() : null })];
  };
  const state = { works: ['Works', 'good'], ended: ['Over', 'bad'], off: ['Turned off', 'bad'] };
  return h('section', { 'aria-label': 'Links' }, h('div', { class: 'head' }, h('h2', {}, 'Links for others'), on && act('New link…', {}, () => {
    const [inside, read] = fields({});
    ask('New link', [h('p', {}, 'Whoever has it can look at this board without an account, and sees each change. They see nothing else, and objects of landscapes have no names there.'), ...inside], 'Make it', async () => {
      const v = read();
      const r = await api('POST', at, { name: v.name, password: v.password || null, ends: v.ends });
      await render();
      setTimeout(() => ask('The link', [h('p', {}, 'It’s shown this once. If it’s lost, make another one.'), toCopy('Address', r.address)], 'Done', () => {}));
    });
  })),
  !on && h('p', { class: 'weak' }, 'There can’t be links in this organization, unless an admin turns them on in its settings.'),
  links.length === 0 ? on && nothing('Nobody has a link to this board.') : h('ul', { class: 'list' }, links.map(k => h('li', {},
    h('div', { class: 'what' }, h('span', {}, k.name), h('p', { class: 'weak' }, [`Made by ${k.madeBy || 'somebody'} ${within(when(k.created))}`, k.password && 'with a password', k.ends && `until ${day(k.ends)}`].filter(Boolean).join(', '))), mark(...state[k.state]),
    act('Change…', { 'aria-label': `Change ${k.name}` }, () => {
      const [inside, read] = fields(k);
      const none = k.password && check('Without a password from now on', false);
      ask(`Change ${k.name}`, [...inside, none].filter(Boolean), 'Save', async () => {
        const v = read(), c = { name: v.name || k.name, ends: v.ends };
        if (none && none.input.checked) c.password = null; else if (v.password) c.password = v.password;
        await api('PATCH', `${at}/${k.id}`, c);
        await render();
      });
    }),
    act('Revoke…', { class: 'danger', 'aria-label': `Revoke ${k.name}` }, () => ask(`Revoke ${k.name}?`, h('p', {}, 'Whoever has it sees nothing any more, at once and for good.'), 'Revoke', async () => { await api('DELETE', `${at}/${k.id}`); await render(); }, true))))));
}
