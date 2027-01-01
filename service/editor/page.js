// What the app can't do by itself in a page. It's asked for by src/web/mod.rs, which gets what comes of it from editor.js.

const SETTINGS = "excalipanel-settings";
/** What keys of AI services are remembered under, if somebody wants that. Signing out on the pages of the server forgets them. */
const KEY = "excalipanel-key ";
/** What's told to the app, once it's there. */
export const app = {};

/** What was copied last, while the browser asks for it. */
let copied = null;

export function choose(endings, several) {
  const i = document.createElement("input");
  i.type = "file";
  i.accept = endings;
  i.multiple = several;
  i.hidden = true;
  const done = async () => {
    const files = [...(i.files ?? [])];
    i.remove();
    const read = await Promise.all(files.map(async (f) => new Uint8Array(await f.arrayBuffer())));
    app.chosen(files.map((f) => f.name), read);
  };
  i.addEventListener("change", done);
  i.addEventListener("cancel", done);
  document.body.append(i);
  i.click();
}

export function save(name, bytes) {
  const url = URL.createObjectURL(new Blob([bytes]));
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/** While somebody presses the keys for it, the browser asks what to copy, and takes that everywhere. Else it only lets pages with https. */
export function copy(text) {
  if (copied) {
    copied.text = text;
    return;
  }
  if (navigator.clipboard) {
    navigator.clipboard.writeText(text).catch(() => ask(text));
  } else {
    ask(text);
  }
}

function give(e) {
  if (copied?.text != null) {
    e.clipboardData.setData("text/plain", copied.text);
    e.preventDefault();
  }
  copied = null;
}

/** Has the browser ask for it, which isn't about what's selected in the app then. */
function ask(text) {
  copied = { text, known: true };
  document.execCommand("copy");
  copied = null;
}

export function can_copy_pictures() {
  return Boolean(navigator.clipboard?.write);
}

export function listen() {
  // before the app hears of it, and after
  const first = (e) => {
    if (copied?.known) {
      e.stopImmediatePropagation();
      give(e);
    } else {
      copied = { text: null };
    }
  };
  document.addEventListener("copy", first, true);
  document.addEventListener("cut", first, true);
  window.addEventListener("copy", give);
  window.addEventListener("cut", give);
}

export async function paste(plain) {
  try {
    if (!plain) {
      for (const i of await navigator.clipboard.read()) {
        const type = i.types.find((t) => t.startsWith("image/"));
        if (type && !i.types.includes("text/plain")) {
          app.picture(new Uint8Array(await (await i.getType(type)).arrayBuffer()));
          return;
        }
      }
    }
    app.pasted(await navigator.clipboard.readText(), plain);
  } catch {
    app.cannot_paste();
  }
}

export function open_outside(address) {
  window.open(address, "_blank", "noopener,noreferrer");
}

export function go(path) {
  location.assign(path);
}

export function full_screen(on) {
  if (on && !document.fullscreenElement) {
    document.documentElement.requestFullscreen?.().catch(() => {});
  } else if (!on && document.fullscreenElement) {
    document.exitFullscreen();
  }
}

export function title(text) {
  document.title = text;
}

export function setting() {
  try {
    return localStorage.getItem(SETTINGS) ?? undefined;
  } catch {
    return undefined;
  }
}

export function keep_setting(text) {
  try {
    localStorage.setItem(SETTINGS, text);
  } catch {
    // it's as at first the next time
  }
}

export function key(whose) {
  try {
    return localStorage.getItem(KEY + whose) ?? undefined;
  } catch {
    return undefined;
  }
}

export function keep_key(whose, text) {
  try {
    if (text) localStorage.setItem(KEY + whose, text);
    else localStorage.removeItem(KEY + whose);
  } catch {
    // it's asked for again the next time
  }
}

export function may_ask() {
  return document.querySelector("meta[name=asks]")?.content || undefined;
}
