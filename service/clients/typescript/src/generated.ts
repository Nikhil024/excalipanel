// Made by service/clients/generate.mjs from the description of the API. Changes belong there.

import type { Call, Changing, Looking, Sent } from './client.js';

/** A technology that everybody can use. Its id can be given to an object or a connection of any landscape. */
export type CatalogTechnology = {
  /** Such as `Database`. Only of those that come with the app, and so are the next two. */
  category?: string | null;
  color?: string | null;
  description?: string;
  id: string;
  /** What's on its badge. */
  letters?: string | null;
  name: string;
  /** Whether it has a picture, under `…/picture`. */
  picture: boolean;
  source: TechnologySource;
  url?: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type CatalogTechnologyPage = {
  items: Array<CatalogTechnology>;
  /** Missing at the end. */
  next?: string | null;
};

export type ChangeKind = "added" | "changed" | "removed";

export type ConflictReason = "both" | "gone" | "deletes" | "accepts" | "invalid";

export type Connection = {
  created?: number;
  /** Markdown. */
  description?: string;
  direction?: Direction;
  /** What it's called where it was imported from. */
  externalId?: string | null;
  from: string;
  /** What apps that look at code call it, to find it again whatever its name is. */
  handles?: Array<string>;
  id: string;
  /** What other programs noted about it, under names of their own. */
  labels?: Record<string, string>;
  links?: Array<Link>;
  /** What's written on it. Can be empty. */
  name?: string;
  status?: Status;
  tags?: Array<string>;
  technologies?: Array<string>;
  to: string;
  updated?: number;
  /** What it goes through, such as a queue. */
  via?: string | null;
};

/** Lists replace the ones before, and labels are changed one by one. With another end it's led there on diagrams that show that, and taken off the others. */
export type ConnectionFields = {
  description?: string | null;
  direction?: Direction | null;
  externalId?: string | null;
  from?: string | null;
  handles?: Array<string> | null;
  labels?: Record<string, string | null> | null;
  links?: Array<Link> | null;
  name?: string | null;
  status?: Status | null;
  tags?: Array<string> | null;
  technologies?: Array<string> | null;
  to?: string | null;
  via?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ConnectionPage = {
  items: Array<Connection>;
  /** Missing at the end. */
  next?: string | null;
};

export type Decision = {
  author?: string;
  /** Markdown, and so are the next two. */
  context?: string;
  created?: number;
  /** The day it was made, as in 2026-12-29. */
  date?: string | null;
  decision?: string;
  decisions?: Array<string>;
  diagrams?: Array<string>;
  drafts?: Array<string>;
  id: string;
  links?: Array<Link>;
  notes?: string;
  /** What people call it by, counted from 1. */
  number: number;
  objects?: Array<string>;
  status?: DecisionStatus;
  summary?: string;
  title: string;
  /** Every status it had, the first one first. */
  transitions?: Array<Transition>;
  updated?: number;
};

/** Once it's accepted, only its status can change, to `superseded` or `deprecated`. */
export type DecisionFields = {
  author?: string | null;
  context?: string | null;
  date?: string | null;
  decision?: string | null;
  decisions?: Array<string> | null;
  diagrams?: Array<string> | null;
  drafts?: Array<string> | null;
  links?: Array<Link> | null;
  notes?: string | null;
  objects?: Array<string> | null;
  status?: DecisionStatus | null;
  summary?: string | null;
  /** Along with `accepted`: the accepted decisions that it takes the place of. They become `superseded` in the same step, and are linked. */
  supersedes?: Array<string> | null;
  title?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DecisionPage = {
  items: Array<Decision>;
  /** Missing at the end. */
  next?: string | null;
};

export type DecisionStatus = "draft" | "accepted" | "rejected" | "deprecated" | "superseded";

/** Something that an object is connected with, as it's seen from there. */
export type Dependency = {
  connection: Connection;
  incoming: boolean;
  /** What in the object has the connection, if it isn't the object itself. */
  inside?: string | null;
  kind: ObjectKind;
  /** What that's called. */
  name: string;
  /** The other end. */
  object: string;
  outgoing: boolean;
};

export type DependencyDirection = "incoming" | "outgoing";

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DependencyPage = {
  items: Array<Dependency>;
  /** Missing at the end. */
  next?: string | null;
};

/** Which ends of a connection have an arrowhead. */
export type Direction = "outgoing" | "none" | "both";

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

/** A record that the draft changes. */
export type DraftChange = {
  fields: Array<FieldChange>;
  id: string;
  kind: string;
  name: string;
  what: ChangeKind;
};

/** What was decided about a conflict. */
export type DraftChoice = {
  field?: string;
  id: string;
  kind: string;
  take: DraftSide;
};

/** Something that has to be decided before a draft can be merged. */
export type DraftConflict = {
  /** What it was when the draft was started, with `both`. */
  base?: unknown;
  draft?: unknown;
  /** Empty if it's about all of it. */
  field: string;
  id: string;
  kind: string;
  latest?: unknown;
  /** With `invalid`, in words. */
  message?: string | null;
  /** What it's called. */
  name: string;
  /** What was chosen. Missing if it's still to be decided. */
  take?: DraftSide | null;
  why: ConflictReason;
};

/** A proposal with all that it changes. */
export type DraftDetail = {
  author: string;
  /** What it changes of how things were when it was started. */
  changes: Array<DraftChange>;
  /** While it's open: how many conflicts there are with what was changed since. */
  conflicts?: number | null;
  /** Everybody who changed it. */
  contributors: Array<string>;
  created: number;
  description: string;
  id: string;
  name: string;
  /** While it's open: what to send back for merging it, once you've looked at what it changes. */
  reviewed?: Reviewed | null;
  status: DraftStatus;
  /** What has to be decided. Empty if it can be merged as it is. */
  toDecide: Array<DraftConflict>;
  updated: number;
};

export type DraftFields = {
  /** Puts it aside, or takes it up again. One that was merged stays that. */
  archived?: boolean | null;
  description?: string | null;
  name?: string | null;
};

/** A proposal. What's in it is read and changed with `?draft=` at the other operations. */
export type DraftInfo = {
  author: string;
  /** While it's open: how many conflicts there are with what was changed since. */
  conflicts?: number | null;
  /** Everybody who changed it. */
  contributors: Array<string>;
  created: number;
  description: string;
  id: string;
  name: string;
  /** While it's open: what to send back for merging it, once you've looked at what it changes. */
  reviewed?: Reviewed | null;
  status: DraftStatus;
  updated: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DraftInfoPage = {
  items: Array<DraftInfo>;
  /** Missing at the end. */
  next?: string | null;
};

export type DraftMerge = {
  /** One for each of `toDecide`. */
  choices?: Array<DraftChoice>;
  /** Only tells what would be left to decide with these choices. One can lead to another. */
  preview?: boolean;
  /** As they were in the draft that you looked at. If something was changed since, it isn't merged. */
  reviewed: Reviewed;
};

/** Which side counts. */
export type DraftSide = "draft" | "latest";

export type DraftStatus = "in-progress" | "merged" | "archived";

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

export type FieldChange = {
  after?: unknown;
  before?: unknown;
  /** The field, or none if the whole record came or went. */
  field?: string;
  subject: Subject;
};

export type LandscapeTechnologyFields = {
  description?: string | null;
  name?: string | null;
  url?: string | null;
};

export type Link = {
  id: string;
  name?: string;
  /** An address or a local path. */
  url: string;
};

export type MergedDraft = {
  /** All conflicts, with what was chosen for them. */
  conflicts: Array<DraftConflict>;
  merged: boolean;
  /** What's kept of how things are after it. */
  version?: VersionInfo | null;
};

export type NewConnection = {
  description?: string;
  direction?: Direction;
  externalId?: string | null;
  from: string;
  handles?: Array<string>;
  id?: string | null;
  labels?: Record<string, string>;
  links?: Array<Link>;
  /** What's written on it. Can be empty. */
  name?: string;
  status?: Status;
  tags?: Array<string>;
  technologies?: Array<string>;
  to: string;
  /** What it goes through, such as a queue. */
  via?: string | null;
};

/** It starts as a draft. */
export type NewDecision = {
  /** Without it it's what the key is called. */
  author?: string | null;
  /** Markdown, and so are the next two. */
  context?: string;
  /** The day it was made, as in 2026-12-29. Without it it's today. */
  date?: string | null;
  decision?: string;
  /** Earlier decisions. */
  decisions?: Array<string>;
  diagrams?: Array<string>;
  /** Proposals. */
  drafts?: Array<string>;
  id?: string | null;
  links?: Array<Link>;
  notes?: string;
  objects?: Array<string>;
  summary?: string;
  title: string;
};

export type NewDomain = {
  description?: string;
  handles?: Array<string>;
  id?: string | null;
  name: string;
};

export type NewDraft = {
  description?: string;
  id?: string | null;
  name: string;
};

/** One that a landscape gets for itself. It has no picture. */
export type NewLandscapeTechnology = {
  description?: string;
  id?: string | null;
  name: string;
  url?: string;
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

/** One that the organization has for itself. */
export type NewOrganizationTechnology = {
  description?: string;
  name: string;
  /** In base64: a PNG, JPEG, GIF, WebP, BMP or SVG of up to 4 MB. It can also be sent as it is, to `…/picture`. */
  picture?: string;
  /** A page about it. */
  url?: string;
};

export type NewRevert = {
  /** Why. It's kept in the history. */
  reason: string;
  /** The version to go back to. */
  version: string;
};

export type NewTag = {
  /** As in `#a5d8ff`, or empty. */
  color?: string;
  group: string;
  id?: string | null;
  name: string;
  /** Where it is in its group. Without it it's the last. */
  order?: number | null;
};

export type NewTagGroup = {
  /** The name of one of the app's icons, such as `tag`, `shield`, `warning`, `lock`, `star`, `flag`, `cloud`, `people` or `money`. */
  icon?: string;
  id?: string | null;
  name: string;
  /** Where it is among the others. Without it it's the last. */
  order?: number | null;
};

export type NewVersion = {
  id?: string | null;
  name: string;
  notes?: string;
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

/** Lists replace the ones before, and labels are changed one by one. Another parent moves it, with all that's in it. */
export type ObjectFields = {
  caption?: string | null;
  description?: string | null;
  external?: boolean | null;
  externalId?: string | null;
  groupParent?: string | null;
  groups?: Array<string> | null;
  handles?: Array<string> | null;
  icon?: string | null;
  kind?: ObjectKind | null;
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

export type OrganizationTechnology = {
  changed: number;
  description: string;
  id: string;
  name: string;
  /** Whether it has one. It's under `…/picture`. */
  picture: boolean;
  /** Why it was rejected. */
  reason?: string;
  /** `private`, `proposed`, `accepted` or `rejected`: what became of the last time that it was proposed. */
  state: string;
  url: string;
};

export type OrganizationTechnologyFields = {
  description?: string | null;
  name?: string | null;
  /** In base64. Null or empty takes it away. */
  picture?: string | null;
  url?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type OrganizationTechnologyPage = {
  items: Array<OrganizationTechnology>;
  /** Missing at the end. */
  next?: string | null;
};

/** A landscape with something that a team owns. */
export type OwnedLandscape = {
  id: string;
  name: string;
  /** How many objects there it owns. */
  objects: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type OwnedLandscapePage = {
  items: Array<OwnedLandscape>;
  /** Missing at the end. */
  next?: string | null;
};

/** An object that a team owns, and where that is. */
export type OwnedObject = {
  id: string;
  kind: ObjectKind;
  landscape: string;
  /** Whether only its teams change it. */
  locked: boolean;
  name: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type OwnedObjectPage = {
  items: Array<OwnedObject>;
  /** Missing at the end. */
  next?: string | null;
};

/** The bytes of a PNG, JPEG, GIF, WebP, BMP or SVG. */
export type Picture = string;

/** Once that somebody went back to a version. */
export type Revert = {
  author: string;
  id: string;
  /** The version of how things were right before it, to undo it with. */
  kept?: string | null;
  /** What was done, with the name that the version had then. */
  name: string;
  reason: string;
  time: number;
  /** The version that it went back to. It may be deleted by now. Missing if that wasn't noted yet, as in older landscapes. */
  version?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type RevertPage = {
  items: Array<Revert>;
  /** Missing at the end. */
  next?: string | null;
};

/** The revisions that something was looked at. They're those of the model and of the draft, and not the one of the landscape that's in the header `Revision`. */
export type Reviewed = {
  draft: number;
  model: number;
};

export type Status = "live" | "future" | "deprecated" | "removed";

/** What an entry is about, with the name it had then. */
export type Subject = {
  id: string;
  /** That of a `Kind`, or "version" or "draft". There can be others, so that no entry makes a file unreadable. */
  kind: string;
  name?: string;
};

export type SuggestDescription = {
  /** Only tells what would be sent, and sends nothing. */
  preview?: boolean;
  /** Domains of which nothing is sent. */
  withoutDomains?: Array<string>;
};

/** It isn't in the model. If it's of use, change the connection with it. */
export type SuggestedDescription = {
  /** Nothing if the model says too little, or for a preview. */
  description?: string | null;
  /** The AI model that's asked. */
  model: string;
  /** All that was sent, or would be. */
  sent: Array<string>;
};

export type Tag = {
  /** A color as in an element. */
  color?: string;
  group: string;
  id: string;
  name: string;
  order?: number;
};

export type TagFields = {
  color?: string | null;
  group?: string | null;
  name?: string | null;
  order?: number | null;
};

export type TagGroup = {
  /** The name of one of the app's icons. */
  icon?: string;
  id: string;
  name: string;
  order?: number;
};

export type TagGroupFields = {
  icon?: string | null;
  name?: string | null;
  order?: number | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type TagGroupPage = {
  items: Array<TagGroup>;
  /** Missing at the end. */
  next?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type TagPage = {
  items: Array<Tag>;
  /** Missing at the end. */
  next?: string | null;
};

export type TeamFields = {
  /** As in `#1971c2`, or empty. */
  color?: string | null;
  description?: string | null;
  name?: string | null;
};

export type TeamInfo = {
  color: string;
  description: string;
  id: string;
  members: Array<TeamMember>;
  name: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type TeamInfoPage = {
  items: Array<TeamInfo>;
  /** Missing at the end. */
  next?: string | null;
};

export type TeamMember = {
  /** Only for admins. */
  email?: string | null;
  name: string;
  role: string;
  user: string;
};

export type Technology = {
  custom?: boolean;
  description?: string;
  /** A file id if it's custom, and else the name of an icon that comes with the app. */
  icon?: string;
  id: string;
  name: string;
  url?: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type TechnologyPage = {
  items: Array<Technology>;
  /** Missing at the end. */
  next?: string | null;
};

export type TechnologySource = "built-in" | "common";

/** Who gave a decision a status, and when. */
export type Transition = {
  author?: string;
  status: DecisionStatus;
  time: number;
};

/** Nothing else of a version can change. */
export type VersionFields = {
  name?: string | null;
  notes?: string | null;
};

/** How things once were. What's in it is read with `?version=` at the other operations, and can't be changed. */
export type VersionInfo = {
  author: string;
  /** The proposal that it's the outcome of. */
  draft?: string | null;
  /** The day that it was made for by itself. */
  due?: string | null;
  id: string;
  name: string;
  notes: string;
  time: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type VersionInfoPage = {
  items: Array<VersionInfo>;
  /** Missing at the end. */
  next?: string | null;
};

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
  'catalog.get': { method: 'GET', path: '/technologies/{technology}', file: false, body: null },
  'catalog.list': { method: 'GET', path: '/technologies', file: false, body: null },
  'catalog.picture': { method: 'GET', path: '/technologies/{technology}/picture', file: true, body: null },
  'connections.create': { method: 'POST', path: '/landscapes/{landscape}/connections', file: false, body: 'application/json' },
  'connections.csv': { method: 'GET', path: '/landscapes/{landscape}/connections.csv', file: true, body: null },
  'connections.delete': { method: 'DELETE', path: '/landscapes/{landscape}/connections/{connection}', file: false, body: null },
  'connections.get': { method: 'GET', path: '/landscapes/{landscape}/connections/{connection}', file: false, body: null },
  'connections.list': { method: 'GET', path: '/landscapes/{landscape}/connections', file: false, body: null },
  'connections.suggest': { method: 'POST', path: '/landscapes/{landscape}/connections/{connection}/suggest-description', file: false, body: 'application/json' },
  'connections.update': { method: 'PATCH', path: '/landscapes/{landscape}/connections/{connection}', file: false, body: 'application/json' },
  'decisions.create': { method: 'POST', path: '/landscapes/{landscape}/decisions', file: false, body: 'application/json' },
  'decisions.delete': { method: 'DELETE', path: '/landscapes/{landscape}/decisions/{decision}', file: false, body: null },
  'decisions.get': { method: 'GET', path: '/landscapes/{landscape}/decisions/{decision}', file: false, body: null },
  'decisions.list': { method: 'GET', path: '/landscapes/{landscape}/decisions', file: false, body: null },
  'decisions.update': { method: 'PATCH', path: '/landscapes/{landscape}/decisions/{decision}', file: false, body: 'application/json' },
  'domains.create': { method: 'POST', path: '/landscapes/{landscape}/domains', file: false, body: 'application/json' },
  'domains.delete': { method: 'DELETE', path: '/landscapes/{landscape}/domains/{domain}', file: false, body: null },
  'domains.exists': { method: 'GET', path: '/landscapes/{landscape}/domains/{domain}/exists', file: false, body: null },
  'domains.get': { method: 'GET', path: '/landscapes/{landscape}/domains/{domain}', file: false, body: null },
  'domains.list': { method: 'GET', path: '/landscapes/{landscape}/domains', file: false, body: null },
  'domains.update': { method: 'PATCH', path: '/landscapes/{landscape}/domains/{domain}', file: false, body: 'application/json' },
  'drafts.create': { method: 'POST', path: '/landscapes/{landscape}/drafts', file: false, body: 'application/json' },
  'drafts.delete': { method: 'DELETE', path: '/landscapes/{landscape}/drafts/{draft}', file: false, body: null },
  'drafts.get': { method: 'GET', path: '/landscapes/{landscape}/drafts/{draft}', file: false, body: null },
  'drafts.list': { method: 'GET', path: '/landscapes/{landscape}/drafts', file: false, body: null },
  'drafts.merge': { method: 'POST', path: '/landscapes/{landscape}/drafts/{draft}/merge', file: false, body: 'application/json' },
  'drafts.update': { method: 'PATCH', path: '/landscapes/{landscape}/drafts/{draft}', file: false, body: 'application/json' },
  'landscapeTechnologies.create': { method: 'POST', path: '/landscapes/{landscape}/technologies', file: false, body: 'application/json' },
  'landscapeTechnologies.delete': { method: 'DELETE', path: '/landscapes/{landscape}/technologies/{technology}', file: false, body: null },
  'landscapeTechnologies.get': { method: 'GET', path: '/landscapes/{landscape}/technologies/{technology}', file: false, body: null },
  'landscapeTechnologies.list': { method: 'GET', path: '/landscapes/{landscape}/technologies', file: false, body: null },
  'landscapeTechnologies.update': { method: 'PATCH', path: '/landscapes/{landscape}/technologies/{technology}', file: false, body: 'application/json' },
  'objects.create': { method: 'POST', path: '/landscapes/{landscape}/objects', file: false, body: 'application/json' },
  'objects.csv': { method: 'GET', path: '/landscapes/{landscape}/objects.csv', file: true, body: null },
  'objects.delete': { method: 'DELETE', path: '/landscapes/{landscape}/objects/{object}', file: false, body: null },
  'objects.dependencies': { method: 'GET', path: '/landscapes/{landscape}/objects/{object}/dependencies', file: false, body: null },
  'objects.dependenciesJson': { method: 'GET', path: '/landscapes/{landscape}/dependencies.json', file: true, body: null },
  'objects.get': { method: 'GET', path: '/landscapes/{landscape}/objects/{object}', file: false, body: null },
  'objects.list': { method: 'GET', path: '/landscapes/{landscape}/objects', file: false, body: null },
  'objects.update': { method: 'PATCH', path: '/landscapes/{landscape}/objects/{object}', file: false, body: 'application/json' },
  'reverts.create': { method: 'POST', path: '/landscapes/{landscape}/reverts', file: false, body: 'application/json' },
  'reverts.get': { method: 'GET', path: '/landscapes/{landscape}/reverts/{revert}', file: false, body: null },
  'reverts.list': { method: 'GET', path: '/landscapes/{landscape}/reverts', file: false, body: null },
  'tagGroups.create': { method: 'POST', path: '/landscapes/{landscape}/tag-groups', file: false, body: 'application/json' },
  'tagGroups.delete': { method: 'DELETE', path: '/landscapes/{landscape}/tag-groups/{group}', file: false, body: null },
  'tagGroups.get': { method: 'GET', path: '/landscapes/{landscape}/tag-groups/{group}', file: false, body: null },
  'tagGroups.list': { method: 'GET', path: '/landscapes/{landscape}/tag-groups', file: false, body: null },
  'tagGroups.update': { method: 'PATCH', path: '/landscapes/{landscape}/tag-groups/{group}', file: false, body: 'application/json' },
  'tags.create': { method: 'POST', path: '/landscapes/{landscape}/tags', file: false, body: 'application/json' },
  'tags.delete': { method: 'DELETE', path: '/landscapes/{landscape}/tags/{tag}', file: false, body: null },
  'tags.get': { method: 'GET', path: '/landscapes/{landscape}/tags/{tag}', file: false, body: null },
  'tags.list': { method: 'GET', path: '/landscapes/{landscape}/tags', file: false, body: null },
  'tags.update': { method: 'PATCH', path: '/landscapes/{landscape}/tags/{tag}', file: false, body: 'application/json' },
  'teams.addMember': { method: 'PUT', path: '/organizations/{organization}/teams/{team}/members/{user}', file: false, body: null },
  'teams.create': { method: 'POST', path: '/organizations/{organization}/teams', file: false, body: 'application/json' },
  'teams.delete': { method: 'DELETE', path: '/organizations/{organization}/teams/{team}', file: false, body: null },
  'teams.get': { method: 'GET', path: '/organizations/{organization}/teams/{team}', file: false, body: null },
  'teams.landscapes': { method: 'GET', path: '/organizations/{organization}/teams/{team}/landscapes', file: false, body: null },
  'teams.list': { method: 'GET', path: '/organizations/{organization}/teams', file: false, body: null },
  'teams.objects': { method: 'GET', path: '/organizations/{organization}/teams/{team}/objects', file: false, body: null },
  'teams.removeMember': { method: 'DELETE', path: '/organizations/{organization}/teams/{team}/members/{user}', file: false, body: null },
  'teams.update': { method: 'PATCH', path: '/organizations/{organization}/teams/{team}', file: false, body: 'application/json' },
  'technologies.create': { method: 'POST', path: '/organizations/{organization}/technologies', file: false, body: 'application/json' },
  'technologies.delete': { method: 'DELETE', path: '/organizations/{organization}/technologies/{technology}', file: false, body: null },
  'technologies.get': { method: 'GET', path: '/organizations/{organization}/technologies/{technology}', file: false, body: null },
  'technologies.list': { method: 'GET', path: '/organizations/{organization}/technologies', file: false, body: null },
  'technologies.picture': { method: 'GET', path: '/organizations/{organization}/technologies/{technology}/picture', file: true, body: null },
  'technologies.setPicture': { method: 'PUT', path: '/organizations/{organization}/technologies/{technology}/picture', file: false, body: 'image/*' },
  'technologies.update': { method: 'PATCH', path: '/organizations/{organization}/technologies/{technology}', file: false, body: 'application/json' },
  'versions.create': { method: 'POST', path: '/landscapes/{landscape}/versions', file: false, body: 'application/json' },
  'versions.delete': { method: 'DELETE', path: '/landscapes/{landscape}/versions/{version}', file: false, body: null },
  'versions.get': { method: 'GET', path: '/landscapes/{landscape}/versions/{version}', file: false, body: null },
  'versions.list': { method: 'GET', path: '/landscapes/{landscape}/versions', file: false, body: null },
  'versions.update': { method: 'PATCH', path: '/landscapes/{landscape}/versions/{version}', file: false, body: 'application/json' },
} as const;

export class Catalog {
  constructor(private readonly call: Call) {}

  /** Gives a technology that everybody can use. Needs a key that can read. */
  get(at: { technology: string }, options?: Looking): Promise<CatalogTechnology> {
    return this.call.one('catalog.get', at, undefined, options) as Promise<CatalogTechnology>;
  }

  /** Lists the technologies that everybody can use, by name. Needs a key that can read. */
  list(at: { category?: string; source?: TechnologySource; text?: string; cursor?: string; limit?: number } = {}, options?: Looking): Promise<CatalogTechnologyPage> {
    return this.call.one('catalog.list', at, undefined, options) as Promise<CatalogTechnologyPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { category?: string; source?: TechnologySource; text?: string; limit?: number } = {}, options?: Looking): AsyncIterable<CatalogTechnology> {
    return this.call.all('catalog.list', at, options) as AsyncIterable<CatalogTechnology>;
  }

  /** Gives the picture of a technology that all organizations here have. Needs a key that can read. */
  picture(at: { technology: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('catalog.picture', at, undefined, options) as Promise<Uint8Array>;
  }
}

export class Connections {
  constructor(private readonly call: Call) {}

  /** Connects two objects. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewConnection, options?: Changing): Promise<Connection> {
    return this.call.one('connections.create', at, body, options) as Promise<Connection>;
  }

  /** Gives a table with a row for each connection. Needs a key that can read. */
  csv(at: { landscape: string; diagram?: string; domain?: string; flow?: string; object?: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('connections.csv', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Deletes a connection. Needs a key that can write. */
  delete(at: { landscape: string; connection: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('connections.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a connection. Needs a key that can read. */
  get(at: { landscape: string; connection: string; draft?: string; version?: string }, options?: Looking): Promise<Connection> {
    return this.call.one('connections.get', at, undefined, options) as Promise<Connection>;
  }

  /** Lists connections by name. Needs a key that can read. */
  list(at: { landscape: string; domain?: string; externalId?: string; from?: string; handle?: string; label?: string; status?: Status; tag?: string; technology?: string; text?: string; to?: string; via?: string; within?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<ConnectionPage> {
    return this.call.one('connections.list', at, undefined, options) as Promise<ConnectionPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; domain?: string; externalId?: string; from?: string; handle?: string; label?: string; status?: Status; tag?: string; technology?: string; text?: string; to?: string; via?: string; within?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Connection> {
    return this.call.all('connections.list', at, options) as AsyncIterable<Connection>;
  }

  /** Has an AI suggest a description. The model stays as it is. Needs a key that can write. */
  suggest(at: { landscape: string; connection: string; draft?: string }, body: SuggestDescription, options?: Changing): Promise<SuggestedDescription> {
    return this.call.one('connections.suggest', at, body, options) as Promise<SuggestedDescription>;
  }

  /** Changes some fields of a connection, or what it connects. Needs a key that can write. */
  update(at: { landscape: string; connection: string; draft?: string }, body: ConnectionFields, options?: Changing): Promise<Connection> {
    return this.call.one('connections.update', at, body, options) as Promise<Connection>;
  }
}

export class Decisions {
  constructor(private readonly call: Call) {}

  /** Adds a decision, as a draft. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewDecision, options?: Changing): Promise<Decision> {
    return this.call.one('decisions.create', at, body, options) as Promise<Decision>;
  }

  /** Deletes a decision that wasn't accepted. Needs a key that can write. */
  delete(at: { landscape: string; decision: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('decisions.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a decision. Needs a key that can read. */
  get(at: { landscape: string; decision: string; draft?: string; version?: string }, options?: Looking): Promise<Decision> {
    return this.call.one('decisions.get', at, undefined, options) as Promise<Decision>;
  }

  /** Lists decisions by number. Needs a key that can read. */
  list(at: { landscape: string; diagram?: string; object?: string; status?: DecisionStatus; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<DecisionPage> {
    return this.call.one('decisions.list', at, undefined, options) as Promise<DecisionPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; diagram?: string; object?: string; status?: DecisionStatus; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Decision> {
    return this.call.all('decisions.list', at, options) as AsyncIterable<Decision>;
  }

  /** Changes some fields of a decision, or accepts, rejects or supersedes it. Needs a key that can write. */
  update(at: { landscape: string; decision: string; draft?: string }, body: DecisionFields, options?: Changing): Promise<Decision> {
    return this.call.one('decisions.update', at, body, options) as Promise<Decision>;
  }
}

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

export class Drafts {
  constructor(private readonly call: Call) {}

  /** Starts a proposal from how things are now. Needs a key that can write. */
  create(at: { landscape: string }, body: NewDraft, options?: Changing): Promise<DraftInfo> {
    return this.call.one('drafts.create', at, body, options) as Promise<DraftInfo>;
  }

  /** Deletes a proposal. How things are now stays. Needs a key that can write. */
  delete(at: { landscape: string; draft: string }, options?: Changing): Promise<void> {
    return this.call.one('drafts.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a proposal with what it changes, and what has to be decided to merge it. Needs a key that can read. */
  get(at: { landscape: string; draft: string }, options?: Looking): Promise<DraftDetail> {
    return this.call.one('drafts.get', at, undefined, options) as Promise<DraftDetail>;
  }

  /** Lists proposals, the latest first. Needs a key that can read. */
  list(at: { landscape: string; status?: DraftStatus; cursor?: string; limit?: number }, options?: Looking): Promise<DraftInfoPage> {
    return this.call.one('drafts.list', at, undefined, options) as Promise<DraftInfoPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; status?: DraftStatus; limit?: number }, options?: Looking): AsyncIterable<DraftInfo> {
    return this.call.all('drafts.list', at, options) as AsyncIterable<DraftInfo>;
  }

  /** Merges a proposal into how things are now, once, and keeps a version of that. Needs a key that can write. */
  merge(at: { landscape: string; draft: string }, body: DraftMerge, options?: Changing): Promise<MergedDraft> {
    return this.call.one('drafts.merge', at, body, options) as Promise<MergedDraft>;
  }

  /** Changes what a proposal is called, or puts it aside. Needs a key that can write. */
  update(at: { landscape: string; draft: string }, body: DraftFields, options?: Changing): Promise<DraftInfo> {
    return this.call.one('drafts.update', at, body, options) as Promise<DraftInfo>;
  }
}

export class LandscapeTechnologies {
  constructor(private readonly call: Call) {}

  /** Adds a technology that only this landscape has. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewLandscapeTechnology, options?: Changing): Promise<Technology> {
    return this.call.one('landscapeTechnologies.create', at, body, options) as Promise<Technology>;
  }

  /** Takes a technology out of a landscape, and off all that has it. Needs a key that can write. */
  delete(at: { landscape: string; technology: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('landscapeTechnologies.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a technology that a landscape knows. Needs a key that can read. */
  get(at: { landscape: string; technology: string; draft?: string; version?: string }, options?: Looking): Promise<Technology> {
    return this.call.one('landscapeTechnologies.get', at, undefined, options) as Promise<Technology>;
  }

  /** Lists the technologies that a landscape knows, by name. Needs a key that can read. */
  list(at: { landscape: string; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<TechnologyPage> {
    return this.call.one('landscapeTechnologies.list', at, undefined, options) as Promise<TechnologyPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Technology> {
    return this.call.all('landscapeTechnologies.list', at, options) as AsyncIterable<Technology>;
  }

  /** Changes some fields of a technology in a landscape. Needs a key that can write. */
  update(at: { landscape: string; technology: string; draft?: string }, body: LandscapeTechnologyFields, options?: Changing): Promise<Technology> {
    return this.call.one('landscapeTechnologies.update', at, body, options) as Promise<Technology>;
  }
}

export class Objects {
  constructor(private readonly call: Call) {}

  /** Adds an object to the model. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewObject, options?: Changing): Promise<Object> {
    return this.call.one('objects.create', at, body, options) as Promise<Object>;
  }

  /** Gives a table with a row for each object. Needs a key that can read. */
  csv(at: { landscape: string; diagram?: string; domain?: string; flow?: string; object?: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('objects.csv', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Deletes an object with all that's in it, and its connections. Needs a key that can write. */
  delete(at: { landscape: string; object: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('objects.delete', at, undefined, options) as Promise<void>;
  }

  /** Lists what an object needs and what needs it. Needs a key that can read. */
  dependencies(at: { landscape: string; object: string; direction?: DependencyDirection; inside?: boolean; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<DependencyPage> {
    return this.call.one('objects.dependencies', at, undefined, options) as Promise<DependencyPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  dependenciesAll(at: { landscape: string; object: string; direction?: DependencyDirection; inside?: boolean; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Dependency> {
    return this.call.all('objects.dependencies', at, options) as AsyncIterable<Dependency>;
  }

  /** Gives what each object needs and what needs it, all at once. Needs a key that can read. */
  dependenciesJson(at: { landscape: string; diagram?: string; domain?: string; flow?: string; object?: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('objects.dependenciesJson', at, undefined, options) as Promise<Uint8Array>;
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

  /** Changes some fields of an object, moves it, or makes it another kind. Needs a key that can write. */
  update(at: { landscape: string; object: string; adapt?: boolean; draft?: string }, body: ObjectFields, options?: Changing): Promise<Object> {
    return this.call.one('objects.update', at, body, options) as Promise<Object>;
  }
}

export class Reverts {
  constructor(private readonly call: Call) {}

  /** Goes back to a version with all of the landscape. How it is now is kept as a version first. Needs a key that can look after the organization. */
  create(at: { landscape: string }, body: NewRevert, options?: Changing): Promise<Revert> {
    return this.call.one('reverts.create', at, body, options) as Promise<Revert>;
  }

  /** Gives when somebody went back to a version, and why. Needs a key that can read. */
  get(at: { landscape: string; revert: string }, options?: Looking): Promise<Revert> {
    return this.call.one('reverts.get', at, undefined, options) as Promise<Revert>;
  }

  /** Lists when somebody went back to a version, and why. The latest is first. Needs a key that can read. */
  list(at: { landscape: string; cursor?: string; limit?: number }, options?: Looking): Promise<RevertPage> {
    return this.call.one('reverts.list', at, undefined, options) as Promise<RevertPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; limit?: number }, options?: Looking): AsyncIterable<Revert> {
    return this.call.all('reverts.list', at, options) as AsyncIterable<Revert>;
  }
}

export class TagGroups {
  constructor(private readonly call: Call) {}

  /** Adds a group of tags. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewTagGroup, options?: Changing): Promise<TagGroup> {
    return this.call.one('tagGroups.create', at, body, options) as Promise<TagGroup>;
  }

  /** Deletes a group with its tags. What had them stays. Needs a key that can write. */
  delete(at: { landscape: string; group: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('tagGroups.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a group of tags. Needs a key that can read. */
  get(at: { landscape: string; group: string; draft?: string; version?: string }, options?: Looking): Promise<TagGroup> {
    return this.call.one('tagGroups.get', at, undefined, options) as Promise<TagGroup>;
  }

  /** Lists the groups of tags by name. Needs a key that can read. */
  list(at: { landscape: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<TagGroupPage> {
    return this.call.one('tagGroups.list', at, undefined, options) as Promise<TagGroupPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<TagGroup> {
    return this.call.all('tagGroups.list', at, options) as AsyncIterable<TagGroup>;
  }

  /** Changes some fields of a group of tags. Needs a key that can write. */
  update(at: { landscape: string; group: string; draft?: string }, body: TagGroupFields, options?: Changing): Promise<TagGroup> {
    return this.call.one('tagGroups.update', at, body, options) as Promise<TagGroup>;
  }
}

export class Tags {
  constructor(private readonly call: Call) {}

  /** Adds a tag to a group. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewTag, options?: Changing): Promise<Tag> {
    return this.call.one('tags.create', at, body, options) as Promise<Tag>;
  }

  /** Deletes a tag. What had it stays. Needs a key that can write. */
  delete(at: { landscape: string; tag: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('tags.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a tag. Needs a key that can read. */
  get(at: { landscape: string; tag: string; draft?: string; version?: string }, options?: Looking): Promise<Tag> {
    return this.call.one('tags.get', at, undefined, options) as Promise<Tag>;
  }

  /** Lists tags by name. Needs a key that can read. */
  list(at: { landscape: string; group?: string; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<TagPage> {
    return this.call.one('tags.list', at, undefined, options) as Promise<TagPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; group?: string; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Tag> {
    return this.call.all('tags.list', at, options) as AsyncIterable<Tag>;
  }

  /** Changes some fields of a tag, or puts it into another group. Needs a key that can write. */
  update(at: { landscape: string; tag: string; draft?: string }, body: TagFields, options?: Changing): Promise<Tag> {
    return this.call.one('tags.update', at, body, options) as Promise<Tag>;
  }
}

export class Teams {
  constructor(private readonly call: Call) {}

  /** Puts somebody into a team. Needs a key that can look after the organization. */
  addMember(at: { organization: string; team: string; user: string }, options?: Changing): Promise<TeamInfo> {
    return this.call.one('teams.addMember', at, undefined, options) as Promise<TeamInfo>;
  }

  /** Adds a team. Needs a key that can look after the organization. */
  create(at: { organization: string }, body: TeamFields, options?: Changing): Promise<TeamInfo> {
    return this.call.one('teams.create', at, body, options) as Promise<TeamInfo>;
  }

  /** Deletes a team. What it owns can go to another one. Needs a key that can look after the organization. */
  delete(at: { organization: string; team: string; heir?: string }, options?: Changing): Promise<void> {
    return this.call.one('teams.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a team, with who's in it. Needs a key that can read. */
  get(at: { organization: string; team: string }, options?: Looking): Promise<TeamInfo> {
    return this.call.one('teams.get', at, undefined, options) as Promise<TeamInfo>;
  }

  /** Lists the landscapes where a team owns something, by name. Only those that the key is for. Needs a key that can read. */
  landscapes(at: { organization: string; team: string; cursor?: string; limit?: number }, options?: Looking): Promise<OwnedLandscapePage> {
    return this.call.one('teams.landscapes', at, undefined, options) as Promise<OwnedLandscapePage>;
  }

  /** The same, one after the other, however many pages that takes. */
  landscapesAll(at: { organization: string; team: string; limit?: number }, options?: Looking): AsyncIterable<OwnedLandscape> {
    return this.call.all('teams.landscapes', at, options) as AsyncIterable<OwnedLandscape>;
  }

  /** Lists the teams by name, with who's in them. Needs a key that can read. */
  list(at: { organization: string; cursor?: string; limit?: number }, options?: Looking): Promise<TeamInfoPage> {
    return this.call.one('teams.list', at, undefined, options) as Promise<TeamInfoPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { organization: string; limit?: number }, options?: Looking): AsyncIterable<TeamInfo> {
    return this.call.all('teams.list', at, options) as AsyncIterable<TeamInfo>;
  }

  /** Lists the objects that a team owns, by name. Only those in landscapes that the key is for. Needs a key that can read. */
  objects(at: { organization: string; team: string; landscape?: string; locked?: boolean; type?: ObjectKind; cursor?: string; limit?: number }, options?: Looking): Promise<OwnedObjectPage> {
    return this.call.one('teams.objects', at, undefined, options) as Promise<OwnedObjectPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  objectsAll(at: { organization: string; team: string; landscape?: string; locked?: boolean; type?: ObjectKind; limit?: number }, options?: Looking): AsyncIterable<OwnedObject> {
    return this.call.all('teams.objects', at, options) as AsyncIterable<OwnedObject>;
  }

  /** Takes somebody out of a team. Needs a key that can look after the organization. */
  removeMember(at: { organization: string; team: string; user: string }, options?: Changing): Promise<TeamInfo> {
    return this.call.one('teams.removeMember', at, undefined, options) as Promise<TeamInfo>;
  }

  /** Changes some fields of a team, in all landscapes that know it. Needs a key that can look after the organization. */
  update(at: { organization: string; team: string }, body: TeamFields, options?: Changing): Promise<TeamInfo> {
    return this.call.one('teams.update', at, body, options) as Promise<TeamInfo>;
  }
}

export class Technologies {
  constructor(private readonly call: Call) {}

  /** Adds a technology that only the organization has. Needs a key that can look after the organization. */
  create(at: { organization: string }, body: NewOrganizationTechnology, options?: Changing): Promise<OrganizationTechnology> {
    return this.call.one('technologies.create', at, body, options) as Promise<OrganizationTechnology>;
  }

  /** Takes a technology out of the list. Landscapes that have it keep it. Needs a key that can look after the organization. */
  delete(at: { organization: string; technology: string }, options?: Changing): Promise<void> {
    return this.call.one('technologies.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a technology of the organization. Needs a key that can read. */
  get(at: { organization: string; technology: string }, options?: Looking): Promise<OrganizationTechnology> {
    return this.call.one('technologies.get', at, undefined, options) as Promise<OrganizationTechnology>;
  }

  /** Lists the technologies that only the organization has, by name. Needs a key that can read. */
  list(at: { organization: string; text?: string; cursor?: string; limit?: number }, options?: Looking): Promise<OrganizationTechnologyPage> {
    return this.call.one('technologies.list', at, undefined, options) as Promise<OrganizationTechnologyPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { organization: string; text?: string; limit?: number }, options?: Looking): AsyncIterable<OrganizationTechnology> {
    return this.call.all('technologies.list', at, options) as AsyncIterable<OrganizationTechnology>;
  }

  /** Gives the picture of a technology of the organization. Needs a key that can read. */
  picture(at: { organization: string; technology: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('technologies.picture', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Gives a technology of the organization a picture, which is sent as it is. Needs a key that can look after the organization. */
  setPicture(at: { organization: string; technology: string }, body: Sent, options?: Changing): Promise<OrganizationTechnology> {
    return this.call.one('technologies.setPicture', at, body, options) as Promise<OrganizationTechnology>;
  }

  /** Changes some fields of a technology. Landscapes that have it keep it as it was. Needs a key that can look after the organization. */
  update(at: { organization: string; technology: string }, body: OrganizationTechnologyFields, options?: Changing): Promise<OrganizationTechnology> {
    return this.call.one('technologies.update', at, body, options) as Promise<OrganizationTechnology>;
  }
}

export class Versions {
  constructor(private readonly call: Call) {}

  /** Keeps a version of how things are now. Needs a key that can write. */
  create(at: { landscape: string }, body: NewVersion, options?: Changing): Promise<VersionInfo> {
    return this.call.one('versions.create', at, body, options) as Promise<VersionInfo>;
  }

  /** Deletes a version for good. Links that show it end. Needs a key that can look after the organization. */
  delete(at: { landscape: string; version: string }, options?: Changing): Promise<void> {
    return this.call.one('versions.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives what's noted about a version. Needs a key that can read. */
  get(at: { landscape: string; version: string }, options?: Looking): Promise<VersionInfo> {
    return this.call.one('versions.get', at, undefined, options) as Promise<VersionInfo>;
  }

  /** Lists versions, the latest first. Needs a key that can read. */
  list(at: { landscape: string; cursor?: string; limit?: number }, options?: Looking): Promise<VersionInfoPage> {
    return this.call.one('versions.list', at, undefined, options) as Promise<VersionInfoPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; limit?: number }, options?: Looking): AsyncIterable<VersionInfo> {
    return this.call.all('versions.list', at, options) as AsyncIterable<VersionInfo>;
  }

  /** Changes the name or the notes of a version. Needs a key that can write. */
  update(at: { landscape: string; version: string }, body: VersionFields, options?: Changing): Promise<VersionInfo> {
    return this.call.one('versions.update', at, body, options) as Promise<VersionInfo>;
  }
}

/** Everything, in groups. */
export abstract class Groups {
  readonly catalog: Catalog;
  readonly connections: Connections;
  readonly decisions: Decisions;
  readonly domains: Domains;
  readonly drafts: Drafts;
  readonly landscapeTechnologies: LandscapeTechnologies;
  readonly objects: Objects;
  readonly reverts: Reverts;
  readonly tagGroups: TagGroups;
  readonly tags: Tags;
  readonly teams: Teams;
  readonly technologies: Technologies;
  readonly versions: Versions;

  constructor(call: Call) {
    this.catalog = new Catalog(call);
    this.connections = new Connections(call);
    this.decisions = new Decisions(call);
    this.domains = new Domains(call);
    this.drafts = new Drafts(call);
    this.landscapeTechnologies = new LandscapeTechnologies(call);
    this.objects = new Objects(call);
    this.reverts = new Reverts(call);
    this.tagGroups = new TagGroups(call);
    this.tags = new Tags(call);
    this.teams = new Teams(call);
    this.technologies = new Technologies(call);
    this.versions = new Versions(call);
  }
}
