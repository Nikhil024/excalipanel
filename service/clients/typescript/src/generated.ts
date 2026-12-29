// Made by service/clients/generate.mjs from the description of the API. Changes belong there.

import type { Call, Changing, Looking, Sent } from './client.js';

export type Domain = {
  created?: number;
  description?: string;
  /** What apps that look at code call it, to find it again whatever its name is. */
  handles?: Array<string>;
  id: string;
  name: string;
  order?: number;
  /** The hidden object that all others of the domain are in. */
  root: string;
  updated?: number;
};

export type DomainFields = {
  description?: string | null;
  handles?: Array<string> | null;
  name?: string | null;
  order?: number | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DomainPage = {
  items: Array<Domain>;
  /** Missing at the end. */
  next?: string | null;
};

/** Whether something is there. */
export type Exists = {
  exists: boolean;
};

/** What went wrong. */
export type Fault = {
  /** With `both`: what somebody else changed too since the expected revision. */
  both?: Array<unknown> | null;
  /** For programs: `sign-in`, `not-found`, `not-allowed`, `bad-request`, `conflict`, `wrong`, `both`, `behind`, `too-many` or `broken`. */
  error: string;
  /** For people. It can change. */
  message: string;
  /** With `wrong`: what of the model can't be like this. */
  wrong?: Wrong | null;
};

export type Link = {
  id: string;
  name?: string;
  /** An address or a local path. */
  url: string;
};

export type NewDomain = {
  description?: string;
  handles?: Array<string>;
  id?: string | null;
  name: string;
};

export type NewObject = {
  caption?: string;
  description?: string;
  external?: boolean;
  externalId?: string | null;
  groupParent?: string | null;
  groups?: Array<string>;
  handles?: Array<string>;
  icon?: string | null;
  id?: string | null;
  /** Not `root`, which only comes with a domain. */
  kind: ObjectKind;
  labels?: Record<string, string>;
  links?: Array<Link>;
  locked?: boolean;
  name: string;
  /** What it's in: a domain's root, a system, or an app or store. Without it it's in the first domain. */
  parent?: string | null;
  status?: Status;
  tags?: Array<string>;
  teams?: Array<string>;
  technologies?: Array<string>;
};

/** Something in the model. Where it's shown, and how large, is up to the diagrams. */
export type Object = {
  /** The short text on the diagrams. */
  caption?: string;
  created?: number;
  /** Markdown. */
  description?: string;
  /** The domain of its parent, kept here to have it at hand. */
  domain: string;
  external?: boolean;
  /** What it's called where it was imported from. */
  externalId?: string | null;
  /** The group that a group is in. */
  groupParent?: string | null;
  /** The groups it belongs to, which has nothing to do with `parent`. */
  groups?: Array<string>;
  /** What apps that look at code call it, to find it again whatever its name is. */
  handles?: Array<string>;
  /** The technology whose icon it has. The first one if there's none, or if it's not in `technologies`. */
  icon?: string | null;
  id: string;
  kind: ObjectKind;
  /** What other programs noted about it, under names of their own. */
  labels?: Record<string, string>;
  links?: Array<Link>;
  /** Whether only its teams change it, on a server that knows who's in them. A file is whoever's who has it. */
  locked?: boolean;
  name: string;
  /** What it's part of. Only a root has none. */
  parent?: string | null;
  status?: Status;
  tags?: Array<string>;
  /** Who owns it. Says nothing about what's in it. */
  teams?: Array<string>;
  technologies?: Array<string>;
  updated?: number;
};

/** Lists replace the ones before. Another parent moves it, with all that's in it. */
export type ObjectFields = {
  caption?: string | null;
  description?: string | null;
  external?: boolean | null;
  externalId?: string | null;
  groupParent?: string | null;
  groups?: Array<string> | null;
  handles?: Array<string> | null;
  icon?: string | null;
  labels?: Record<string, string | null> | null;
  links?: Array<Link> | null;
  locked?: boolean | null;
  name?: string | null;
  parent?: string | null;
  status?: Status | null;
  tags?: Array<string> | null;
  teams?: Array<string> | null;
  technologies?: Array<string> | null;
};

export type ObjectKind = "actor" | "system" | "app" | "store" | "component" | "group" | "root";

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ObjectPage = {
  items: Array<Object>;
  /** Missing at the end. */
  next?: string | null;
};

export type Status = "live" | "future" | "deprecated" | "removed";

/** What of a model can't be as it was asked for. */
export type Wrong = {
  /** Such as `missing-reference`, `duplicate-name`, `read-only` or `invalid-field`. */
  code: string;
  field?: string | null;
  /** The record that's wrong. */
  id?: string | null;
  message: string;
};

/** What there is to call, by name. */
export const operations = {
  'domains.create': { method: 'POST', path: '/landscapes/{landscape}/domains', file: false, body: 'application/json' },
  'domains.delete': { method: 'DELETE', path: '/landscapes/{landscape}/domains/{domain}', file: false, body: null },
  'domains.exists': { method: 'GET', path: '/landscapes/{landscape}/domains/{domain}/exists', file: false, body: null },
  'domains.get': { method: 'GET', path: '/landscapes/{landscape}/domains/{domain}', file: false, body: null },
  'domains.list': { method: 'GET', path: '/landscapes/{landscape}/domains', file: false, body: null },
  'domains.update': { method: 'PATCH', path: '/landscapes/{landscape}/domains/{domain}', file: false, body: 'application/json' },
  'objects.create': { method: 'POST', path: '/landscapes/{landscape}/objects', file: false, body: 'application/json' },
  'objects.delete': { method: 'DELETE', path: '/landscapes/{landscape}/objects/{object}', file: false, body: null },
  'objects.get': { method: 'GET', path: '/landscapes/{landscape}/objects/{object}', file: false, body: null },
  'objects.list': { method: 'GET', path: '/landscapes/{landscape}/objects', file: false, body: null },
  'objects.update': { method: 'PATCH', path: '/landscapes/{landscape}/objects/{object}', file: false, body: 'application/json' },
} as const;

export class Domains {
  constructor(private readonly call: Call) {}

  /** Adds a domain. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewDomain, options?: Changing): Promise<Domain> {
    return this.call.one('domains.create', at, body, options) as Promise<Domain>;
  }

  /** Deletes a domain with all that's in it. Needs a key that can write. */
  delete(at: { landscape: string; domain: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('domains.delete', at, undefined, options) as Promise<void>;
  }

  /** Whether there's a domain. Needs a key that can read. */
  exists(at: { landscape: string; domain: string; draft?: string; version?: string }, options?: Looking): Promise<Exists> {
    return this.call.one('domains.exists', at, undefined, options) as Promise<Exists>;
  }

  /** Gives a domain. Needs a key that can read. */
  get(at: { landscape: string; domain: string; draft?: string; version?: string }, options?: Looking): Promise<Domain> {
    return this.call.one('domains.get', at, undefined, options) as Promise<Domain>;
  }

  /** Lists the domains by name. Needs a key that can read. */
  list(at: { landscape: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<DomainPage> {
    return this.call.one('domains.list', at, undefined, options) as Promise<DomainPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Domain> {
    return this.call.all('domains.list', at, options) as AsyncIterable<Domain>;
  }

  /** Changes some fields of a domain. Needs a key that can write. */
  update(at: { landscape: string; domain: string; draft?: string }, body: DomainFields, options?: Changing): Promise<Domain> {
    return this.call.one('domains.update', at, body, options) as Promise<Domain>;
  }
}

export class Objects {
  constructor(private readonly call: Call) {}

  /** Adds an object to the model. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewObject, options?: Changing): Promise<Object> {
    return this.call.one('objects.create', at, body, options) as Promise<Object>;
  }

  /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
  delete(at: { landscape: string; object: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('objects.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives an object. Needs a key that can read. */
  get(at: { landscape: string; object: string; draft?: string; version?: string }, options?: Looking): Promise<Object> {
    return this.call.one('objects.get', at, undefined, options) as Promise<Object>;
  }

  /** Lists objects by name. Needs a key that can read. */
  list(at: { landscape: string; domain?: string; external?: boolean; externalId?: string; handle?: string; label?: string; parent?: string; status?: Status; tag?: string; team?: string; technology?: string; text?: string; type?: ObjectKind; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<ObjectPage> {
    return this.call.one('objects.list', at, undefined, options) as Promise<ObjectPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; domain?: string; external?: boolean; externalId?: string; handle?: string; label?: string; parent?: string; status?: Status; tag?: string; team?: string; technology?: string; text?: string; type?: ObjectKind; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Object> {
    return this.call.all('objects.list', at, options) as AsyncIterable<Object>;
  }

  /** Changes some fields of an object, or moves it. Needs a key that can write. */
  update(at: { landscape: string; object: string; draft?: string }, body: ObjectFields, options?: Changing): Promise<Object> {
    return this.call.one('objects.update', at, body, options) as Promise<Object>;
  }
}

/** Everything, in groups. */
export abstract class Groups {
  readonly domains: Domains;
  readonly objects: Objects;

  constructor(call: Call) {
    this.domains = new Domains(call);
    this.objects = new Objects(call);
  }
}
