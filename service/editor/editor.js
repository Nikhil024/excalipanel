// Starts the app on its page, and tells it what the browser knows. Nothing here has a say in what somebody may do: the server asks who
// they are each time.
import * as app from "./excalipanel.js";
import { app as told, listen } from "./page.js";

const at = (id) => document.getElementById(id);
// /edit/{landscape}, or /edit/board/{board}
const [, , first, second] = location.pathname.split("/");
const board = first === "board";

function say(text, more) {
  at("message").hidden = false;
  at("text").textContent = text;
  at("more").textContent = more ?? "";
  at("more").hidden = !more;
  at("again").hidden = false;
}

/** The app stopped for good. What wasn't sent yet is gone with it. */
function broken(e) {
  if (!at("again").hidden) return;
  console.error(e);
  at("message").classList.add("over");
  say("Something went wrong here, and the app stopped.", "What the server has is safe. The last thing you did may be missing.");
}

/** Keys that the browser is to keep, even if the app has something for them. Pasting comes by an event of its own. */
const THEIRS = new Set(["F5", "F11", "F12"]);

function keys(e) {
  const command = e.ctrlKey || e.metaKey;
  const pastes = command && !e.altKey && ["c", "v", "x"].includes(e.key.toLowerCase());
  // while a text is written, letters are for that, also those that take Alt on some keyboards
  const writes = e.target instanceof HTMLInputElement && e.key.length === 1 && (!command || e.altKey);
  if (THEIRS.has(e.key) || pastes || writes || e.isComposing) return;
  if (app.takes(e.key, e.code, command, e.altKey, e.shiftKey)) e.preventDefault();
}

async function bytes(f) {
  return new Uint8Array(await f.arrayBuffer());
}

function hear() {
  listen();
  window.addEventListener("keydown", keys, true);
  // alone it would open the menu of the browser
  window.addEventListener("keyup", (e) => e.key === "Alt" && e.preventDefault(), true);
  // text comes to the app by itself
  document.addEventListener("paste", async (e) => {
    const f = [...(e.clipboardData?.files ?? [])].find((f) => f.type.startsWith("image/"));
    if (f && !e.clipboardData.getData("text")) app.picture(await bytes(f));
  });
  document.addEventListener("drop", async (e) => {
    e.preventDefault();
    e.stopImmediatePropagation();
    for (const f of [...(e.dataTransfer?.files ?? [])]) app.dropped(f.name, await bytes(f));
  }, true);
  document.addEventListener("dragover", (e) => e.preventDefault());
  document.addEventListener("visibilitychange", () => document.hidden || app.back());
  window.addEventListener("focus", () => app.back());
  window.addEventListener("online", () => app.back());
  document.addEventListener("fullscreenchange", () => document.fullscreenElement || app.small());
  // it's in the memory of this page only, so the browser asks before that's gone
  window.addEventListener("beforeunload", (e) => app.unsent() > 0 && e.preventDefault());
}

async function begin() {
  const r = await fetch("/api/me", { headers: { "X-Excalipanel": "browser" }, redirect: "error" });
  if (r.status === 401) {
    // the server leads to where one signs in
    return location.reload();
  }
  if (!r.ok) throw new Error(`The server answered with error ${r.status}`);
  const me = await r.json();
  await app.default();
  Object.assign(told, app);
  // only tests have that
  if (app.seen) window.excalipanelSeen = app.seen;
  window.addEventListener("error", (e) => broken(e.error ?? e.message));
  window.addEventListener("unhandledrejection", (e) => broken(e.reason));
  at("app").hidden = false;
  hear();
  const asked = new URLSearchParams(location.search);
  const get = (name) => asked.get(name) ?? undefined;
  await app.start(at("app"), board, board ? second : first, get("thread"), get("object"), get("board"), me.user, me.name, me.email);
  at("message").hidden = true;
  at("app").focus();
}

at("again").addEventListener("click", () => location.reload());
begin().catch((e) => {
  console.error(e);
  const old = typeof WebAssembly !== "object";
  say(old ? "This browser can't run the app." : "The app couldn't be started.", old ? "It has to be able to run WebAssembly." : e?.message ?? String(e));
});
