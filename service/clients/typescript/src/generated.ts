// Made by service/clients/generate.mjs from the description of the API. Changes belong there.

import type { Call, Changing, Looking, Sent } from './client.js';

/** What something is about, with the name it had then. */
export type About = {
  id: string;
  /** A kind of record, such as `object`, or `version` or `draft`. */
  kind: string;
  name: string;
};

/** What somebody has been given for a landscape. */
export type Access = "none" | "view" | "edit";

/** What came of inviting each address. */
export type AllInvited = {
  items: Array<Invited>;
};

/** Where the marker is. */
export type Anchor = {
  diagram: string;
  /** The proposal that it's about. Nothing for how things are now. */
  draft?: string | null;
  /** The object that it's on, which it goes along with. Nothing if it's in an empty place. */
  object?: string | null;
  /** From 0 to 1 over the object's box, or a place on the diagram. */
  x: number;
  y: number;
};

/** What was done in some days, by what kind of deed it was and by what kind of record was touched. */
export type ByType = {
  /** How much the server did by itself. That's in none of the other numbers. */
  byItself: number;
  deeds: Array<Often>;
  /** What was done in proposals isn't in here until they're merged. */
  kinds: Array<Counted>;
  /** The day that it is where the server is. */
  today: string;
  /** How much people and programs did. */
  total: number;
};

export type Camera = {
  /** The scene point at the top left. */
  scroll: Array<number>;
  zoom: number;
};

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

/** What somebody means by it. */
export type Category = "comment" | "idea" | "question" | "inaccuracy" | "todo";

export type ChangeKind = "added" | "changed" | "removed";

/** What to change of a link. What's left out stays, and null takes away a password or an end. */
export type ChangedLink = {
  ends?: number | null;
  hosts?: Array<string> | null;
  inside?: boolean | null;
  name?: string | null;
  password?: string | null;
};

/** Something that somebody said about a landscape. Its answers are a list of their own. */
export type Comment = {
  /** What it's on is called this, or was when that was still there. */
  about: string;
  anchor: Anchor;
  category: Category;
  /** When it was changed last. */
  edited?: number | null;
  id: string;
  /** When somebody said something here last. */
  last: number;
  /** That of a key says that it's a program. */
  name: string;
  /** The names of those who are mentioned, by their ids. */
  people: Record<string, string>;
  /** Whether it's kept at the top. */
  pinned: boolean;
  /** Whether it's a key, or an assistant that somebody let in. */
  program: boolean;
  /** How many answers there are. */
  replies: number;
  /** When it was resolved. */
  resolved?: number | null;
  /** The name of who did that. */
  resolvedBy?: string | null;
  /** Goes up with each change of it or its answers. It has nothing to do with that of the landscape. */
  revision: number;
  /** Whoever is mentioned stands in it as `<@id>`. */
  text: string;
  time: number;
  user: string;
};

/** What to change. The text only by who wrote it, whether it's resolved by anybody, and the rest by who began it and by who may change the landscape. */
export type CommentFields = {
  anchor?: Place | null;
  category?: Category | null;
  pinned?: boolean | null;
  resolved?: boolean | null;
  text?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type CommentPage = {
  items: Array<Comment>;
  /** Missing at the end. */
  next?: string | null;
};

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

/** What another program is sent. `R` is the record as it is in the model. */
export type ConnectionEvent = {
  data: ConnectionTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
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

export type ConnectionTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Connection | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

/** What a copy would be. */
export type CopyPreview = {
  /** How many of each kind there would be in it. */
  has: Record<string, number>;
  /** What would stay behind, and how much of it. */
  leftOut: Record<string, number>;
  name: string;
  /** What the other organization is called. */
  organization: string;
  /** Send it as `Expected-Revision` to copy exactly this. */
  revision: number;
  /** How many people of the other organization would see it at once. */
  seenBy: number;
};

export type CopyingTo = {
  /** Without it, it's called the same. */
  name?: string | null;
  /** The organization that it's copied to. It has to be the one of the key in `X-Excalipanel-To-Key`. */
  organization: string;
};

/** How many records of a kind were touched. One that was touched by two changes counts twice. */
export type Counted = {
  changed: number;
  created: number;
  deleted: number;
  kind: string;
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

/** An event that was sent, or is about to be. */
export type Delivery = {
  /** The same however often it's sent. It's in the header `webhook-id`. */
  id: string;
  landscape: string;
  name: string;
  /** When it's tried next. */
  next?: number | null;
  /** Of the record that it's about. */
  record: string;
  revision: number;
  /** `waiting`, `delivered`, `failed`, or `stopped` as the webhook was turned off before. */
  state: string;
  /** What was answered the last time. What else was in the answer isn't looked at. */
  status?: number | null;
  time: number;
  /** When it was tried last. */
  tried?: number | null;
  tries: number;
  type: string;
  webhook: string;
  /** Why it didn't work the last time: `answered`, `no-address`, `no-connection` or `too-slow`. */
  why?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DeliveryPage = {
  items: Array<Delivery>;
  /** Missing at the end. */
  next?: string | null;
};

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

/** A view of a part of the model. Nothing gets on it by itself. */
export type Diagram = {
  background?: string | null;
  /** What was in view the last time. */
  camera?: Camera | null;
  created?: number;
  description?: string;
  /** What's drawn by hand over the objects. */
  drawing?: Array<Record<string, unknown>>;
  edges?: Record<string, EdgeView>;
  group?: string | null;
  id: string;
  /** For objects that don't lead to the first diagram inside them, the one they do lead to. */
  landings?: Record<string, string>;
  level: Level;
  name: string;
  /** The first diagram of a scope is where going into it leads. */
  order?: number;
  placements?: Record<string, Placement>;
  /** The object it looks into: a root, a system, or an app or store. */
  scope: string;
  /** What's drawn by hand behind the objects. */
  under?: Array<Record<string, unknown>>;
  updated?: number;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type DiagramEvent = {
  data: DiagramTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

/** Holds diagrams of the same scope together in lists. */
export type DiagramGroup = {
  id: string;
  name: string;
  order?: number;
  scope: string;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type DiagramGroupEvent = {
  data: DiagramGroupTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

export type DiagramGroupTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: DiagramGroup | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

export type DiagramTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Diagram | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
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

/** What another program is sent. `R` is the record as it is in the model. */
export type DomainEvent = {
  data: DomainTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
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

export type DomainTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Domain | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

/** What kind of thing was done. Most are called as in the history of the app. */
export type Done = "edit" | "undo" | "redo" | "other" | "create" | "delete" | "merge" | "revert" | "version" | "draft" | "propose" | "archive" | "reopen" | "describe" | "plan";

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

export type Duplicating = {
  /** Without it, it's called the same with `copy` behind it. */
  name?: string | null;
};

/** A connection on a diagram. Its name and direction are only in the connection. */
export type EdgeView = {
  connection: string;
  end?: Array<number> | null;
  /** The placement that shows where the connection comes from. */
  from: string;
  id: string;
  /** Where the label is along the line, from 0 to 1. */
  labelAt?: number;
  /** Whether the connection is between things inside these objects. */
  lower?: boolean;
  /** The whole line, with its ends. Without any it's worked out. */
  points?: Array<Array<number>>;
  route?: Route;
  /** Where it aims in the first object, as a fraction of its size. */
  start?: Array<number> | null;
  style?: Style | null;
  /** The placement that shows where it goes to. */
  to: string;
  /** Where `points` start from, as in an arrow. */
  x?: number;
  y?: number;
};

/** How much was done to one record in some days. What was done in proposals isn't in here until they're merged. */
export type Entity = {
  /** By how many changes it was made or changed. For a diagram or a flow that's the number that the overview has. */
  changes: number;
  /** By how many of these it was made, which can be more than one if it was brought back. */
  created: number;
  deleted: number;
  /** Whether it's still there. */
  exists: boolean;
  id: string;
  kind: string;
  landscape: string;
  /** When it was touched last. */
  last: number;
  /** What it's called now, or was last. */
  name: string;
  /** What the landscape is called. */
  within: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type EntityPage = {
  items: Array<Entity>;
  /** Missing at the end. */
  next?: string | null;
};

/** Something that was done to a landscape, all at once. */
export type Event = {
  deed: Done;
  /** The proposal that it was done in. */
  draft?: string | null;
  id: string;
  /** What whoever did it called it. */
  label?: string;
  landscape: string;
  /** What they were called then. */
  name: string;
  /** Whether that's a key, or an assistant that somebody let in. */
  program: boolean;
  /** Why, if they said so. */
  reason?: string;
  /** How many records it touched, each once. None if that was in a proposal that's deleted by now. */
  records: number;
  /** The revision that the landscape had after it. */
  revision: number;
  /** What it's mostly about. */
  subject?: About | null;
  time: number;
  /** Who did it. Missing if the server did it by itself, such as keeping a version each week. */
  user?: string | null;
  /** What the landscape is called now. */
  within: string;
};

/** An event with how much of each kind it touched. */
export type EventDetails = {
  deed: Done;
  /** The proposal that it was done in. */
  draft?: string | null;
  id: string;
  kinds: Array<Counted>;
  /** What whoever did it called it. */
  label?: string;
  landscape: string;
  /** What they were called then. */
  name: string;
  /** Whether that's a key, or an assistant that somebody let in. */
  program: boolean;
  /** Why, if they said so. */
  reason?: string;
  /** How many records it touched, each once. None if that was in a proposal that's deleted by now. */
  records: number;
  /** The revision that the landscape had after it. */
  revision: number;
  /** What it's mostly about. */
  subject?: About | null;
  time: number;
  /** Who did it. Missing if the server did it by itself, such as keeping a version each week. */
  user?: string | null;
  /** What the landscape is called now. */
  within: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type EventPage = {
  items: Array<Event>;
  /** Missing at the end. */
  next?: string | null;
};

/** Whether something is there. */
export type Exists = {
  exists: boolean;
};

/** Something that there are events of. */
export type Family = {
  /** To be told of only one of them. */
  events: Array<string>;
  /** To be told of all of it. */
  name: string;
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

/** A story told on a diagram, step by step. */
export type Flow = {
  created?: number;
  description?: string;
  diagram: string;
  id: string;
  name: string;
  order?: number;
  steps?: Array<Step>;
  updated?: number;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type FlowEvent = {
  data: FlowTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

export type FlowTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Flow | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

export type FoundKind = "domain" | "object" | "connection" | "diagram" | "flow" | "decision" | "step";

/** A link, and its address if it was made just now. */
export type GivenLink = {
  /** Told this once, and kept nowhere. Whoever has it sees what the link shows. */
  address?: string | null;
  /** The code for a page that has it in a frame. */
  embed?: string | null;
  link: LinkInfo;
};

/** Something that was found by its name. */
export type Hit = {
  /** The proposal that a diagram is another one in. */
  draft?: string | null;
  /** The flow that a step is of. */
  flow?: string | null;
  id: string;
  kind: FoundKind;
  landscape: string;
  name: string;
  /** What it's in, from the domain down. */
  place: string;
  /** What the landscape is called. */
  within: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type HitPage = {
  items: Array<Hit>;
  /** Missing at the end. */
  next?: string | null;
};

/** What of a webhook should be different. */
export type HookFields = {
  /** Whether it's on. What happens while it's off is never told, also not later. */
  active?: boolean | null;
  events?: Array<string> | null;
  /** Null for all of them. */
  landscapes?: Array<string> | null;
  name?: string | null;
  url?: string | null;
};

/** A webhook as it's listed. Its secret was shown once, and is in no list. */
export type HookInfo = {
  active: boolean;
  created: number;
  events: Array<string>;
  /** Since when nothing gets through. */
  failing?: number | null;
  id: string;
  /** Null for all of them, also those that come later. */
  landscapes?: Array<string> | null;
  madeBy: string;
  name: string;
  /** If the server turned it off: `failing` as nothing got through for too long, `gone` as the answer was 410, or `secret-gone` as the server can't make its secret any more. */
  offWhy?: string | null;
  /** Until when it's also signed with the secret before this one. */
  oldEnds?: number | null;
  url: string;
  /** How many events weren't sent yet. */
  waiting: number;
  /** Why that is: `answered`, `no-address`, `no-connection` or `too-slow`. */
  why?: string | null;
  /** When something got through the last time. */
  worked?: number | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type HookInfoPage = {
  items: Array<HookInfo>;
  /** Missing at the end. */
  next?: string | null;
};

/** What came of one record. */
export type How = "created" | "changed" | "deleted";

/** An object that's a frame around what's in it, or was one. */
export type Inside = {
  /** The same for connections with an end in there. */
  edges?: Record<string, EdgeView>;
  height: number;
  /** Whether it's a frame now. */
  open?: boolean;
  /** While it's closed, what was in it, to have it in the same places again. Nothing goes by these before that. */
  placements?: Record<string, Placement>;
  /** The size it has when it isn't one. */
  width: number;
};

export type Invitation = {
  /** The name of whoever invited them. */
  by: string;
  created: number;
  email: string;
  ends: number;
  everywhere: Access;
  grants: Record<string, Access>;
  id: string;
  /** What became of the last mail: `waiting`, `sent` or `failed`. Nothing if it's passed on by hand. */
  mail?: string | null;
  role: Role;
  /** `pending`, `expired`, `used` or `revoked`. */
  state: string;
  times: number;
  /** When they were told last, and how often. */
  told: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type InvitationPage = {
  items: Array<Invitation>;
  /** Missing at the end. */
  next?: string | null;
};

export type InvitationState = "pending" | "expired" | "used" | "revoked";

/** What came of inviting one address. */
export type Invited = {
  /** Where it can be taken, if there's no mail to tell it, so that it can be passed on by hand. */
  address?: string | null;
  email: string;
  id?: string | null;
  /** `invited`, or why not: `member`, `bad-address`, `too-many`, or for a key `invited-as-admin`, as somebody else did that and it stays. */
  outcome: string;
};

export type Inviting = {
  /** Up to 50 mail addresses. */
  emails: Array<string>;
  /** For all landscapes, also those that come later. If nothing is said, `none`, so only those in `grants`. */
  everywhere?: Access;
  /** By landscape. */
  grants?: Record<string, Access>;
  /** `viewer` or `editor`. Only people make admins. */
  role: Role;
};

/** A landscape with what's written about it. */
export type LandscapeDetails = {
  changed: number;
  created: number;
  /** The domain that's shown first. */
  defaultDomain?: string | null;
  description: string;
  id: string;
  name: string;
  organization: string;
  /** That of its last change. */
  revision: number;
};

export type LandscapeFields = {
  defaultDomain?: string | null;
  description?: string | null;
  name?: string | null;
};

/** A landscape, without what's in it. */
export type LandscapeSummary = {
  changed: number;
  created: number;
  id: string;
  name: string;
  organization: string;
  /** That of its last change. */
  revision: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type LandscapeSummaryPage = {
  items: Array<LandscapeSummary>;
  /** Missing at the end. */
  next?: string | null;
};

export type LandscapeTechnologyFields = {
  description?: string | null;
  name?: string | null;
  url?: string | null;
};

export type Level = "context" | "app" | "component";

export type Link = {
  id: string;
  name?: string;
  /** An address or a local path. */
  url: string;
};

/** A link for those who manage it. The address isn't in here, as nobody has it any more. */
export type LinkInfo = {
  created: number;
  ends?: number | null;
  hosts: Array<string>;
  id: string;
  inside: boolean;
  madeBy?: string | null;
  name: string;
  password: boolean;
  source: Source;
  sourceName?: string | null;
  /** `works`, `off` if the organization has links turned off, `ended`, or `gone` if what it's for isn't there. */
  state: string;
  what: Scope;
  /** What that's called now, if it's still there. */
  whatName?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type LinkInfoPage = {
  items: Array<LinkInfo>;
  /** Missing at the end. */
  next?: string | null;
};

/** Somebody in an organization, with what they may do. */
export type Member = {
  email?: string | null;
  everywhere?: Access | null;
  grants?: Record<string, Access> | null;
  joined: number;
  name: string;
  role: Role;
  /** When they were last there. 0 if they never were since they joined. */
  seen?: number | null;
  teams: Array<string>;
  user: string;
};

/** What to change of what a member may do. What's left out stays. */
export type MemberFields = {
  /** For landscapes without a grant of their own, also for those that come later. */
  everywhere?: Access | null;
  /** By landscape. Null takes a grant away, so that `everywhere` counts again. */
  grants?: Record<string, Access | null>;
  /** `viewer` or `editor`. Only people make admins. */
  role?: Role | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type MemberPage = {
  items: Array<Member>;
  /** Missing at the end. */
  next?: string | null;
};

export type MergedDraft = {
  /** All conflicts, with what was chosen for them. */
  conflicts: Array<DraftConflict>;
  merged: boolean;
  /** What's kept of how things are after it. */
  version?: VersionInfo | null;
};

export type NewComment = {
  anchor: Place;
  category?: Category;
  id?: string | null;
  /** `<@id>` mentions somebody who may look at the landscape. */
  text: string;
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

/** What a webhook should be. */
export type NewHook = {
  /** Such as `object` for all that happens to objects, or `object.deleted` for only that. */
  events: Array<string>;
  /** The only landscapes that it's told of. Without it all of them, also those that come later. */
  landscapes?: Array<string> | null;
  name: string;
  /** Where it's sent, beginning with `https://`. */
  url: string;
};

/** An empty one with a name, or one with what's in a project. */
export type NewLandscape = {
  /** Needed without a project. With one, it's called this instead of what's in there. */
  name?: string | null;
  /** What's in a file of the app (`.excalipanel`), with its images. */
  project?: unknown;
};

/** One that a landscape gets for itself. It has no picture. */
export type NewLandscapeTechnology = {
  description?: string;
  id?: string | null;
  name: string;
  url?: string;
};

/** What's asked for to have a new link. It has a password in it, so it's never written anywhere. */
export type NewLink = {
  ends?: number | null;
  hosts?: Array<string>;
  inside?: boolean;
  name?: string;
  password?: string | null;
  source?: Source;
  view?: View | null;
  what: Scope;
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

export type NewReply = {
  id?: string | null;
  /** `<@id>` mentions somebody who may look at the landscape. */
  text: string;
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

/** What another program is sent. `R` is the record as it is in the model. */
export type ObjectEvent = {
  data: ObjectTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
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

export type ObjectTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Object | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

/** How often something of one kind was done. */
export type Often = {
  count: number;
  deed: Done;
};

export type Organization = {
  id: string;
  name: string;
  /** Of whoever asks. */
  role: Role;
  settings: Settings;
};

export type OrganizationFields = {
  name?: string | null;
  settings?: SettingsFields | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type OrganizationPage = {
  items: Array<Organization>;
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

export type Path = {
  id: string;
  name?: string;
  steps?: Array<Step>;
};

/** The bytes of a PNG, JPEG, GIF, WebP, BMP or SVG. */
export type Picture = string;

/** Where on a diagram. */
export type Place = {
  diagram: string;
  /** The proposal that it's about. Without it it's about how things are now. */
  draft?: string | null;
  /** The object on the diagram that it goes along with. Without it it's in an empty place. */
  object?: string | null;
  /** From 0 to 1 over the object's box, where the upper right corner is what's usual, or a place on the diagram. */
  x?: number | null;
  y?: number | null;
};

/** An object on a diagram. Its name and the like are only in the object. */
export type Placement = {
  height: number;
  id: string;
  /** Set once the object was opened on the diagram, to show what's in it. */
  inside?: Inside | null;
  object: string;
  style?: Style | null;
  width: number;
  x: number;
  y: number;
  /** Higher ones are in front. Equal ones go by id. */
  z?: number;
};

/** Somebody who can be mentioned. */
export type Reader = {
  name: string;
  user: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ReaderPage = {
  items: Array<Reader>;
  /** Missing at the end. */
  next?: string | null;
};

/** An answer to a comment. */
export type Reply = {
  /** The comment that it's an answer to. */
  comment: string;
  /** When it was changed last. */
  edited?: number | null;
  id: string;
  /** That of a key says that it's a program. */
  name: string;
  /** The names of those who are mentioned, by their ids. */
  people: Record<string, string>;
  /** Whether it's a key, or an assistant that somebody let in. */
  program: boolean;
  /** Whoever is mentioned stands in it as `<@id>`. */
  text: string;
  time: number;
  user: string;
};

export type ReplyFields = {
  text: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ReplyPage = {
  items: Array<Reply>;
  /** Missing at the end. */
  next?: string | null;
};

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

export type Role = "viewer" | "editor" | "admin";

/** How long the secret before goes on. */
export type Rotation = {
  /** For so many hours it's signed with both secrets, up to 168. Without it only with the new one. */
  hours?: number;
};

export type Route = "curved" | "straight" | "orthogonal";

/** What an export is about. It never has more than that, apart from [`Exchange::references`]. */
export type Scope = {
  kind: "landscape";
} | {
  id: string;
  kind: "domain";
} | {
  id: string;
  kind: "object";
} | {
  id: string;
  kind: "diagram";
} | {
  id: string;
  kind: "flow";
};

export type Secret = {
  /** Missing if it's the same request again, with an `Idempotency-Key`. */
  secret?: string | null;
};

/** What an organization has decided for itself. What's missing is as it is by default. */
export type Settings = {
  /** Whether AI may be used on landscapes of the organization. */
  ai?: boolean;
  /** Only these models of AI, if there are any in here. */
  aiModels?: Array<string>;
  /** What assistants may do in the name of whoever lets them in: `off`, `read` or `write`. */
  assistants?: string;
  /** Whether editors may invite people. Admins always do. */
  editorsInvite?: boolean;
  editorsShare?: boolean;
  /** Whether apps get at it with keys of their own. */
  integrations?: boolean;
  /** How new lines are drawn: `curved`, `straight` or `orthogonal`. */
  line?: string;
  /** Whether there can be links to landscapes at all, and whether editors make them. */
  links?: boolean;
};

/** Which decisions of the organization to change. Those that are left out stay. */
export type SettingsFields = {
  ai?: boolean | null;
  aiModels?: Array<string> | null;
  /** Only a person changes this. */
  assistants?: string | null;
  editorsInvite?: boolean | null;
  editorsShare?: boolean | null;
  /** Only a person changes this. */
  integrations?: boolean | null;
  /** `curved`, `straight` or `orthogonal`. */
  line?: string | null;
  links?: boolean | null;
};

/** One field that was changed, or a whole record that came or went. */
export type Single = {
  after?: unknown;
  /** As people read it: names instead of ids, and without keys and passwords. If it's long, neither this nor `after` is there. */
  before?: unknown;
  /** Missing if all of the record came or went. */
  field?: string;
  how: How;
  id: string;
  kind: string;
  /** What it was called then. */
  name: string;
  /** What the field is about, such as the object of a place on a diagram. */
  of?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type SinglePage = {
  items: Array<Single>;
  /** Missing at the end. */
  next?: string | null;
};

/** Which model a link shows. */
export type Source = {
  kind: "live";
} | {
  id: string;
  kind: "version";
} | {
  id: string;
  kind: "draft";
};

export type Status = "live" | "future" | "deprecated" | "removed";

/** A step that has nothing chosen yet has `None` for it. */
export type Step = {
  detail?: string;
  id: string;
  title?: string;
} & ({
  kind: "introduction";
} | {
  kind: "information";
} | {
  kind: "conclusion";
} | {
  kind: "process";
  object?: string | null;
} | {
  connection?: string | null;
  from?: string | null;
  kind: "message";
  /** Whether it's an answer, which goes against the connection's own direction. */
  response?: boolean;
  to?: string | null;
} | {
  kind: "alternate";
  paths?: Array<Path>;
} | {
  kind: "parallel";
  paths?: Array<Path>;
} | {
  flow?: string | null;
  kind: "subflow";
});

/** What looks different on one diagram. The values are those of an element. */
export type Style = {
  background?: string | null;
  fillStyle?: string | null;
  opacity?: number | null;
  roughness?: number | null;
  stroke?: string | null;
  strokeStyle?: string | null;
  strokeWidth?: number | null;
};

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

/** What another program is sent. `R` is the record as it is in the model. */
export type TagEvent = {
  data: TagTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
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

/** What another program is sent. `R` is the record as it is in the model. */
export type TagGroupEvent = {
  data: TagGroupTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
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

export type TagGroupTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: TagGroup | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type TagPage = {
  items: Array<Tag>;
  /** Missing at the end. */
  next?: string | null;
};

export type TagTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Tag | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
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

/** What another program is sent. `R` is the record as it is in the model. */
export type TechnologyEvent = {
  data: TechnologyTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type TechnologyPage = {
  items: Array<Technology>;
  /** Missing at the end. */
  next?: string | null;
};

export type TechnologySource = "built-in" | "common";

export type TechnologyTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Technology | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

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

/** A version, without the model in it. */
export type VersionRecord = {
  /** Who kept it. Only if it's new. */
  author?: string | null;
  id: string;
  name?: string | null;
  notes?: string | null;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type VersionRecordEvent = {
  data: VersionRecordTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

export type VersionRecordTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: VersionRecord | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

/** What somebody wants others to see first. With the ids that the landscape has. */
export type View = {
  /** The point of the diagram that's in the middle, and how large it is, 1 being as drawn. */
  camera?: Array<number> | null;
  dark?: boolean | null;
  diagram?: string | null;
  flow?: string | null;
  focus?: Array<Wanted>;
  hide?: Array<Wanted>;
  /** The object or connection that's selected. */
  select?: string | null;
  step?: string | null;
};

export type Wanted = {
  about: string;
  value: string;
};

/** A webhook with what signatures are checked with. It's told this once. */
export type WithSecret = {
  active: boolean;
  created: number;
  events: Array<string>;
  /** Since when nothing gets through. */
  failing?: number | null;
  id: string;
  /** Null for all of them, also those that come later. */
  landscapes?: Array<string> | null;
  madeBy: string;
  name: string;
  /** If the server turned it off: `failing` as nothing got through for too long, `gone` as the answer was 410, or `secret-gone` as the server can't make its secret any more. */
  offWhy?: string | null;
  /** Until when it's also signed with the secret before this one. */
  oldEnds?: number | null;
  /** Missing if it's the same request again, with an `Idempotency-Key`. */
  secret?: string | null;
  url: string;
  /** How many events weren't sent yet. */
  waiting: number;
  /** Why that is: `answered`, `no-address`, `no-connection` or `too-slow`. */
  why?: string | null;
  /** When something got through the last time. */
  worked?: number | null;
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
  'comments.create': { method: 'POST', path: '/landscapes/{landscape}/comments', file: false, body: 'application/json' },
  'comments.delete': { method: 'DELETE', path: '/landscapes/{landscape}/comments/{comment}', file: false, body: null },
  'comments.get': { method: 'GET', path: '/landscapes/{landscape}/comments/{comment}', file: false, body: null },
  'comments.list': { method: 'GET', path: '/landscapes/{landscape}/comments', file: false, body: null },
  'comments.readers': { method: 'GET', path: '/landscapes/{landscape}/readers', file: false, body: null },
  'comments.update': { method: 'PATCH', path: '/landscapes/{landscape}/comments/{comment}', file: false, body: 'application/json' },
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
  'history.changes': { method: 'GET', path: '/landscapes/{landscape}/history/{event}/changes', file: false, body: null },
  'history.get': { method: 'GET', path: '/landscapes/{landscape}/history/{event}', file: false, body: null },
  'history.list': { method: 'GET', path: '/landscapes/{landscape}/history', file: false, body: null },
  'invitations.create': { method: 'POST', path: '/organizations/{organization}/invitations', file: false, body: 'application/json' },
  'invitations.list': { method: 'GET', path: '/organizations/{organization}/invitations', file: false, body: null },
  'invitations.revoke': { method: 'DELETE', path: '/organizations/{organization}/invitations/{invitation}', file: false, body: null },
  'landscapeTechnologies.create': { method: 'POST', path: '/landscapes/{landscape}/technologies', file: false, body: 'application/json' },
  'landscapeTechnologies.delete': { method: 'DELETE', path: '/landscapes/{landscape}/technologies/{technology}', file: false, body: null },
  'landscapeTechnologies.get': { method: 'GET', path: '/landscapes/{landscape}/technologies/{technology}', file: false, body: null },
  'landscapeTechnologies.list': { method: 'GET', path: '/landscapes/{landscape}/technologies', file: false, body: null },
  'landscapeTechnologies.update': { method: 'PATCH', path: '/landscapes/{landscape}/technologies/{technology}', file: false, body: 'application/json' },
  'landscapes.copy': { method: 'POST', path: '/landscapes/{landscape}/copy', file: false, body: 'application/json' },
  'landscapes.create': { method: 'POST', path: '/landscapes', file: false, body: 'application/json' },
  'landscapes.delete': { method: 'DELETE', path: '/landscapes/{landscape}', file: false, body: null },
  'landscapes.duplicate': { method: 'POST', path: '/landscapes/{landscape}/duplicate', file: false, body: 'application/json' },
  'landscapes.get': { method: 'GET', path: '/landscapes/{landscape}', file: false, body: null },
  'landscapes.list': { method: 'GET', path: '/landscapes', file: false, body: null },
  'landscapes.preview-copy': { method: 'POST', path: '/landscapes/{landscape}/copy/preview', file: false, body: 'application/json' },
  'landscapes.update': { method: 'PATCH', path: '/landscapes/{landscape}', file: false, body: 'application/json' },
  'links.create': { method: 'POST', path: '/landscapes/{landscape}/links', file: false, body: 'application/json' },
  'links.delete': { method: 'DELETE', path: '/landscapes/{landscape}/links/{link}', file: false, body: null },
  'links.get': { method: 'GET', path: '/landscapes/{landscape}/links/{link}', file: false, body: null },
  'links.list': { method: 'GET', path: '/landscapes/{landscape}/links', file: false, body: null },
  'links.rotate': { method: 'POST', path: '/landscapes/{landscape}/links/{link}/rotate', file: false, body: null },
  'links.update': { method: 'PATCH', path: '/landscapes/{landscape}/links/{link}', file: false, body: 'application/json' },
  'members.delete': { method: 'DELETE', path: '/organizations/{organization}/members/{member}', file: false, body: null },
  'members.get': { method: 'GET', path: '/organizations/{organization}/members/{member}', file: false, body: null },
  'members.list': { method: 'GET', path: '/organizations/{organization}/members', file: false, body: null },
  'members.update': { method: 'PATCH', path: '/organizations/{organization}/members/{member}', file: false, body: 'application/json' },
  'objects.create': { method: 'POST', path: '/landscapes/{landscape}/objects', file: false, body: 'application/json' },
  'objects.csv': { method: 'GET', path: '/landscapes/{landscape}/objects.csv', file: true, body: null },
  'objects.delete': { method: 'DELETE', path: '/landscapes/{landscape}/objects/{object}', file: false, body: null },
  'objects.dependencies': { method: 'GET', path: '/landscapes/{landscape}/objects/{object}/dependencies', file: false, body: null },
  'objects.dependenciesJson': { method: 'GET', path: '/landscapes/{landscape}/dependencies.json', file: true, body: null },
  'objects.get': { method: 'GET', path: '/landscapes/{landscape}/objects/{object}', file: false, body: null },
  'objects.list': { method: 'GET', path: '/landscapes/{landscape}/objects', file: false, body: null },
  'objects.update': { method: 'PATCH', path: '/landscapes/{landscape}/objects/{object}', file: false, body: 'application/json' },
  'organization-history.get': { method: 'GET', path: '/organizations/{organization}/history/{event}', file: false, body: null },
  'organization-history.list': { method: 'GET', path: '/organizations/{organization}/history', file: false, body: null },
  'organization-statistics.by-entity': { method: 'GET', path: '/organizations/{organization}/statistics/by-entity', file: false, body: null },
  'organization-statistics.by-type': { method: 'GET', path: '/organizations/{organization}/statistics/by-type', file: false, body: null },
  'organizations.get': { method: 'GET', path: '/organizations/{organization}', file: false, body: null },
  'organizations.list': { method: 'GET', path: '/organizations', file: false, body: null },
  'organizations.update': { method: 'PATCH', path: '/organizations/{organization}', file: false, body: 'application/json' },
  'replies.create': { method: 'POST', path: '/landscapes/{landscape}/comments/{comment}/replies', file: false, body: 'application/json' },
  'replies.delete': { method: 'DELETE', path: '/landscapes/{landscape}/comments/{comment}/replies/{reply}', file: false, body: null },
  'replies.get': { method: 'GET', path: '/landscapes/{landscape}/comments/{comment}/replies/{reply}', file: false, body: null },
  'replies.list': { method: 'GET', path: '/landscapes/{landscape}/comments/{comment}/replies', file: false, body: null },
  'replies.update': { method: 'PATCH', path: '/landscapes/{landscape}/comments/{comment}/replies/{reply}', file: false, body: 'application/json' },
  'reverts.create': { method: 'POST', path: '/landscapes/{landscape}/reverts', file: false, body: 'application/json' },
  'reverts.get': { method: 'GET', path: '/landscapes/{landscape}/reverts/{revert}', file: false, body: null },
  'reverts.list': { method: 'GET', path: '/landscapes/{landscape}/reverts', file: false, body: null },
  'search.all': { method: 'GET', path: '/search', file: false, body: null },
  'search.landscape': { method: 'GET', path: '/landscapes/{landscape}/search', file: false, body: null },
  'statistics.by-entity': { method: 'GET', path: '/landscapes/{landscape}/statistics/by-entity', file: false, body: null },
  'statistics.by-type': { method: 'GET', path: '/landscapes/{landscape}/statistics/by-type', file: false, body: null },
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
  'webhookEvents.list': { method: 'GET', path: '/webhook-events', file: false, body: null },
  'webhookEvents.resend': { method: 'POST', path: '/webhooks/{webhook}/events/{event}/resend', file: false, body: null },
  'webhookEvents.types': { method: 'GET', path: '/webhook-events/types', file: false, body: null },
  'webhooks.create': { method: 'POST', path: '/webhooks', file: false, body: 'application/json' },
  'webhooks.delete': { method: 'DELETE', path: '/webhooks/{webhook}', file: false, body: null },
  'webhooks.get': { method: 'GET', path: '/webhooks/{webhook}', file: false, body: null },
  'webhooks.list': { method: 'GET', path: '/webhooks', file: false, body: null },
  'webhooks.secret': { method: 'POST', path: '/webhooks/{webhook}/secret', file: false, body: 'application/json' },
  'webhooks.update': { method: 'PATCH', path: '/webhooks/{webhook}', file: false, body: 'application/json' },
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

export class Comments {
  constructor(private readonly call: Call) {}

  /** Comments on a diagram or on something that's on it. Whoever is mentioned hears of it. Needs a key that can write. */
  create(at: { landscape: string }, body: NewComment, options?: Changing): Promise<Comment> {
    return this.call.one('comments.create', at, body, options) as Promise<Comment>;
  }

  /** Deletes a comment with its answers. If others answered, only a key for admins can. Needs a key that can write. */
  delete(at: { landscape: string; comment: string }, options?: Changing): Promise<void> {
    return this.call.one('comments.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a comment. Needs a key that can read. */
  get(at: { landscape: string; comment: string }, options?: Looking): Promise<Comment> {
    return this.call.one('comments.get', at, undefined, options) as Promise<Comment>;
  }

  /** Lists comments, the newest first. Needs a key that can read. */
  list(at: { landscape: string; by?: string; category?: Category; diagram?: string; draft?: string; mentions?: string; object?: string; pinned?: boolean; resolved?: boolean; text?: string; cursor?: string; limit?: number }, options?: Looking): Promise<CommentPage> {
    return this.call.one('comments.list', at, undefined, options) as Promise<CommentPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; by?: string; category?: Category; diagram?: string; draft?: string; mentions?: string; object?: string; pinned?: boolean; resolved?: boolean; text?: string; limit?: number }, options?: Looking): AsyncIterable<Comment> {
    return this.call.all('comments.list', at, options) as AsyncIterable<Comment>;
  }

  /** Lists the people who may look at a landscape, and so can be mentioned. Needs a key that can read. */
  readers(at: { landscape: string; cursor?: string; limit?: number }, options?: Looking): Promise<ReaderPage> {
    return this.call.one('comments.readers', at, undefined, options) as Promise<ReaderPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  readersAll(at: { landscape: string; limit?: number }, options?: Looking): AsyncIterable<Reader> {
    return this.call.all('comments.readers', at, options) as AsyncIterable<Reader>;
  }

  /** Resolves a comment or opens it again, or changes what it says, where it is, or its category. Needs a key that can write. */
  update(at: { landscape: string; comment: string }, body: CommentFields, options?: Changing): Promise<Comment> {
    return this.call.one('comments.update', at, body, options) as Promise<Comment>;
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

export class History {
  constructor(private readonly call: Call) {}

  /** Lists what was changed by it one by one, with what was there before. Needs a key that can read. */
  changes(at: { landscape: string; event: string; cursor?: string; limit?: number }, options?: Looking): Promise<SinglePage> {
    return this.call.one('history.changes', at, undefined, options) as Promise<SinglePage>;
  }

  /** The same, one after the other, however many pages that takes. */
  changesAll(at: { landscape: string; event: string; limit?: number }, options?: Looking): AsyncIterable<Single> {
    return this.call.all('history.changes', at, options) as AsyncIterable<Single>;
  }

  /** Gives something that was done to a landscape, with how much of each kind it touched. Needs a key that can read. */
  get(at: { landscape: string; event: string }, options?: Looking): Promise<EventDetails> {
    return this.call.one('history.get', at, undefined, options) as Promise<EventDetails>;
  }

  /** Lists what was done to a landscape, the latest first. Needs a key that can read. */
  list(at: { landscape: string; by?: string; deed?: Done; from?: string; kind?: string; record?: string; to?: string; cursor?: string; limit?: number }, options?: Looking): Promise<EventPage> {
    return this.call.one('history.list', at, undefined, options) as Promise<EventPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; by?: string; deed?: Done; from?: string; kind?: string; record?: string; to?: string; limit?: number }, options?: Looking): AsyncIterable<Event> {
    return this.call.all('history.list', at, options) as AsyncIterable<Event>;
  }
}

export class Invitations {
  constructor(private readonly call: Call) {}

  /** Invites people by mail. If the server sends none, the answer has the address of each invitation, this once. Needs a key that can look after the organization. */
  create(at: { organization: string }, body: Inviting, options?: Changing): Promise<AllInvited> {
    return this.call.one('invitations.create', at, body, options) as Promise<AllInvited>;
  }

  /** Lists invitations, the newest first. Needs a key that can look after the organization. */
  list(at: { organization: string; state?: InvitationState; cursor?: string; limit?: number }, options?: Looking): Promise<InvitationPage> {
    return this.call.one('invitations.list', at, undefined, options) as Promise<InvitationPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { organization: string; state?: InvitationState; limit?: number }, options?: Looking): AsyncIterable<Invitation> {
    return this.call.all('invitations.list', at, options) as AsyncIterable<Invitation>;
  }

  /** Withdraws an invitation that nobody accepted yet. Needs a key that can look after the organization. */
  revoke(at: { organization: string; invitation: string }, options?: Changing): Promise<void> {
    return this.call.one('invitations.revoke', at, undefined, options) as Promise<void>;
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

export class Landscapes {
  constructor(private readonly call: Call) {}

  /** Copies a landscape to another organization, for which it needs a key too. Needs a key that can look after the organization. */
  copy(at: { landscape: string }, body: CopyingTo, options?: Changing): Promise<LandscapeSummary> {
    return this.call.one('landscapes.copy', at, body, options) as Promise<LandscapeSummary>;
  }

  /** Adds a landscape: an empty one, or with what's in a project. Needs a key that can look after the organization. */
  create(body: NewLandscape, options?: Changing): Promise<LandscapeDetails> {
    return this.call.one('landscapes.create', {}, body, options) as Promise<LandscapeDetails>;
  }

  /** Takes a landscape away from everybody. Needs a key that can look after the organization. */
  delete(at: { landscape: string }, options?: Changing): Promise<void> {
    return this.call.one('landscapes.delete', at, undefined, options) as Promise<void>;
  }

  /** Makes another landscape in the same organization with all that's in this one now. Needs a key that can look after the organization. */
  duplicate(at: { landscape: string }, body: Duplicating, options?: Changing): Promise<LandscapeDetails> {
    return this.call.one('landscapes.duplicate', at, body, options) as Promise<LandscapeDetails>;
  }

  /** Gives a landscape, without what's in it. Needs a key that can read. */
  get(at: { landscape: string }, options?: Looking): Promise<LandscapeDetails> {
    return this.call.one('landscapes.get', at, undefined, options) as Promise<LandscapeDetails>;
  }

  /** Lists the landscapes that the key is for, by name. Needs a key that can read. */
  list(at: { text?: string; cursor?: string; limit?: number } = {}, options?: Looking): Promise<LandscapeSummaryPage> {
    return this.call.one('landscapes.list', at, undefined, options) as Promise<LandscapeSummaryPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { text?: string; limit?: number } = {}, options?: Looking): AsyncIterable<LandscapeSummary> {
    return this.call.all('landscapes.list', at, options) as AsyncIterable<LandscapeSummary>;
  }

  /** Tells what a copy to another organization would have, and what would stay behind. Needs a key that can look after the organization. */
  previewCopy(at: { landscape: string }, body: CopyingTo, options?: Changing): Promise<CopyPreview> {
    return this.call.one('landscapes.preview-copy', at, body, options) as Promise<CopyPreview>;
  }

  /** Changes the name or the description of a landscape. Needs a key that can write. */
  update(at: { landscape: string }, body: LandscapeFields, options?: Changing): Promise<LandscapeDetails> {
    return this.call.one('landscapes.update', at, body, options) as Promise<LandscapeDetails>;
  }
}

export class Links {
  constructor(private readonly call: Call) {}

  /** Makes a link for people without an account. Its address is told this once. Needs a key that can write. */
  create(at: { landscape: string }, body: NewLink, options?: Changing): Promise<GivenLink> {
    return this.call.one('links.create', at, body, options) as Promise<GivenLink>;
  }

  /** Revokes a link for good. Whoever has it open sees nothing any more. Needs a key that can write. */
  delete(at: { landscape: string; link: string }, options?: Changing): Promise<void> {
    return this.call.one('links.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a link without its address, which nobody has any more. Needs a key that can write. */
  get(at: { landscape: string; link: string }, options?: Looking): Promise<LinkInfo> {
    return this.call.one('links.get', at, undefined, options) as Promise<LinkInfo>;
  }

  /** Lists the links to a landscape, the newest first, without their addresses. Needs a key that can write. */
  list(at: { landscape: string; cursor?: string; limit?: number }, options?: Looking): Promise<LinkInfoPage> {
    return this.call.one('links.list', at, undefined, options) as Promise<LinkInfoPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; limit?: number }, options?: Looking): AsyncIterable<LinkInfo> {
    return this.call.all('links.list', at, options) as AsyncIterable<LinkInfo>;
  }

  /** Gives a link another address, which is told this once, and closes the one before. Needs a key that can write. */
  rotate(at: { landscape: string; link: string }, options?: Changing): Promise<GivenLink> {
    return this.call.one('links.rotate', at, undefined, options) as Promise<GivenLink>;
  }

  /** Changes a link: its name, password, end, how much it shows, or which pages can have it in a frame. Needs a key that can write. */
  update(at: { landscape: string; link: string }, body: ChangedLink, options?: Changing): Promise<LinkInfo> {
    return this.call.one('links.update', at, body, options) as Promise<LinkInfo>;
  }
}

export class Members {
  constructor(private readonly call: Call) {}

  /** Takes somebody out of the organization, unless they're an admin. Needs a key that can look after the organization. */
  delete(at: { organization: string; member: string }, options?: Changing): Promise<void> {
    return this.call.one('members.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives somebody of the organization. Needs a key that can read. */
  get(at: { organization: string; member: string }, options?: Looking): Promise<Member> {
    return this.call.one('members.get', at, undefined, options) as Promise<Member>;
  }

  /** Lists the people of the organization by name. Only a key for admins sees their addresses and what they were given. Needs a key that can read. */
  list(at: { organization: string; role?: Role; text?: string; cursor?: string; limit?: number }, options?: Looking): Promise<MemberPage> {
    return this.call.one('members.list', at, undefined, options) as Promise<MemberPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { organization: string; role?: Role; text?: string; limit?: number }, options?: Looking): AsyncIterable<Member> {
    return this.call.all('members.list', at, options) as AsyncIterable<Member>;
  }

  /** Changes what somebody may do. Admins are only made and changed by people. Needs a key that can look after the organization. */
  update(at: { organization: string; member: string }, body: MemberFields, options?: Changing): Promise<Member> {
    return this.call.one('members.update', at, body, options) as Promise<Member>;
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

export class OrganizationHistory {
  constructor(private readonly call: Call) {}

  /** Gives something that was done to one of them. Needs a key that can read. */
  get(at: { organization: string; event: string }, options?: Looking): Promise<EventDetails> {
    return this.call.one('organization-history.get', at, undefined, options) as Promise<EventDetails>;
  }

  /** Lists what was done to all landscapes that the key is for, the latest first. Needs a key that can read. */
  list(at: { organization: string; by?: string; deed?: Done; from?: string; kind?: string; landscape?: string; record?: string; to?: string; cursor?: string; limit?: number }, options?: Looking): Promise<EventPage> {
    return this.call.one('organization-history.list', at, undefined, options) as Promise<EventPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { organization: string; by?: string; deed?: Done; from?: string; kind?: string; landscape?: string; record?: string; to?: string; limit?: number }, options?: Looking): AsyncIterable<Event> {
    return this.call.all('organization-history.list', at, options) as AsyncIterable<Event>;
  }
}

export class OrganizationStatistics {
  constructor(private readonly call: Call) {}

  /** Lists the records that were changed in all of them, those with the most changes first. Needs a key that can read. */
  byEntity(at: { organization: string; from?: string; kind?: string; record?: string; to?: string; cursor?: string; limit?: number }, options?: Looking): Promise<EntityPage> {
    return this.call.one('organization-statistics.by-entity', at, undefined, options) as Promise<EntityPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  byEntityAll(at: { organization: string; from?: string; kind?: string; record?: string; to?: string; limit?: number }, options?: Looking): AsyncIterable<Entity> {
    return this.call.all('organization-statistics.by-entity', at, options) as AsyncIterable<Entity>;
  }

  /** Counts what was done to all landscapes that the key is for. Needs a key that can read. */
  byType(at: { organization: string; from?: string; to?: string }, options?: Looking): Promise<ByType> {
    return this.call.one('organization-statistics.by-type', at, undefined, options) as Promise<ByType>;
  }
}

export class Organizations {
  constructor(private readonly call: Call) {}

  /** Gives the organization, with what it decided. Needs a key that can read. */
  get(at: { organization: string }, options?: Looking): Promise<Organization> {
    return this.call.one('organizations.get', at, undefined, options) as Promise<Organization>;
  }

  /** Lists the organization of the key, which is the only one. Needs a key that can read. */
  list(at: { cursor?: string; limit?: number } = {}, options?: Looking): Promise<OrganizationPage> {
    return this.call.one('organizations.list', at, undefined, options) as Promise<OrganizationPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { limit?: number } = {}, options?: Looking): AsyncIterable<Organization> {
    return this.call.all('organizations.list', at, options) as AsyncIterable<Organization>;
  }

  /** Changes the name of the organization, or its settings one by one. Needs a key that can look after the organization. */
  update(at: { organization: string }, body: OrganizationFields, options?: Changing): Promise<Organization> {
    return this.call.one('organizations.update', at, body, options) as Promise<Organization>;
  }
}

export class Replies {
  constructor(private readonly call: Call) {}

  /** Answers a comment. Who began it and who was mentioned hear of it. Needs a key that can write. */
  create(at: { landscape: string; comment: string }, body: NewReply, options?: Changing): Promise<Reply> {
    return this.call.one('replies.create', at, body, options) as Promise<Reply>;
  }

  /** Deletes an answer. One of somebody else only with a key for admins. Needs a key that can write. */
  delete(at: { landscape: string; comment: string; reply: string }, options?: Changing): Promise<void> {
    return this.call.one('replies.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives an answer. Needs a key that can read. */
  get(at: { landscape: string; comment: string; reply: string }, options?: Looking): Promise<Reply> {
    return this.call.one('replies.get', at, undefined, options) as Promise<Reply>;
  }

  /** Lists the answers to a comment, the first one first. Needs a key that can read. */
  list(at: { landscape: string; comment: string; cursor?: string; limit?: number }, options?: Looking): Promise<ReplyPage> {
    return this.call.one('replies.list', at, undefined, options) as Promise<ReplyPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; comment: string; limit?: number }, options?: Looking): AsyncIterable<Reply> {
    return this.call.all('replies.list', at, options) as AsyncIterable<Reply>;
  }

  /** Changes what an answer says, which only who gave it can. Needs a key that can write. */
  update(at: { landscape: string; comment: string; reply: string }, body: ReplyFields, options?: Changing): Promise<Reply> {
    return this.call.one('replies.update', at, body, options) as Promise<Reply>;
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

export class Search {
  constructor(private readonly call: Call) {}

  /** Finds things by name in all landscapes that the key is for, the best first. Needs a key that can read. */
  all(at: { text?: string; cursor?: string; limit?: number } = {}, options?: Looking): Promise<HitPage> {
    return this.call.one('search.all', at, undefined, options) as Promise<HitPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  allAll(at: { text?: string; limit?: number } = {}, options?: Looking): AsyncIterable<Hit> {
    return this.call.all('search.all', at, options) as AsyncIterable<Hit>;
  }

  /** Finds things in a landscape by name, the best first. Needs a key that can read. */
  landscape(at: { landscape: string; text?: string; cursor?: string; limit?: number }, options?: Looking): Promise<HitPage> {
    return this.call.one('search.landscape', at, undefined, options) as Promise<HitPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  landscapeAll(at: { landscape: string; text?: string; limit?: number }, options?: Looking): AsyncIterable<Hit> {
    return this.call.all('search.landscape', at, options) as AsyncIterable<Hit>;
  }
}

export class Statistics {
  constructor(private readonly call: Call) {}

  /** Lists the records that were changed, those with the most changes first. Needs a key that can read. */
  byEntity(at: { landscape: string; from?: string; kind?: string; record?: string; to?: string; cursor?: string; limit?: number }, options?: Looking): Promise<EntityPage> {
    return this.call.one('statistics.by-entity', at, undefined, options) as Promise<EntityPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  byEntityAll(at: { landscape: string; from?: string; kind?: string; record?: string; to?: string; limit?: number }, options?: Looking): AsyncIterable<Entity> {
    return this.call.all('statistics.by-entity', at, options) as AsyncIterable<Entity>;
  }

  /** Counts what was done to a landscape by what kind of deed it was, and by kind of record. Needs a key that can read. */
  byType(at: { landscape: string; from?: string; to?: string }, options?: Looking): Promise<ByType> {
    return this.call.one('statistics.by-type', at, undefined, options) as Promise<ByType>;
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

export class WebhookEvents {
  constructor(private readonly call: Call) {}

  /** Lists what was sent in the last 30 days, the last first. Needs a key that can look after the organization. */
  list(at: { landscape?: string; state?: string; type?: string; webhook?: string; cursor?: string; limit?: number } = {}, options?: Looking): Promise<DeliveryPage> {
    return this.call.one('webhookEvents.list', at, undefined, options) as Promise<DeliveryPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape?: string; state?: string; type?: string; webhook?: string; limit?: number } = {}, options?: Looking): AsyncIterable<Delivery> {
    return this.call.all('webhookEvents.list', at, options) as AsyncIterable<Delivery>;
  }

  /** Sends an event again, with the same id. Needs a key that can look after the organization. */
  resend(at: { webhook: string; event: string }, options?: Changing): Promise<void> {
    return this.call.one('webhookEvents.resend', at, undefined, options) as Promise<void>;
  }

  /** Lists what a webhook can be told of. Needs a key that can look after the organization. */
  types(options?: Looking): Promise<Array<Family>> {
    return this.call.one('webhookEvents.types', {}, undefined, options) as Promise<Array<Family>>;
  }
}

export class Webhooks {
  constructor(private readonly call: Call) {}

  /** Adds a webhook, and gives its secret this once. Needs a key that can look after the organization. */
  create(body: NewHook, options?: Changing): Promise<WithSecret> {
    return this.call.one('webhooks.create', {}, body, options) as Promise<WithSecret>;
  }

  /** Deletes a webhook with its history. Needs a key that can look after the organization. */
  delete(at: { webhook: string }, options?: Changing): Promise<void> {
    return this.call.one('webhooks.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a webhook. Needs a key that can look after the organization. */
  get(at: { webhook: string }, options?: Looking): Promise<HookInfo> {
    return this.call.one('webhooks.get', at, undefined, options) as Promise<HookInfo>;
  }

  /** Lists the webhooks of the organization by name. Needs a key that can look after the organization. */
  list(at: { cursor?: string; limit?: number } = {}, options?: Looking): Promise<HookInfoPage> {
    return this.call.one('webhooks.list', at, undefined, options) as Promise<HookInfoPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { limit?: number } = {}, options?: Looking): AsyncIterable<HookInfo> {
    return this.call.all('webhooks.list', at, options) as AsyncIterable<HookInfo>;
  }

  /** Gives a webhook another secret. Needs a key that can look after the organization. */
  secret(at: { webhook: string }, body: Rotation, options?: Changing): Promise<Secret> {
    return this.call.one('webhooks.secret', at, body, options) as Promise<Secret>;
  }

  /** Changes a webhook, or turns it on or off. Needs a key that can look after the organization. */
  update(at: { webhook: string }, body: HookFields, options?: Changing): Promise<HookInfo> {
    return this.call.one('webhooks.update', at, body, options) as Promise<HookInfo>;
  }
}

/** Everything, in groups. */
export abstract class Groups {
  readonly catalog: Catalog;
  readonly comments: Comments;
  readonly connections: Connections;
  readonly decisions: Decisions;
  readonly domains: Domains;
  readonly drafts: Drafts;
  readonly history: History;
  readonly invitations: Invitations;
  readonly landscapeTechnologies: LandscapeTechnologies;
  readonly landscapes: Landscapes;
  readonly links: Links;
  readonly members: Members;
  readonly objects: Objects;
  readonly organizationHistory: OrganizationHistory;
  readonly organizationStatistics: OrganizationStatistics;
  readonly organizations: Organizations;
  readonly replies: Replies;
  readonly reverts: Reverts;
  readonly search: Search;
  readonly statistics: Statistics;
  readonly tagGroups: TagGroups;
  readonly tags: Tags;
  readonly teams: Teams;
  readonly technologies: Technologies;
  readonly versions: Versions;
  readonly webhookEvents: WebhookEvents;
  readonly webhooks: Webhooks;

  constructor(call: Call) {
    this.catalog = new Catalog(call);
    this.comments = new Comments(call);
    this.connections = new Connections(call);
    this.decisions = new Decisions(call);
    this.domains = new Domains(call);
    this.drafts = new Drafts(call);
    this.history = new History(call);
    this.invitations = new Invitations(call);
    this.landscapeTechnologies = new LandscapeTechnologies(call);
    this.landscapes = new Landscapes(call);
    this.links = new Links(call);
    this.members = new Members(call);
    this.objects = new Objects(call);
    this.organizationHistory = new OrganizationHistory(call);
    this.organizationStatistics = new OrganizationStatistics(call);
    this.organizations = new Organizations(call);
    this.replies = new Replies(call);
    this.reverts = new Reverts(call);
    this.search = new Search(call);
    this.statistics = new Statistics(call);
    this.tagGroups = new TagGroups(call);
    this.tags = new Tags(call);
    this.teams = new Teams(call);
    this.technologies = new Technologies(call);
    this.versions = new Versions(call);
    this.webhookEvents = new WebhookEvents(call);
    this.webhooks = new Webhooks(call);
  }
}
