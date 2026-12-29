// What all operations have in common: signing in, asking again, pages, and what goes wrong.

import type { Fault } from './generated.js';
import { operations } from './generated.js';

export interface Settings {
  /** Where the server is, such as https://diagrams.example.com. */
  address: string;
  /** A key that an admin made. Keep it out of code, and out of browsers. */
  key: string;
  /** How often to ask again if the server can't be reached, is too busy or was asked too much. 3 if it isn't given. */
  tries?: number;
  /** In milliseconds, for each try. 60,000 if it isn't given. */
  patience?: number;
  /** Another way to send requests, such as one that knows a proxy. */
  fetch?: typeof fetch;
}

export interface Looking {
  signal?: AbortSignal;
}

export interface Changing extends Looking {
  /** What `revisionOf` said when you read it. If somebody changed the same since, nothing is done and it fails with `ConflictError`. */
  expectedRevision?: number;
  /** Made up by itself, so that asking again does it once. Give one of your own to have that also after a restart of your program. */
  idempotencyKey?: string;
}

/** What can be sent as a file. */
export type Sent = Uint8Array | string;

type Id = keyof typeof operations;

export interface Call {
  one(id: Id, at: object, body: unknown, options?: Changing): Promise<unknown>;
  all(id: Id, at: object, options?: Looking): AsyncIterable<unknown>;
}

/** The server said no. `error` is for programs, and `message` for people. */
export class ApiError extends Error {
  override name = 'ApiError';
  constructor(readonly status: number, readonly error: string, message: string, readonly details: Partial<Fault> = {}) {
    super(message);
  }
}
/** There's no key, or it doesn't work any more. */
export class SignInError extends ApiError {
  override name = 'SignInError';
}
/** The key can't do this. */
export class NotAllowedError extends ApiError {
  override name = 'NotAllowedError';
}
/** It isn't there, or it isn't for this key. */
export class NotFoundError extends ApiError {
  override name = 'NotFoundError';
}
/** It can't be done as things are. With `error` being `both`, somebody else changed the same. */
export class ConflictError extends ApiError {
  override name = 'ConflictError';
}
/** The model can't be like that. `details.wrong` says what and where. */
export class WrongError extends ApiError {
  override name = 'WrongError';
}
/** Too much was asked for, and waiting didn't help. */
export class TooManyError extends ApiError {
  override name = 'TooManyError';
}
/** The server couldn't be reached, or didn't answer in time. */
export class ConnectionError extends Error {
  override name = 'ConnectionError';
}

const KINDS: Record<number, typeof ApiError> = { 401: SignInError, 403: NotAllowedError, 404: NotFoundError, 409: ConflictError, 410: ConflictError, 422: WrongError, 429: TooManyError };
const revisions = new WeakMap<object, number>();

/** The revision of the landscape that something you got is of, to be sent with a change of it. */
export function revisionOf(got: object): number | undefined {
  return revisions.get(got);
}

const pause = (ms: number, signal?: AbortSignal) => new Promise<void>((done, fail) => {
  const stop = () => { clearTimeout(t); fail(signal!.reason); };
  const t = setTimeout(() => { signal?.removeEventListener('abort', stop); done(); }, ms);
  signal?.addEventListener('abort', stop, { once: true });
});

export function caller(s: Settings): Call {
  const base = new URL(s.address.replace(/\/+$/, '') + '/api/v1');
  const here = ['localhost', '127.0.0.1', '[::1]'].includes(base.hostname);
  if (base.protocol !== 'https:' && !here) throw new TypeError('The address has to begin with https://, as anybody on the way could read the key otherwise');
  if (!s.key) throw new TypeError('There is no key');
  const send = s.fetch ?? fetch;
  const tries = Math.max(1, s.tries ?? 3);

  async function one(id: Id, at: object, body: unknown, options: Changing = {}): Promise<unknown> {
    const o = operations[id];
    const places = new Set<string>();
    const path = o.path.replace(/\{(\w+)\}/g, (_, k: string) => {
      const v = (at as Record<string, unknown>)[k];
      if (typeof v !== 'string' || !v) throw new TypeError(`${k} is missing`);
      places.add(k);
      return encodeURIComponent(v);
    });
    const url = new URL(base.href + path);
    for (const [k, v] of Object.entries(at)) if (!places.has(k) && v !== undefined && v !== null) url.searchParams.set(k, String(v));
    const headers: Record<string, string> = { Authorization: `Bearer ${s.key}` };
    if (o.body) headers['Content-Type'] = o.body;
    if (o.method !== 'GET') headers['Idempotency-Key'] = options.idempotencyKey ?? crypto.randomUUID();
    if (options.expectedRevision !== undefined) headers['Expected-Revision'] = String(options.expectedRevision);
    const sent = !o.body ? undefined : o.body === 'application/json' ? JSON.stringify(body) : (body as string | Uint8Array<ArrayBuffer>);

    for (let n = 1; ; n++) {
      options.signal?.throwIfAborted();
      let r: Response;
      try {
        const late = AbortSignal.timeout(s.patience ?? 60_000);
        const init: RequestInit = { method: o.method, headers, redirect: 'error', signal: options.signal ? AbortSignal.any([options.signal, late]) : late };
        if (sent !== undefined) init.body = sent;
        r = await send(url, init);
        if (r.ok) return await read(r, o.file);
      } catch (e) {
        options.signal?.throwIfAborted();
        if (n >= tries) throw new ConnectionError(`${base.origin} can't be reached`, { cause: e });
        await pause(250 * 2 ** n * (0.5 + Math.random() / 2), options.signal);
        continue;
      }
      // whatever changes something has an Idempotency-Key, so asking again does it once
      const again = r.status === 429 || r.status === 502 || r.status === 503 || r.status === 504;
      const wait = Math.min(Number(r.headers.get('retry-after')) || 0, 120);
      if (again && n < tries) {
        await r.body?.cancel();
        await pause(wait ? wait * 1000 : 250 * 2 ** n, options.signal);
        continue;
      }
      const v = (await r.json().catch(() => null)) as Fault | null;
      const Kind = KINDS[r.status] ?? ApiError;
      throw new Kind(r.status, v?.error ?? 'unknown', v?.message ?? `The server said ${r.status}`, v ?? {});
    }
  }

  async function* all(id: Id, at: object, options: Looking = {}): AsyncIterable<unknown> {
    let cursor: string | undefined;
    do {
      const p = (await one(id, { limit: 200, ...at, cursor }, undefined, options)) as { items: unknown[]; next?: string };
      yield* p.items;
      cursor = p.next;
    } while (cursor);
  }
  return { one, all };
}

async function read(r: Response, file: boolean): Promise<unknown> {
  if (r.status === 204) return undefined;
  const v: unknown = file ? new Uint8Array(await r.arrayBuffer()) : await r.json();
  const revision = r.headers.get('revision');
  if (revision !== null && typeof v === 'object' && v !== null) revisions.set(v, Number(revision));
  return v;
}
