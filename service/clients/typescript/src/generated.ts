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

/** Where something answers. */
export type Address = {
  description?: string;
  url: string;
};

/** One of the two. A version is what it's compared with, and a text is what would take its place. */
export type Against = {
  /** Another text of it. */
  text?: string | null;
  /** The id of a version of the landscape in which it was another one. */
  version?: string | null;
};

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

/** The same, or one that a newer version of the app made. That's kept and not checked. */
export type AnyRuleCheck = RuleCheck | unknown;

/** The same, or one that a newer version of the app made. That's kept and not shown. */
export type AnyTileSource = TileSource | unknown;

/** What a technology is for, as far as the radar tells it apart. */
export type Area = "languages" | "frameworks" | "data" | "infrastructure";

/** A file that's attached to a document. What's in it is among the files of the project, under the same id. */
export type Attachment = {
  name: string;
  /** In bytes. */
  size?: number;
};

/** A board as it's listed, for somebody. */
export type BoardInfo = {
  /** What whoever asks may do with it. */
  access: Access;
  changed: number;
  changedBy: string;
  /** Whether it's only for those who were named. */
  closed: boolean;
  created: number;
  deleted?: number | null;
  folder: string;
  id: string;
  /** The landscape that it's in, if it isn't beside them. */
  landscape?: string | null;
  madeBy: string;
  /** Whether they decide whom it's for, and can delete it. */
  manages: boolean;
  name: string;
  organization: string;
  /** That of its last change. */
  revision: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type BoardInfoPage = {
  items: Array<BoardInfo>;
  /** Missing at the end. */
  next?: string | null;
};

/** Something that isn't as a rule wants it. It's worked out from the model by fixed rules, so asking again gives the same. */
export type Breach = {
  connections: Array<string>;
  /** Stays the same for as long as it's about the same. */
  key: string;
  /** Why it's left as it is. */
  left?: RuleException | null;
  /** What the rule is called. */
  name: string;
  objects: Array<RuleObject>;
  rule: string;
  severity: Severity;
  /** In one line. */
  title: string;
  /** Why the rule is there. */
  why: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type BreachPage = {
  items: Array<Breach>;
  /** Missing at the end. */
  next?: string | null;
};

/** What carries the messages of a channel. */
export type Broker = "kafka" | "nats" | "rabbitmq" | "sqs" | "redis" | "pulsar" | "other";

/** What somebody has because they're in a team. */
export type ByTeam = {
  access: Access;
  team: string;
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

/** The bytes of a file. */
export type Bytes = string;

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
  files?: boolean | null;
  hosts?: Array<string> | null;
  inside?: boolean | null;
  name?: string | null;
  password?: string | null;
  written?: boolean | null;
};

/** Something that messages go through, with who puts them in and who takes them out. */
export type Channel = {
  broker?: Broker;
  consumers?: Array<string>;
  created?: number;
  /** Markdown. */
  description?: string;
  format?: MessageFormat;
  id: string;
  name: string;
  /** The store in the model that stands for it, if there's one. */
  object?: string | null;
  producers?: Array<string>;
  schema?: string;
  /** What the broker calls it: a topic, a subject, a queue. */
  topic?: string;
  updated?: number;
};

export type ChannelFields = {
  broker?: Broker | null;
  consumers?: Array<string> | null;
  description?: string | null;
  format?: MessageFormat | null;
  name?: string | null;
  object?: string | null;
  producers?: Array<string> | null;
  schema?: string | null;
  topic?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ChannelPage = {
  items: Array<Channel>;
  /** Missing at the end. */
  next?: string | null;
};

/** What was found at one look at one place. */
export type ClusterLook = {
  by?: ClusterSeenBy;
  /** What the cluster is called. A later look at the same one in the same environment takes the place of this. */
  cluster: string;
  environment: string;
  id: string;
  /** Whether there was more than is kept. */
  more?: boolean;
  things: Array<RunningThing>;
  /** In milliseconds since 1970. */
  time: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ClusterLookPage = {
  items: Array<ClusterLook>;
  /** Missing at the end. */
  next?: string | null;
};

/** Where it's known from. */
export type ClusterSeenBy = "kubectl" | "file" | "manifests" | "server" | "told";

/** Where something is in the code. */
export type CodePlace = {
  /** Only if it's another one than that of the repository. */
  branch?: string;
  /** Counted from 1. */
  line?: number | null;
  /** A folder or a file, from the top of the repository on and with `/`. Empty for all of it. */
  path?: string;
  /** One of the repositories of the landscape, by its id. */
  repository: string;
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
  /** Whose it is to do something about it, and until when. It's done once it's resolved. */
  task?: Task | null;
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
  /** Makes a task of it, or null for none. */
  task?: NewTask | null;
  text?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type CommentPage = {
  items: Array<Comment>;
  /** Missing at the end. */
  next?: string | null;
};

/** Something that was said about a diagram or what's on it. */
export type CommentRecord = {
  /** What the diagram or the object is called. */
  about: string;
  category: Category;
  diagram: string;
  id: string;
  /** How many there are, with the answers. */
  messages: number;
  object?: string | null;
  /** If it's about a proposal. */
  proposal?: string | null;
  resolved: boolean;
  /** What somebody wrote. Only if the webhook is to have that. */
  text?: string | null;
  /** `new`, `answered`, `edited`, `resolved`, `reopened` or `deleted`. */
  what: string;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type CommentRecordEvent = {
  data: CommentRecordTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

export type CommentRecordTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: CommentRecord | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

/** What differs between an earlier and a later text of a contract. */
export type Compared = {
  /** Whether anything of it breaks others. */
  breaks: boolean;
  /** How many of each weight there are, and as `texts` how many descriptions are others. */
  count: Record<string, number>;
  /** Whether there are more than are listed. */
  cut: boolean;
  differences: Array<Different>;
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
  /** What kind of a connection it is, if somebody said so. */
  relation?: Relation | null;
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
  relation?: Relation | null;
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

/** All that's on a diagram, each by its id. */
export type Content = {
  /** The color behind all of it, white if there's none. */
  background?: string | null;
  /** What's drawn by hand over the objects, from the back to the front. The elements are those of Excalidraw. */
  drawing: Array<Record<string, unknown>>;
  /** The connections that are drawn. */
  edges: Record<string, EdgeView>;
  /** The objects on it, and where they are. */
  placements: Record<string, Placement>;
  /** The same behind the objects. */
  under: Array<Record<string, unknown>>;
};

/** What to change on a diagram. All that isn't said stays as it is. Null takes something off. */
export type ContentFields = {
  background?: string | null;
  /** Elements of Excalidraw over the objects. Of one that's there it's enough to say the fields that change. */
  drawing?: Record<string, Record<string, unknown> | null> | null;
  edges?: Record<string, EdgeFields | null> | null;
  /** Whether the connections of what's new on it are drawn. They are if nothing is said. */
  lines?: boolean | null;
  /** Objects to put where there's room, as the app does. Those that are on it already stay where they are. */
  place?: Array<string> | null;
  /** By their ids. For something new that's one of your own. */
  placements?: Record<string, PlacementFields | null> | null;
  /** The same behind the objects. One that was over them goes behind them. */
  under?: Record<string, Record<string, unknown> | null> | null;
};

/** What's read of the text of a contract. */
export type Contents = {
  /** The language with its version, such as OpenAPI 3.1.0, what it calls itself, its servers, its operations in groups, its types, and notes on what wasn't read. Without a text there's nothing in here. */
  contents: unknown;
  /** Why it can't be read, with the line if that's known. */
  trouble?: string | null;
};

/** What's agreed between those that offer an interface and those that use it. */
export type Contract = {
  /** The objects that use it. */
  consumers?: Array<string>;
  created?: number;
  /** Markdown. */
  description?: string;
  /** The file it's read from again when somebody asks for that. Beside the project's file if it isn't a full path. */
  file?: string;
  id: string;
  kind: ContractKind;
  name: string;
  /** The objects that offer it. */
  providers?: Array<string>;
  /** When that was read last, in milliseconds since 1970. */
  read?: number;
  servers?: Array<Address>;
  /** The contract itself, as it was written or last read. */
  text?: string;
  updated?: number;
  /** Where it can be looked at. It's only ever opened by a click. */
  url?: string;
  /** As people call it, such as 2.1. What the text says about itself can be another one. */
  version?: string;
};

export type ContractFields = {
  consumers?: Array<string> | null;
  description?: string | null;
  kind?: ContractKind | null;
  name?: string | null;
  providers?: Array<string> | null;
  servers?: Array<Address> | null;
  text?: string | null;
  url?: string | null;
  version?: string | null;
};

/** In which language a contract is written. */
export type ContractKind = "graphql" | "openapi" | "grpc" | "asyncapi" | "mcp";

/** A contract without its text, which can be long. */
export type ContractRow = {
  consumers: Array<string>;
  created: number;
  description: string;
  id: string;
  kind: ContractKind;
  name: string;
  providers: Array<string>;
  servers: Array<Address>;
  /** How long its text is, in bytes. */
  size: number;
  updated: number;
  url: string;
  version: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ContractRowPage = {
  items: Array<ContractRow>;
  /** Missing at the end. */
  next?: string | null;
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

/** A page with tiles. */
export type Dashboard = {
  created?: number;
  id: string;
  /** Whether links to the whole landscape and to parts of it have it too. */
  inLinks?: boolean;
  name: string;
  order?: number;
  tiles?: Array<Tile>;
  updated?: number;
};

/** A dashboard as it's to be. */
export type DashboardFields = {
  dashboard: Dashboard;
  /** What `updated` said when it was looked at. It's refused if somebody changed it since. Left out for a new one. */
  seen?: number | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DashboardPage = {
  items: Array<Dashboard>;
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

/** What another program is sent. `R` is the record as it is in the model. */
export type DecisionEvent = {
  data: DecisionTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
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

export type DecisionTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Decision | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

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

/** Four numbers about how things are brought to an environment. */
export type DeliveryNumbers = {
  /** The part that failed or was taken back, from 0 to 1. */
  changeFailureRate: Figure;
  /** How many days are counted. It's less than the weeks have if the first release that's known is younger. */
  days: number;
  environment: Named;
  /** Milliseconds from the commit until it's live, in the middle. */
  leadTime: Figure;
  /** The same time in parts, the first one first. */
  parts: Array<TimeSlice>;
  /** How many went live in a week. */
  perWeek: Figure;
  /** Milliseconds from going wrong until it was right again, in the middle. */
  timeToRight: Figure;
  weeks: number;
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

/** Something that can run, and where it does. */
export type Deployment = {
  /** For each environment, in their order. */
  environments: Array<RunsIn>;
  kind: ObjectKind;
  name: string;
  object: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DeploymentPage = {
  items: Array<Deployment>;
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
  /** For a deployment diagram, the environment that it shows. */
  environment?: string | null;
  group?: string | null;
  id: string;
  /** Where the key is, if it's on the diagram. What it says is made from what's shown. */
  key?: KeyPlace | null;
  /** For objects that don't lead to the first diagram inside them, the one they do lead to. */
  landings?: Record<string, string>;
  level: Level;
  name: string;
  /** The first diagram of a scope is where going into it leads. */
  order?: number;
  placements?: Record<string, Placement>;
  /** The object it looks into: a root, a system, an app or store, or a component. For the whole landscape it's the id of that. */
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

export type DiagramFields = {
  description?: string | null;
  environment?: string | null;
  group?: string | null;
  /** Where the key is. `null` takes it off. */
  key?: KeyPlace | null;
  /** Which diagram an object on it leads to, by the id of the object. */
  landings?: Record<string, string | null> | null;
  name?: string | null;
  order?: number | null;
  /** Another object or domain to look into. Everything on it has to fit there. */
  scope?: string | null;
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

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DiagramGroupPage = {
  items: Array<DiagramGroup>;
  /** Missing at the end. */
  next?: string | null;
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

/** A diagram without what's on it. */
export type DiagramInfo = {
  /** How many connections are drawn on it. */
  connections: number;
  created: number;
  description: string;
  /** Empty for a landscape diagram. */
  domain: string;
  /** How many elements are drawn by hand. */
  drawn: number;
  /** What a deployment diagram shows. */
  environment?: string | null;
  flows: number;
  /** The group it's listed in. */
  group?: string | null;
  id: string;
  /** Where the key is, if it has one. */
  key?: KeyPlace | null;
  /** For objects that don't lead to the first diagram inside of them, the one they do lead to. */
  landings: Record<string, string>;
  level: Level;
  name: string;
  /** How many objects are on it. */
  objects: number;
  /** Its place among those of the same scope. The first one is where going into the object leads. */
  order: number;
  /** The object it looks into. For a whole domain that's its root, and for a landscape diagram it's an id that no object has. */
  scope: string;
  updated: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DiagramInfoPage = {
  items: Array<DiagramInfo>;
  /** Missing at the end. */
  next?: string | null;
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

export type Different = {
  /** Where it is, from the outside in: an operation or a type, a part of it, and a field. */
  at: Array<string>;
  /** `added`, `changed` or `removed`. */
  how: string;
  /** `breaks`, `look` for what depends on how others use it, or `fine`. */
  weight: string;
  what: string;
};

/** Which ends of a connection have an arrowhead. */
export type Direction = "outgoing" | "none" | "both";

/** A page of its own, about any number of things. */
export type Document = {
  /** By the id of the file, which is where its contents are. */
  attachments?: Record<string, Attachment>;
  created?: number;
  decisions?: Array<string>;
  diagrams?: Array<string>;
  id: string;
  objects?: Array<string>;
  tags?: Array<string>;
  /** Markdown. */
  text?: string;
  title: string;
  updated?: number;
};

export type DocumentFields = {
  decisions?: Array<string> | null;
  diagrams?: Array<string> | null;
  objects?: Array<string> | null;
  tags?: Array<string> | null;
  text?: string | null;
  title?: string | null;
};

/** A document without its text. */
export type DocumentRow = {
  /** The files that are attached to it, by their ids. */
  attachments: Record<string, Attachment>;
  created: number;
  decisions: Array<string>;
  diagrams: Array<string>;
  id: string;
  objects: Array<string>;
  tags: Array<string>;
  title: string;
  updated: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type DocumentRowPage = {
  items: Array<DocumentRow>;
  /** Missing at the end. */
  next?: string | null;
};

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

/** A connection on a diagram. A new one needs `connection`. If it doesn't say which placements it's between, these are found. */
export type EdgeFields = {
  connection?: string | null;
  end?: Array<number> | null;
  frameId?: string | null;
  /** A placement, and not an object. */
  from?: string | null;
  groupIds?: Array<string> | null;
  /** Where the label is along the line, from 0 to 1. */
  labelAt?: number | null;
  locked?: boolean | null;
  /** Whether the connection is between things inside of these objects. */
  lower?: boolean | null;
  points?: Array<Array<number>> | null;
  route?: Route | null;
  start?: Array<number> | null;
  style?: StyleFields | null;
  to?: string | null;
  x?: number | null;
  y?: number | null;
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

/** A place where things run, such as Live or Staging. Nodes are in it, and it's what `parent` and `domain` of them name. */
export type Environment = {
  /** A color as in an element. */
  color?: string;
  created?: number;
  description?: string;
  id: string;
  name: string;
  order?: number;
  /** What people said about what runs there, by `namespace/kind/name`. */
  ties?: Record<string, RunningTie>;
  updated?: number;
};

export type EnvironmentFields = {
  color?: string | null;
  description?: string | null;
  name?: string | null;
  order?: number | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type EnvironmentPage = {
  items: Array<Environment>;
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

export type ExportFormat = "pdf" | "html" | "markdown" | "objects-csv" | "connections-csv" | "contracts-csv" | "channels-csv" | "dependencies" | "json" | "yaml" | "by-hand" | "structurizr" | "excalipanel" | "llms";

/** Objects and connections that have any of these. */
export type Facets = {
  status?: Array<Status>;
  tags?: Array<string>;
  teams?: Array<string>;
  technologies?: Array<string>;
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
  /** For programs: `sign-in`, `not-found`, `not-allowed`, `bad-request`, `conflict`, `wrong`, `both`, `behind`, `too-many`, `busy` or `broken`. */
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

/** One of the four. Either there's a value, or why there's none. */
export type Figure = {
  missing?: Missing | null;
  /** How many releases it was worked out from. */
  of: number;
  value?: number | null;
};

/** What holds for a file. */
export type FileGuard = {
  memories: Array<unknown>;
  /** The objects that it belongs to. */
  objects: Array<unknown>;
  others: Array<unknown>;
  owners: Array<string>;
  path: string;
  repository?: string | null;
  /** The rules for the file and for what it belongs to, by their ids. Those about code can be checked where the file is. */
  rules: Record<string, unknown>;
};

/** Something about a part of a file. */
export type FileIssue = {
  /** Which file it's in, if several were sent. */
  file?: string;
  /** Counted from 1, if it's known. */
  line?: number | null;
  message: string;
  /** Such as `objects[3].parent`. Empty if it's about all of the file. */
  path: string;
};

/** Something that's worth a look. It's worked out by fixed rules from the model, so asking again gives the same. */
export type Finding = {
  /** What one can do about it. */
  advice: string;
  /** The channel that it's about, if it's about one. */
  channel?: Part | null;
  connections: Array<string>;
  /** How many there are of what's counted, and from how many on it's found. Only of rules with a limit. */
  count?: number | null;
  /** Stays the same for as long as it's about the same. */
  key: string;
  left?: LeftAsItIs | null;
  limit?: number | null;
  /** The objects it's about, the most important first. For a ring these are its things in their order. */
  objects: Array<Part>;
  rule: Rule;
  severity: Severity;
  /** Who looks after it. */
  team?: Part | null;
  /** What was found, in one line. */
  title: string;
  /** Why it's as severe as that. */
  why: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type FindingPage = {
  items: Array<Finding>;
  /** Missing at the end. */
  next?: string | null;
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

/** A flow by itself. */
export type FlowAs = "dynamic" | "sequence";

/** What another program is sent. `R` is the record as it is in the model. */
export type FlowEvent = {
  data: FlowTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

/** `steps` replaces all of them. To change one, use the addresses of steps. */
export type FlowFields = {
  description?: string | null;
  diagram?: string | null;
  name?: string | null;
  order?: number | null;
  steps?: Array<StepFields> | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type FlowPage = {
  items: Array<Flow>;
  /** Missing at the end. */
  next?: string | null;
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

export type Format = "png" | "svg" | "pdf";

export type FoundKind = "domain" | "object" | "connection" | "diagram" | "flow" | "decision" | "contract" | "channel" | "document" | "step" | "environment";

/** A link, and its address if it was made just now. */
export type GivenLink = {
  /** Told this once, and kept nowhere. Whoever has it sees what the link shows. */
  address?: string | null;
  /** The code for a page that has it in a frame. */
  embed?: string | null;
  link: LinkInfo;
};

export type GroupFields = {
  name?: string | null;
  order?: number | null;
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
  texts?: boolean | null;
  url?: string | null;
};

/** A webhook as it's listed. Its secret was shown once, and is in no list. */
export type HookInfo = {
  active: boolean;
  created: number;
  events: Array<string>;
  /** Since when nothing gets through. */
  failing?: number | null;
  form: WebhookForm;
  id: string;
  /** Null for all of them, also those that come later. */
  landscapes?: Array<string> | null;
  madeBy: string;
  name: string;
  /** If the server turned it off: `failing` as nothing got through for too long, `gone` as the answer was 410, or `secret-gone` as the server can't make its secret any more. */
  offWhy?: string | null;
  /** Until when it's also signed with the secret before this one. */
  oldEnds?: number | null;
  /** Whether it also has what people wrote. */
  texts: boolean;
  /** For Slack, Teams and Discord only the server, as the rest is a secret. */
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

/** What an import does, or would do. */
export type ImportCheck = {
  /** What changes in the landscape, field by field. Without a field it's all of a record that comes or goes. */
  changes: Array<FieldChange>;
  counts: ImportCounts;
  /** What comes with it, such as what can't be on a diagram any more. */
  effects: Array<string>;
  /** Whether it can be imported. */
  fine: boolean;
  /** It was read as one of IcePanel's, which was only tried with files made for tests. */
  fromIcepanel: boolean;
  /** What's wrong. Nothing is imported before it's right. */
  issues: Array<FileIssue>;
  /** What should be looked at. */
  notes: Array<FileIssue>;
  /** Whether all of it is there already, so that nothing would change. */
  nothing: boolean;
  /** What's in the file and isn't imported, such as diagrams. */
  skipped: Array<LeftOut>;
  /** Which other tool it was written for: `Structurizr`, `LikeC4` or `Backstage`. */
  writtenFor?: string | null;
};

/** How many records of a file are new, change something, or are there already. */
export type ImportCounts = {
  changed: number;
  /** Those that are in none of the files any more, and are taken out. Only for what's written by hand. */
  gone?: number;
  new: number;
  same: number;
};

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

/** Something that takes a while. */
export type Job = {
  begun?: number | null;
  /** What an import did. */
  counts?: ImportCounts | null;
  created: number;
  ended?: number | null;
  id: string;
  kind: JobKind;
  landscape: string;
  problem?: JobProblem | null;
  /** From 0 to 100. */
  progress: number;
  result?: JobResult | null;
  /** The revision of the landscape that an import made, or that something else is of. */
  revision?: number | null;
  state: JobState;
};

export type JobKind = "import" | "export" | "picture";

/** A part of a list. With `next` as `cursor` there's more of it. */
export type JobPage = {
  items: Array<Job>;
  /** Missing at the end. */
  next?: string | null;
};

/** Why a job failed. */
export type JobProblem = {
  /** The same words as in the answers of other operations, such as `wrong` or `not-allowed`. */
  error: string;
  /** What's wrong with the file. */
  issues?: Array<FileIssue>;
  message: string;
  /** How many more there are. */
  more?: number;
};

/** What can be fetched. */
export type JobResult = {
  mime: string;
  name: string;
  /** In bytes. */
  size: number;
  /** When it's deleted. */
  until: number;
};

export type JobState = "waiting" | "running" | "done" | "failed";

/** Where the key of a diagram is, by its top left corner. */
export type KeyPlace = {
  x: number;
  y: number;
};

export type KnownWord = "update" | "keep";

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

/** A memory with whether it's to be looked at. */
export type LandscapeMemory = {
  /** The objects that it's about. Without any it's about all of the landscape. */
  about?: Array<MemoryAbout>;
  /** Who or what wrote it. */
  author?: string;
  /** When somebody last said that it's so. */
  confirmed?: number;
  confirmedBy?: string;
  created?: number;
  id: string;
  /** Always written, as whoever reads it elsewhere shouldn't have to know what it is without it. */
  kind?: MemoryKind;
  /** Why it's to be looked at again. Missing if it isn't. */
  look?: string | null;
  /** Whether a program wrote it and not a person. */
  program?: boolean;
  /** The newer one that took its place. It stays, and says so. */
  replacedBy?: string | null;
  /** The session of an agent that it comes from. */
  session?: string | null;
  /** Markdown. `[[Order service]]` names an object, another memory, a decision and so on, also one that isn't there yet. */
  text?: string;
  /** How often it was said again after the first time. */
  times?: number;
  title: string;
  /** When something about it was last changed. */
  updated?: number;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type LandscapeMemoryPage = {
  items: Array<LandscapeMemory>;
  /** Missing at the end. */
  next?: string | null;
};

/** A repository that things of the landscape are in. Where it is on somebody's computer isn't said here, ever. */
export type LandscapeRepository = {
  /** The branch that places are in if they don't say another one. `main` if it isn't said. */
  branch?: string;
  id: string;
  name: string;
  /** Where it is on the web, such as `https://github.com/example/shop`. */
  url?: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type LandscapeRepositoryPage = {
  items: Array<LandscapeRepository>;
  /** Missing at the end. */
  next?: string | null;
};

/** A rule with its id. */
export type LandscapeRule = {
  check: AnyRuleCheck;
  /** What's left as it is: objects and connections by their ids, and files by globs. */
  except?: Record<string, RuleException>;
  /** The collection that it was taken from, and which of that it is, as in `basics/owner`. */
  from?: string;
  id: string;
  name: string;
  off?: boolean;
  order?: number;
  severity: Severity;
  /** Why it's there. Whoever breaks it reads this. */
  why?: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type LandscapeRulePage = {
  items: Array<LandscapeRule>;
  /** Missing at the end. */
  next?: string | null;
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
  area?: Area | null;
  description?: string | null;
  docs?: string | null;
  name?: string | null;
  news?: string | null;
  url?: string | null;
  verdict?: Verdict | null;
};

/** Why somebody left it as it is. */
export type LeftAsItIs = {
  author: string;
  reason: string;
  /** In milliseconds since 1970. */
  time: number;
};

export type LeftOut = {
  count: number;
  what: string;
};

export type Level = "landscape" | "context" | "app" | "component" | "code" | "deployment";

/** Something that can be said of a connection. */
export type LineNeed = "name" | "technology" | "description" | "relation";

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
  /** Whether it also has the files that are attached to these documents. */
  files: boolean;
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
  /** Whether it also has the contracts, channels and documents that are about what it shows. */
  written: boolean;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type LinkInfoPage = {
  items: Array<LinkInfo>;
  /** Missing at the end. */
  next?: string | null;
};

/** What's live of something somewhere. */
export type LiveRelease = {
  /** How many newer versions of it are live elsewhere. */
  behind: number;
  environment: Named;
  object: Named;
  release: Release;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type LiveReleasePage = {
  items: Array<LiveRelease>;
  /** Missing at the end. */
  next?: string | null;
};

/** Somebody in an organization, with what they may do. */
export type Member = {
  /** What they have by the teams that they're in, by landscape. The most of this and of what they have by themselves counts. */
  byTeams?: Record<string, Array<ByTeam>> | null;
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

/** All times are in milliseconds since 1970. */
export type Memory = {
  /** The objects that it's about. Without any it's about all of the landscape. */
  about?: Array<MemoryAbout>;
  /** Who or what wrote it. */
  author?: string;
  /** When somebody last said that it's so. */
  confirmed?: number;
  confirmedBy?: string;
  created?: number;
  id: string;
  /** Always written, as whoever reads it elsewhere shouldn't have to know what it is without it. */
  kind?: MemoryKind;
  /** Whether a program wrote it and not a person. */
  program?: boolean;
  /** The newer one that took its place. It stays, and says so. */
  replacedBy?: string | null;
  /** The session of an agent that it comes from. */
  session?: string | null;
  /** Markdown. `[[Order service]]` names an object, another memory, a decision and so on, also one that isn't there yet. */
  text?: string;
  /** How often it was said again after the first time. */
  times?: number;
  title: string;
  /** When something about it was last changed. */
  updated?: number;
};

/** An object that one is about, as it was when somebody last said that it's right. */
export type MemoryAbout = {
  id: string;
  /** What it was called then, for when it's gone. */
  name?: string;
  /** Tells whether it's still the same: what it is, what it's connected with, and where its code is. See [`print_of`]. */
  print?: string;
};

/** What to change of one. If it says something else by now, rather say a new one that takes its place. */
export type MemoryFields = {
  about?: Array<string> | null;
  kind?: MemoryKind | null;
  text?: string | null;
  title?: string | null;
};

export type MemoryKind = "note" | "convention" | "pitfall";

/** How another one is like a new one. */
export type MemoryLikeness = "similar" | "same" | "numbers";

/** What came of saying something. */
export type MemoryOutcome = "new" | "confirmed" | "in-place" | "similar";

export type MemoryState = "replaced" | "all" | "current" | "look";

export type MergedDraft = {
  /** All conflicts, with what was chosen for them. */
  conflicts: Array<DraftConflict>;
  merged: boolean;
  /** What's kept of how things are after it. */
  version?: VersionInfo | null;
};

/** In which language the schema of a message is written. */
export type MessageFormat = "json-schema" | "avro" | "protobuf" | "text";

/** Why there's no number. */
export type Missing = "no-releases" | "none-in-time" | "no-commits" | "nothing-failed" | "not-right-yet";

/** JSON, YAML, Mermaid, Structurizr's DSL, LikeC4 or a catalogue of Backstage, up to 8 MB. Several files that belong together come as a ZIP. */
export type ModelText = string;

/** Something of the model with the name it had then, for when it's gone. */
export type Named = {
  id: string;
  name?: string;
};

/** An object with its name. */
export type NamedObject = {
  id: string;
  name: string;
};

/** Something that can be said of an object. */
export type Need = "description" | "caption" | "technology" | "tag" | "link" | "owner" | "place" | "diagram";

/** An empty one, or one with a drawing. */
export type NewBoardFields = {
  /** Whether it's only for those who are named, and for admins. Only a key for admins can see it after that. */
  closed?: boolean;
  /** What's in an Excalidraw file, with its images. */
  drawing?: unknown;
  /** Such as `Workshops / Spring`. */
  folder?: string;
  /** The landscape that it goes into. Without one it's beside all of them. */
  landscape?: string | null;
  name: string;
};

export type NewChannel = {
  broker?: Broker;
  consumers?: Array<string>;
  /** Markdown. */
  description?: string;
  format?: MessageFormat;
  /** Made by the server if there's none. */
  id?: string | null;
  name: string;
  /** What stands for it on diagrams. */
  object?: string | null;
  producers?: Array<string>;
  /** What a message looks like, 1 MB at most. */
  schema?: string;
  /** What the broker calls it. */
  topic?: string;
};

/** What was found, as it's told by a cluster or by another program. */
export type NewClusterLook = {
  /** Where it's known from, if it's not a cluster that tells of itself. */
  by?: ClusterSeenBy | null;
  /** What the cluster is called. What it told before is replaced. */
  cluster: string;
  /** The id or the name of an environment of the landscape. */
  environment: string;
  /** Whether there was more than is told. */
  more?: boolean;
  things: Array<RunningThing>;
  /** When it was looked at, in milliseconds since 1970. Now if it isn't said. */
  time?: number | null;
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
  /** What kind of a connection it is, if that's to be said. */
  relation?: Relation | null;
  status?: Status;
  tags?: Array<string>;
  technologies?: Array<string>;
  to: string;
  /** What it goes through, such as a queue. */
  via?: string | null;
};

export type NewContract = {
  /** The objects that use it. */
  consumers?: Array<string>;
  /** Markdown. */
  description?: string;
  /** Made by the server if there's none. */
  id?: string | null;
  kind: ContractKind;
  name: string;
  /** The objects that offer it. */
  providers?: Array<string>;
  servers?: Array<Address>;
  /** The contract itself, 1 MB at most. */
  text?: string;
  /** The page where it can be looked at. */
  url?: string;
  version?: string;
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

export type NewDiagram = {
  /** What's on it from the beginning. */
  content?: ContentFields | null;
  description?: string;
  /** What a deployment diagram shows. No other diagram has it. */
  environment?: string | null;
  /** Whether all is put on it that belongs there, arranged. For a deployment diagram that's what runs in its environment. */
  fill?: boolean;
  group?: string | null;
  id?: string | null;
  /** Where the key is to be, for one with a key. */
  key?: KeyPlace | null;
  /** Needed for `deployment`, and for `code` right in an app or a store. */
  level?: Level | null;
  name: string;
  /** Without it it's the last one of its scope. */
  order?: number | null;
  /** What it looks into: a domain, a system, an app or store, or a component. The level follows from that, unless it's said. For a landscape diagram it's the id of the landscape. */
  scope: string;
};

export type NewDocument = {
  decisions?: Array<string>;
  diagrams?: Array<string>;
  /** Made by the server if there's none. */
  id?: string | null;
  objects?: Array<string>;
  tags?: Array<string>;
  /** Markdown, 256 kB at most. `[Shop](record:object/x)` names an object, a diagram, a decision, a document, a contract or a channel. */
  text?: string;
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

export type NewEnvironment = {
  color?: string;
  description?: string;
  id?: string | null;
  name: string;
  /** Without it it's the last one. */
  order?: number | null;
};

/** What to export, and as what. Of these, only one can be said: `domain`, `object`, `diagram` or `flow`. Without any it's all of it. */
export type NewExport = {
  /** What's shown on a diagram. */
  diagram?: string | null;
  /** A domain with all that's in it. */
  domain?: string | null;
  /** A proposal, rather than how it is now. */
  draft?: string | null;
  /** Whether a report also has what was found in how things are put together. Only for `pdf`, `html`, `markdown` and `llms`. */
  findings?: boolean | null;
  /** What the steps of a flow are about. */
  flow?: string | null;
  format: ExportFormat;
  /** Whether everything has its id beside its name. Only for `by-hand`. */
  ids?: boolean | null;
  /** An object with all that's in it. */
  object?: string | null;
  /** How the pages of a PDF lie. */
  orientation?: Orientation | null;
  /** The size of the pages of a PDF, A4 if nothing is said. */
  paper?: PaperSize | null;
  /** Whether paths, mail addresses and links with keys are left out. They are if nothing is said. */
  redact?: boolean | null;
  /** The newest version of the schema that you can read, for `json` and `yaml`. It's 1, 2 or 3. A file is always written as the oldest one that has all that's in it. If it needs more than you can read, the export fails and says so. */
  schemaVersion?: number | null;
  /** A version, rather than how it is now. */
  version?: string | null;
};

export type NewFlow = {
  description?: string;
  /** The diagram it's told on. */
  diagram: string;
  id?: string | null;
  name: string;
  order?: number | null;
  steps?: Array<StepFields>;
};

export type NewGroup = {
  id?: string | null;
  name: string;
  order?: number | null;
  /** What the diagrams in it look into: an object, a domain, or the landscape. */
  scope: string;
};

/** What a webhook should be. */
export type NewHook = {
  /** Such as `object` for all that happens to objects, or `object.deleted` for only that. */
  events: Array<string>;
  /** Who it's for: signed events for a program, or messages for people as Slack, Teams or Discord take them. */
  form?: WebhookForm;
  /** The only landscapes that it's told of. Without it all of them, also those that come later. */
  landscapes?: Array<string> | null;
  name: string;
  /** Whether it also has what people wrote in comments and tasks, and for people also in reviews and about proposals. Without it there's only where that is. */
  texts?: boolean;
  /** Where it's sent, beginning with `https://`. For Slack, Teams and Discord it's a secret, so it's encrypted and never told again. */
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
  /** What it's for, if that isn't known by its name. */
  area?: Area | null;
  description?: string;
  /** Where its documentation is. */
  docs?: string;
  id?: string | null;
  name: string;
  /** Where it says what's new in it. */
  news?: string;
  url?: string;
  /** What was decided about it for this landscape. */
  verdict?: Verdict | null;
};

/** What's asked for to have a new link. It has a password in it, so it's never written anywhere. */
export type NewLink = {
  ends?: number | null;
  /** Also the files that are attached to these documents. */
  files?: boolean;
  hosts?: Array<string>;
  inside?: boolean;
  name?: string;
  password?: string | null;
  source?: Source;
  view?: View | null;
  what: Scope;
  /** Also the contracts, channels and documents that are about what it shows. */
  written?: boolean;
};

/** A memory as it's said. */
export type NewMemory = {
  /** The objects that it's about: ids or names. Say what something is in if several have its name, as in `Shop / Web`. Without any it's about all of the landscape. */
  about?: Array<string> | null;
  /** Whether to add it although there are some like it. */
  anyway?: boolean;
  /** Up to 64 letters, digits, - and _. With one of your own, asking again does nothing twice. */
  id?: string | null;
  /** Without it, it's a note. */
  kind?: MemoryKind | null;
  /** The id of an older one that this one takes the place of. That one stays, and says so. Without `about` and `kind` it has those of the older one. */
  replaces?: string | null;
  /** The session of yours that it comes from. */
  session?: string | null;
  /** Markdown. `[[Order service]]` names an object, another memory or a decision, also one that isn't there yet. */
  text?: string;
  /** What it says, in one sentence. */
  title?: string;
};

export type NewObject = {
  caption?: string;
  /** How many of a node or an instance there are. */
  count?: number | null;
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
  /** An instance always has the name of what it's an instance of, whatever is said here. */
  name: string;
  /** The system, app or store that an instance is one of. */
  of?: string | null;
  /** What it's in: a domain's root, a system, an app or store, or a component. Without it it's in the first domain. A node or infrastructure is in an environment or on another node, and an instance is on a node. */
  parent?: string | null;
  /** Where it is in the code. */
  places?: Array<CodePlace>;
  status?: Status;
  /** What kind of an app, a store, code or a node it is. Which ones fit goes by `kind`. */
  subtype?: Subtype | null;
  tags?: Array<string>;
  teams?: Array<string>;
  technologies?: Array<string>;
};

/** One that the organization has for itself. */
export type NewOrganizationTechnology = {
  /** What it's for, if that isn't known by its name. */
  area?: Area | null;
  description?: string;
  name: string;
  /** In base64: a PNG, JPEG, GIF, WebP, BMP or SVG of up to 4 MB. It can also be sent as it is, to `…/picture`. */
  picture?: string;
  /** What the organization decided about it. */
  ring?: Ring | null;
  /** A page about it. */
  url?: string;
  /** Why it was decided. Only along with `ring`. */
  why?: string | null;
};

export type NewPath = {
  id?: string | null;
  name?: string;
  steps?: Array<StepFields>;
};

/** How to draw a diagram. */
export type NewPicture = {
  /** Whether there's a color behind it. There is if nothing is said. */
  background?: boolean | null;
  /** A proposal, rather than how it is now. */
  draft?: string | null;
  /** Whether the drawing is put into a PNG or SVG, so that Excalidraw can open it. */
  editable?: boolean | null;
  /** A flow on this diagram, whose steps get their numbers. What it isn't about is dimmed. */
  flow?: string | null;
  /** Shows the flow as a diagram of its own, in place of on this one. */
  flowAs?: FlowAs | null;
  /** All else is dimmed. If several kinds are said, it has to fit one of each. */
  focus?: Facets | null;
  format?: Format;
  /** It's left out, with all that's in it. */
  hide?: Facets | null;
  /** Whether there's a key for what's on it. A diagram that has one always takes it along. */
  key?: boolean | null;
  /** For a PDF: how the page lies. */
  orientation?: Orientation | null;
  /** For a PDF: the size of the page. Without it it's as large as the diagram. */
  paper?: PaperSize | null;
  /** Only the way through the flow over this path. */
  path?: string | null;
  /** How much larger than on the screen it is, from 0.1 to 10. It's 2 if nothing is said. */
  scale?: number | null;
  theme?: Theme | null;
  /** A version, rather than how it is now. */
  version?: string | null;
  /** In pixels, up to 16,000. It's either this or `scale`. */
  width?: number | null;
};

/** A release as it's told. What isn't said is as usual: it's live, since now. */
export type NewRelease = {
  /** Who it was, if a program tells of what somebody did. Else it's what the key is called. */
  author?: string | null;
  /** When it was taken back. */
  back?: When | null;
  commit?: string;
  /** When the commit was made. Without it there's no telling how long it took from there until it's live. */
  committed?: When | null;
  /** The id or the name of an environment of the landscape. */
  environment?: string;
  /** Up to 64 letters, digits, - and _. With one of your own you can change it later without looking for it. */
  id?: string | null;
  /** Markdown. */
  notes?: string;
  /** The systems, apps or stores that it brings: their ids, what programs know them by, or their names. If there are several of a name, say what it's in, as in `Shop / Web`. */
  objects?: Array<string>;
  status?: ReleaseStatus | null;
  /** When it went live, failed or began, or for when it's planned. */
  time?: When | null;
  /** Where there's more about it, such as the run of a pipeline. */
  url?: string;
  version?: string;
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

export type NewRule = {
  check: AnyRuleCheck;
  except?: Record<string, RuleException>;
  /** Up to 64 letters, digits, `-` and `_`. One is made up without it. */
  id?: string | null;
  name: string;
  off?: boolean;
  order?: number | null;
  severity: Severity;
  why?: string;
};

export type NewStep = {
  at?: Spot;
  step: StepFields;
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

/** Whose a task is, and until when. */
export type NewTask = {
  /** Such as 2027-01-31. */
  day?: string | null;
  /** Somebody who may look at the landscape. Without it it's nobody's yet. */
  to?: string | null;
};

export type NewVersion = {
  id?: string | null;
  name: string;
  notes?: string;
};

/** A session that begins. */
export type NewWork = {
  /** What it calls itself. Without it, it's what the key is called. */
  agent?: string | null;
  /** Whether nobody else may work there meanwhile. It's refused if somebody does, and it needs objects or files. */
  alone?: boolean;
  /** Files or folders that it's going to change, from the top of the repository on. */
  files?: Array<string>;
  /** Up to 64 letters, digits, - and _. With one of your own, asking again begins no other one. */
  id?: string | null;
  /** What it's about: ids or names. Say what something is in if several have its name, as in `Shop / Web`. Without these and files it's found by what the task says. */
  objects?: Array<string>;
  /** The id of a proposal that it works on. */
  proposal?: string | null;
  /** The name, the address or the id of the repository. Only needed if the landscape has several. */
  repository?: string | null;
  /** What it's about to do, in a sentence or two. */
  task?: string;
};

/** Something in the model. Where it's shown, and how large, is up to the diagrams. */
export type Object = {
  /** The short text on the diagrams. */
  caption?: string;
  /** How many of a node or an instance there are. One if it isn't said. */
  count?: number | null;
  created?: number;
  /** Markdown. */
  description?: string;
  /** The domain of its parent, kept here to have it at hand. For nodes and what's on them it's the environment. */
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
  /** The system, app or store that this is an instance of. An instance has the name of that. */
  of?: string | null;
  /** What it's part of. Only a root has none. For what isn't on another node it's the environment. */
  parent?: string | null;
  /** Where it is in the code. Links to code say so as well. */
  places?: Array<CodePlace>;
  status?: Status;
  /** What kind of an app, a store and so on it is, if somebody said so. */
  subtype?: Subtype | null;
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
  count?: number | null;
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
  places?: Array<CodePlace> | null;
  status?: Status | null;
  subtype?: Subtype | null;
  tags?: Array<string> | null;
  teams?: Array<string> | null;
  technologies?: Array<string> | null;
};

export type ObjectKind = "actor" | "system" | "app" | "store" | "component" | "group" | "root" | "code" | "node" | "infrastructure" | "instance";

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
  /** What it's for, if that was said. */
  area?: Area | null;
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
  /** What the organization decided about it. Those that all have don't have any. */
  verdict?: Verdict | null;
};

export type OrganizationTechnologyFields = {
  /** What it's for. Null to go by what's known of it. */
  area?: Area | null;
  description?: string | null;
  name?: string | null;
  /** In base64. Null or empty takes it away. */
  picture?: string | null;
  /** What the organization decided about it. Null takes it back. */
  ring?: Ring | null;
  url?: string | null;
  /** Why it was decided. Only along with `ring`. */
  why?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type OrganizationTechnologyPage = {
  items: Array<OrganizationTechnology>;
  /** Missing at the end. */
  next?: string | null;
};

export type Orientation = "portrait" | "landscape";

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

/** A team that owns something that a proposal changes. */
export type OwnersSay = {
  /** Whether one of them approved it, or made it. */
  fine?: boolean;
  name?: string;
  team?: string;
};

export type PaperSize = "a3" | "a4" | "a5" | "letter" | "legal" | "tabloid";

export type Part = {
  id: string;
  name: string;
};

export type Path = {
  id: string;
  name?: string;
  steps?: Array<Step>;
};

export type PathChange = {
  name?: string | null;
  /** Its place among the paths of the step, from 0. */
  position?: number | null;
};

/** One of the ways that a flow can go on. */
export type PathFields = {
  id?: string | null;
  name?: string | null;
  steps?: Array<StepFields> | null;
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

/** An object on a diagram. A new one needs `object`, and is put where there's room if it has neither `x` nor `y`. */
export type PlacementFields = {
  frameId?: string | null;
  groupIds?: Array<string> | null;
  height?: number | null;
  /** How an opened object shows what's in it. */
  inside?: Inside | null;
  /** Whether it can't be moved in the app until somebody unlocks it. */
  locked?: boolean | null;
  object?: string | null;
  style?: StyleFields | null;
  width?: number | null;
  x?: number | null;
  y?: number | null;
  /** Higher ones are in front. */
  z?: number | null;
};

/** A proposal, without the model in it. */
export type ProposalRecord = {
  /** How many approvals count, and how many there have to be. */
  approvals?: number | null;
  author?: string | null;
  contributors?: Array<string> | null;
  description?: string | null;
  id: string;
  name?: string | null;
  needed?: number | null;
  /** Of the proposal, and not of the landscape. */
  revision?: number | null;
  state: ProposalState;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type ProposalRecordEvent = {
  data: ProposalRecordTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

export type ProposalRecordTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: ProposalRecord | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

export type ProposalState = "changes-asked" | "merged" | "working" | "ready" | "approved" | "closed";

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

/** The ones that come closest, the closest first. */
export type RecalledMemories = {
  memories: Array<LandscapeMemory>;
};

/** The kinds of connections. Each is a word that stands between what it starts from and what it leads to. */
export type Relation = "uses" | "calls" | "reads-from" | "writes-to" | "sends-to" | "receives-from" | "publishes-to" | "consumes-from" | "depends-on" | "implements" | "extends" | "reads-and-writes";

/** Something that was brought to where it runs, or is about to be. All times are in milliseconds since 1970. */
export type Release = {
  /** Who or what told of it. */
  author?: string;
  /** When it was taken back. */
  back?: number | null;
  /** What it was made from. */
  commit?: string;
  /** When that was. */
  committed?: number | null;
  created?: number;
  environment: Named;
  id: string;
  notes?: string;
  /** The systems, apps or stores that it brings. */
  objects: Array<Named>;
  source?: ReportedBy;
  /** Always written, as whoever reads it elsewhere shouldn't have to know what it is without it. */
  status?: ReleaseStatus;
  /** When it went live or failed. When it began if it's under way, and for when it's meant if it's planned. */
  time: number;
  updated?: number;
  /** Where there's more about it. */
  url?: string;
  version: string;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type ReleaseEvent = {
  data: ReleaseTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

/** What to change of one. Without a time, one that's another status now has it since now. */
export type ReleaseFields = {
  back?: When | null;
  commit?: string | null;
  /** Null takes one out that was wrong. */
  committed?: When | null;
  environment?: string | null;
  notes?: string | null;
  objects?: Array<string> | null;
  status?: ReleaseStatus | null;
  time?: When | null;
  url?: string | null;
  version?: string | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ReleasePage = {
  items: Array<Release>;
  /** Missing at the end. */
  next?: string | null;
};

export type ReleaseStatus = "planned" | "live" | "under-way" | "failed" | "taken-back";

export type ReleaseTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: Release | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

export type Remembered = {
  /** The one that's kept. Missing if nothing was. */
  memory?: Memory | null;
  outcome: MemoryOutcome;
  similar?: Array<SimilarMemory>;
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

/** Where it's known from. */
export type ReportedBy = "hand" | "github" | "gitlab" | "api";

export type RepositoryFields = {
  branch?: string;
  name: string;
  /** Where it is on the web. */
  url?: string;
};

/** What becomes of what's in none of the files, where they have the list that it'd be in. */
export type RestWord = "keep" | "remove" | "force";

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

/** Something that was said about a proposal, and about which state of it. */
export type Review = {
  /** Whether it still says something about the proposal as it is now. */
  counts?: boolean;
  /** Whether they may not look at the landscape any more. Then it's only shown what they said. */
  gone?: boolean;
  id?: string;
  name?: string;
  /** Whether it was a program or an assistant. What these say is shown, but no approval of theirs counts. */
  program?: boolean;
  /** The revision of the proposal that was looked at. */
  revision?: number;
  text?: string;
  time?: number;
  user?: string;
  verdict?: ReviewVerdict;
};

/** Whether others are to look at a proposal, and who's asked to. */
export type ReviewFields = {
  /** People to ask who aren't asked yet, by their ids from `/readers`. */
  ask?: Array<string> | null;
  /** `false` says that it's being worked on again. */
  ready?: boolean | null;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ReviewPage = {
  items: Array<Review>;
  /** Missing at the end. */
  next?: string | null;
};

/** Something that was said about a proposal. */
export type ReviewRecord = {
  /** What they're called. */
  by: string;
  id: string;
  name: string;
  /** The id of the proposal, and what it's called. */
  proposal: string;
  /** Of the proposal that was looked at. */
  revision: number;
  text: string;
  user: string;
  verdict: ReviewVerdict;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type ReviewRecordEvent = {
  data: ReviewRecordTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

export type ReviewRecordTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: ReviewRecord | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

/** What somebody says after looking at a proposal. */
export type ReviewVerdict = "approve" | "ask-for-changes" | "comment";

/** The revisions that something was looked at. They're those of the model and of the draft, and not the one of the landscape that's in the header `Revision`. */
export type Reviewed = {
  draft: number;
  model: number;
};

/** Somebody who was asked to look at it. */
export type Reviewer = {
  /** Whether they said something about it as it is now. */
  answered?: boolean;
  name?: string;
  user?: string;
};

/** What was decided about a technology. */
export type Ring = "adopt" | "trial" | "assess" | "hold";

export type Role = "viewer" | "editor" | "admin";

/** How long the secret before goes on. */
export type Rotation = {
  /** For so many hours it's signed with both secrets, up to 168. Without it only with the new one. */
  hours?: number;
};

export type Route = "curved" | "straight" | "orthogonal";

/** What's looked for. */
export type Rule = "many-in" | "many-out" | "no-description" | "ring" | "single-point" | "outside-at-data" | "still-needed" | "shared-store" | "many-in-all" | "alone" | "almost-the-same" | "nobody-consumes" | "nobody-produces";

/** What's checked. */
export type RuleCheck = {
  kind: "names";
  like: string;
  not?: boolean;
  of?: WhichObjects;
} | {
  from?: WhichObjects;
  kind: "uses";
  only?: boolean;
  /** Only connections of these kinds. All of them if there are none. */
  relations?: Array<Relation>;
  to?: WhichObjects;
} | {
  kind: "shared";
  most: number;
  of?: WhichObjects;
} | {
  kind: "has";
  needs: Array<Need>;
  of?: WhichObjects;
} | {
  from?: WhichObjects;
  kind: "lines-have";
  needs: Array<LineNeed>;
  to?: WhichObjects;
} | {
  group?: string | null;
  kind: "tagged";
  of?: WhichObjects;
  tags?: Array<string>;
} | {
  kind: "made-with";
  of?: WhichObjects;
  only?: boolean;
  rings?: Array<Ring>;
  technologies?: Array<string>;
} | {
  kind: "no-rings";
  of?: WhichObjects;
} | {
  kind: "levels";
  most: number;
  of?: WhichObjects;
} | {
  kind: "at-most";
  most: number;
  of?: WhichObjects;
  what?: WhatIsCounted;
} | {
  /** Is in each of them. */
  always?: string;
  files?: string;
  kind: "text";
  /** Is in none of them. */
  never?: string;
} | {
  files?: string;
  kind: "file-names";
  like: string;
  not?: boolean;
} | {
  files?: string;
  kind: "imports";
  modules?: Array<string>;
  only?: boolean;
  paths?: string;
};

/** Why something is left as it is. */
export type RuleException = {
  author?: string;
  reason: string;
  /** In milliseconds since 1970. */
  time?: number;
};

/** Only what's given changes. A new `check` takes the place of the whole one before. An exception that's null is taken away. */
export type RuleFields = {
  check?: AnyRuleCheck | null;
  except?: Record<string, RuleException | null> | null;
  name?: string | null;
  off?: boolean | null;
  order?: number | null;
  severity?: Severity | null;
  why?: string | null;
};

export type RuleObject = {
  id: string;
  name: string;
};

/** How a rule came out. */
export type RuleState = {
  /** How often it's broken, without what's left as it is. */
  broken: number;
  name: string;
  /** Why it can't be told. */
  problem?: string | null;
  rule: string;
  /** `kept`, `broken`, `off`, `unclear`, or `no-code` for a rule about files, which a server has none of. */
  state: string;
};

/** What a landscape asks for before anything changes in it. An admin decides it. */
export type Rules = {
  /** How many people have to approve one, from 0 to 5. */
  approvals?: number;
  /** The model is only changed by merging proposals. */
  onlyProposals?: boolean;
  /** Each team that owns something that's changed has to approve it. */
  owners?: boolean;
};

/** What was looked at, and how each rule came out. */
export type RulesSummary = {
  connections: number;
  objects: number;
  rules: Array<RuleState>;
};

export type Running = "runs" | "within" | "missing" | "unknown";

export type RunningDifference = {
  what: "no-instance";
} | {
  model: number;
  runs: number;
  what: "count";
} | {
  released: string;
  runs: string;
  what: "version";
};

/** How something is. What's worse comes later. */
export type RunningHealth = "fine" | "unknown" | "off" | "partly" | "down";

export type RunningStanding = "known" | "left-out" | "different" | "only-runs" | "only-model";

/** Something that was found. */
export type RunningThing = {
  /** The names under which an ingress can be reached, or the ports of a service. */
  at?: Array<string>;
  /** The images of its containers, in their order. */
  images?: Array<string>;
  kind: RunningThingKind;
  /** What a service or an ingress leads to, as `namespace/kind/name`. */
  leads?: Array<string>;
  name: string;
  namespace?: string;
  /** It's turned off for now. */
  off?: boolean;
  /** How many of them are ready. It isn't known from a manifest. */
  ready?: number | null;
  /** How many there are to be. */
  wanted?: number | null;
};

export type RunningThingKind = "deployment" | "stateful-set" | "daemon-set" | "cron-job" | "service" | "ingress";

/** What somebody said about a thing: which object it is, or why it's left out. One of the two. */
export type RunningTie = {
  left?: string | null;
  of?: string | null;
};

export type RunsAgainstCluster = {
  by: ClusterSeenBy;
  name: string;
  time: number;
};

/** What runs in an environment held against the model, for programs. */
export type RunsAgainstModel = {
  clusters: Array<RunsAgainstCluster>;
  counts: Record<string, number>;
  environment: Named;
  /** There was more than is kept. */
  more: boolean;
  rows: Array<RunsAgainstRow>;
  /** When it was looked at: the look that's longest ago. */
  time?: number | null;
};

export type RunsAgainstRow = {
  differences: Array<RunningDifference>;
  health: RunningHealth;
  /** Why it's left out. */
  left?: string | null;
  /** Which object it is, with the names of what it's in. */
  object?: Named | null;
  ready?: number | null;
  /** Somebody said what it is. Otherwise it's known by its name. */
  said: boolean;
  standing: RunningStanding;
  /** What runs, each as `namespace/kind/name`. */
  things: Array<string>;
  version?: string | null;
  wanted?: number | null;
};

export type RunsIn = {
  environment: string;
  /** The instances of it, or of what it's in. */
  instances: Array<string>;
  state: Running;
};

export type SayReview = {
  id?: string | null;
  /** The `revision` of the proposal that was looked at, as in `reviewed.draft` of the proposal. If it was changed since, nothing is said. */
  revision: number;
  /** Markdown. It can only be left out with an approval. */
  text?: string;
  /** An approval of a program is shown, but it doesn't count: only people approve. */
  verdict: ReviewVerdict;
};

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
  /** For how many days it's kept who did what. */
  auditDays?: number;
  /** Whether editors may invite people. Admins always do. */
  editorsInvite?: boolean;
  editorsShare?: boolean;
  /** People with an address at one of these may use links then, besides those at the domains of the organization. */
  guestDomains?: Array<string>;
  /** Whether apps get at it with keys of their own. */
  integrations?: boolean;
  /** How new lines are drawn: `curved`, `straight` or `orthogonal`. */
  line?: string;
  /** Whether there can be links to landscapes at all, and whether editors make them. */
  links?: boolean;
  /** Whether whoever has a link also has to say who they are, by the single sign-on of the organization. */
  linksSso?: boolean;
  /** Whether people who want to can look back at a year. */
  recap?: boolean;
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

export type Severity = "high" | "medium" | "low";

export type SimilarMemory = {
  how: MemoryLikeness;
  memory: Memory;
  /** How many words both have out of all that either has, from 0 to 1. */
  much: number;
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

export type SmallFormat = "png" | "svg";

export type Sort = "name" | "changed";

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

/** Where a step goes: only one of these. Without any it's the end of the flow. */
export type Spot = {
  /** After this step, on the same path as it. */
  after?: string | null;
  /** Before this step, on the same path as it. */
  before?: string | null;
  /** At the end of this path. */
  path?: string | null;
};

/** All that a server knows of a proposal besides what's in it. */
export type Standing = {
  /** When it was opened again after it was closed. */
  again?: number | null;
  /** How many approvals count, and how many there have to be. */
  approvals?: number;
  asked?: Array<Reviewer>;
  draft?: string;
  /** Why it can't be merged yet, if that's so. In plain English. */
  held?: string | null;
  /** Who made or changed it, as far as that's known. None of them can approve it. */
  makers?: Array<string>;
  needed?: number;
  owners?: Array<OwnersSay>;
  /** Whether only whoever made it sees it. */
  private?: boolean;
  /** Since when it's ready. */
  ready?: number | null;
  /** What was said, the first one first. */
  reviews?: Array<Review>;
  state?: ProposalState;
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

/** A step. Which fields it has depends on its kind. Ids that are missing are made here. */
export type StepFields = {
  /** For a message: what it goes along. If it doesn't say `from` and `to`, it goes as the connection does. */
  connection?: string | null;
  /** Markdown. */
  detail?: string | null;
  /** For `subflow`: the flow that's told here. */
  flow?: string | null;
  from?: string | null;
  id?: string | null;
  kind?: StepWord | null;
  /** For a process: the object that it happens in. */
  object?: string | null;
  /** For a choice (`alternate`) and for what happens at once (`parallel`). */
  paths?: Array<PathFields> | null;
  /** For a message: whether it's an answer. */
  response?: boolean | null;
  title?: string | null;
  to?: string | null;
};

export type StepWord = "introduction" | "information" | "conclusion" | "process" | "message" | "alternate" | "parallel" | "subflow";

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

export type StyleFields = {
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

/** What kind of an app, a store, a piece of code or a node something is. Each kind of object has some of its own. */
export type Subtype = "web-app" | "mobile-app" | "desktop-app" | "service" | "api" | "job" | "command-line" | "database" | "cache" | "queue" | "topic" | "file-storage" | "search" | "class" | "interface" | "struct" | "enum" | "table" | "type" | "cloud" | "region" | "cluster" | "server" | "container-runtime" | "load-balancer" | "firewall" | "dns" | "other" | "function";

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

/** What makes a task of a comment. It's done once the comment is resolved. */
export type Task = {
  /** Who made a task of it. */
  by?: string;
  /** Until when, as in 2027-01-31. */
  day?: string | null;
  /** What they're called. */
  name?: string;
  /** Whose it is. Nobody's yet if it isn't there. */
  to?: string | null;
};

/** What one has to know for a task. */
export type TaskBriefing = {
  decisions: Array<unknown>;
  /** Whether the objects were only found by the words of the task. */
  found_by_words: boolean;
  memories: Array<unknown>;
  /** What it's about, with who owns each and where its code is. */
  objects: Array<unknown>;
  /** Sessions of others that are on the same just now. */
  others: Array<unknown>;
  /** The same as a page of Markdown, for an agent. */
  page: string;
  rules: Array<unknown>;
};

/** A comment that somebody has something to do about. */
export type TaskInfo = {
  /** What it's on is called this. */
  about: string;
  /** The id of the comment. */
  comment: string;
  diagram: string;
  done: boolean;
  object?: string | null;
  task: Task;
  text: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type TaskInfoPage = {
  items: Array<TaskInfo>;
  /** Missing at the end. */
  next?: string | null;
};

/** What somebody has to do about a comment. It has the id of that. */
export type TaskRecord = {
  /** What the diagram or the object is called. */
  about: string;
  category: Category;
  /** Until when, as in 2027-01-31. */
  day?: string | null;
  diagram: string;
  done: boolean;
  id: string;
  /** How many there are, with the answers. */
  messages: number;
  name: string;
  object?: string | null;
  /** If it's about a proposal. */
  proposal?: string | null;
  resolved: boolean;
  /** What somebody wrote. Only if the webhook is to have that. */
  text?: string | null;
  /** Whose it is, and what they're called. */
  to?: string | null;
  /** `new`, `answered`, `edited`, `resolved`, `reopened` or `deleted`. */
  what: string;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type TaskRecordEvent = {
  data: TaskRecordTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

export type TaskRecordTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: TaskRecord | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

export type TeamFields = {
  /** As in `#1971c2`, or empty. */
  color?: string | null;
  description?: string | null;
  /** What everybody in it may do, by landscape: `view` or `edit`. Null takes that away, and landscapes that are left out stay as they are. */
  grants?: Record<string, Access | null>;
  name?: string | null;
};

export type TeamInfo = {
  color: string;
  description: string;
  /** What everybody in it may do, by landscape. Only for admins. */
  grants?: Record<string, Access> | null;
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
  /** What it's for, if that isn't what the catalog says. */
  area?: Area | null;
  custom?: boolean;
  description?: string;
  /** Where its documentation is. */
  docs?: string;
  /** A file id if it's custom, and else the name of an icon that comes with the app. */
  icon?: string;
  id: string;
  name: string;
  /** Where it says what's new in it. */
  news?: string;
  url?: string;
  /** What was decided about it. */
  verdict?: Verdict | null;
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

export type Theme = "light" | "dark";

/** Where the small picture of something is. */
export type Thumbnail = {
  /** The diagram or the flow. */
  id: string;
  name: string;
  /** The address of the picture on this server. */
  path: string;
  /** It's another one as soon as the picture looks different. */
  print: string;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type ThumbnailPage = {
  items: Array<Thumbnail>;
  /** Missing at the end. */
  next?: string | null;
};

export type Tile = {
  bad?: number | null;
  h: number;
  id: string;
  /** For a status: from where on it's worth a look, and from where on it's bad. If the second is lower, less is worse. */
  look?: number | null;
  show?: TileShow;
  source: AnyTileSource;
  /** What it's called. Without one it's what it tells about. */
  title?: string;
  /** What's behind a number of another program, such as `ms`. */
  unit?: string;
  w: number;
  /** Where it is, in columns and rows from the top left, and how large. */
  x: number;
  y: number;
};

/** A number that a landscape has of its own. */
export type TileMeasure = "objects" | "connections" | "how-often" | "lead-time" | "failure-rate" | "time-to-right" | "findings" | "broken-rules" | "in-code" | "tasks" | "runs" | "ready";

export type TileShow = "number" | "list" | "line" | "status";

/** What a tile tells about. */
export type TileSource = {
  /** Only what's in this domain. */
  domain?: string | null;
  /** For what's about one. Without it the one that people use. */
  environment?: string | null;
  kind: "own";
  measure: TileMeasure;
  /** For the numbers about releases: 4, 13, 26 or 52. */
  weeks?: number | null;
} | {
  kind: "note";
  text: string;
} | {
  /** Such as `https://prometheus.example.com`. */
  address: string;
  /** How far back a line goes, in hours. */
  hours?: number | null;
  kind: "prometheus";
  query: string;
} | {
  address: string;
  kind: "json";
  /** Where in the answer it is, such as `data.items[0].count`. */
  path: string;
};

export type TileTone = "plain" | "fine" | "look" | "bad";

/** What one tile of a dashboard shows now. */
export type TileValue = {
  number?: number | null;
  tile: string;
  /** Whether it's fine, worth a look or bad, by the limits of the tile. */
  tone?: TileTone | null;
  /** All of it: also the lines of a list, what it's of how many, and why there's no number. */
  value: unknown;
};

/** What there was in a part of the time. */
export type TimeSlice = {
  /** How many came to an end: they went live, or failed. */
  ended: number;
  from: number;
  /** In milliseconds, in the middle. Missing if none says it. */
  leadTime?: number | null;
  live: number;
  timeToRight?: number | null;
  until: number;
  /** How many failed or were taken back. */
  wrong: number;
};

/** Who gave a decision a status, and when. */
export type Transition = {
  author?: string;
  status: DecisionStatus;
  time: number;
};

/** A decision about a technology, with who made it and why. It's one thing: a new one takes the place of all of it. */
export type Verdict = {
  author?: string;
  reason?: string;
  ring: Ring;
  /** In milliseconds since 1970. */
  time?: number;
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

/** Something that isn't as a rule wants it. It's told once it's so, and with `.deleted` once it isn't any more. */
export type ViolationRecord = {
  /** The same for as long as it's about the same. */
  id: string;
  /** What the rule is called, and why it's there. */
  name: string;
  objects: Array<NamedObject>;
  rule: string;
  severity: Severity;
  text: string;
  /** `broken`, or with `.deleted` why it isn't told any more: `kept`, `left` as somebody said why it may be so, or `unchecked` as the rule is gone or off. */
  what: string;
  why?: string | null;
};

/** What another program is sent. `R` is the record as it is in the model. */
export type ViolationRecordEvent = {
  data: ViolationRecordTold;
  /** When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`. */
  timestamp: string;
  /** Such as `object.changed`. */
  type: string;
};

export type ViolationRecordTold = {
  /** If it was changed, how the fields that are different now were. Null for what wasn't there. Of a version it isn't known. */
  before?: Record<string, unknown> | null;
  /** The id of who did it, a person or a key. Null if the server did it by itself. */
  by?: string | null;
  /** Of the record that it's about. */
  id: string;
  landscape: string;
  organization: string;
  /** As it is after it. If it was deleted, as it was before. */
  record?: ViolationRecord | null;
  /** The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same. */
  revision: number;
  /** The record is too large to be sent. Ask for it. */
  tooLarge?: boolean | null;
};

export type Wanted = {
  about: string;
  value: string;
};

export type WebhookForm = "slack" | "teams" | "discord" | "signed";

/** What came of a test. */
export type WebhookTest = {
  arrived: boolean;
  /** What was answered. */
  status?: number | null;
  /** Why it didn't work: `answered`, `no-address`, `no-connection` or `too-slow`. */
  why?: string | null;
};

export type WhatIsCounted = "parts" | "uses" | "used-by";

/** A time in milliseconds since 1970, or as text such as `2027-01-31T12:00:00Z`, which is what `git` and `date` write. */
export type When = number | string;

/** Some objects. All that's said has to fit, and of each list one. If no kinds are said it's about systems, apps, stores and components. */
export type WhichObjects = {
  domains?: Array<string>;
  /** Only what's external, or only what isn't. */
  external?: boolean | null;
  /** The same. */
  groups?: Array<string>;
  kinds?: Array<ObjectKind>;
  /** A regular expression that's somewhere in the name. */
  name?: string;
  /** These, and what's in them. */
  objects?: Array<string>;
  /** Live if nothing is said here, with what's deprecated. What was removed is never looked at. */
  status?: Array<Status>;
  subtypes?: Array<Subtype>;
  /** It has one of them, or something that it's in does. */
  tags?: Array<string>;
  /** Who owns it, or the nearest thing that it's in and that has an owner. */
  teams?: Array<string>;
  technologies?: Array<string>;
  /** Only what somebody or something from outside uses: a person, or what's external. */
  usedFromOutside?: boolean;
};

/** A webhook with what signatures are checked with. It's told this once. */
export type WithSecret = {
  active: boolean;
  created: number;
  events: Array<string>;
  /** Since when nothing gets through. */
  failing?: number | null;
  form: WebhookForm;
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
  /** Whether it also has what people wrote. */
  texts: boolean;
  /** For Slack, Teams and Discord only the server, as the rest is a secret. */
  url: string;
  /** How many events weren't sent yet. */
  waiting: number;
  /** Why that is: `answered`, `no-address`, `no-connection` or `too-slow`. */
  why?: string | null;
  /** When something got through the last time. */
  worked?: number | null;
};

/** A session of an agent. All times are in milliseconds since 1970. */
export type Work = {
  /** What the agent calls itself. */
  agent: string;
  /** Whether it asked that nobody else works there. */
  alone?: boolean;
  /** When it was last heard of. */
  beat: number;
  begun: number;
  /** Whose key or sign-in it works with. Nothing for one on this computer. */
  by?: string;
  /** What it decided and noted. */
  decisions?: Array<Named>;
  ended?: number | null;
  /** Files or folders, from the top of their repository on. */
  files?: Array<string>;
  id: string;
  /** What's still to be done. */
  left?: Array<string>;
  memories?: Array<Named>;
  /** What it works on, with the names they had then. */
  objects?: Array<Named>;
  /** The proposal that it made. Left out for everybody who can't see that one. */
  proposal?: Named | null;
  state?: WorkState;
  /** What came of it. Markdown. */
  summary?: string;
  /** What it's about to do. */
  task: string;
};

/** A session that began, with what to know for it. */
export type WorkBegun = {
  briefing: TaskBriefing;
  session: Work;
};

/** A part of a list. With `next` as `cursor` there's more of it. */
export type WorkPage = {
  items: Array<Work>;
  /** Missing at the end. */
  next?: string | null;
};

/** What an agent says when it begins. */
export type WorkPlan = {
  /** What it calls itself. Without it, it's what the key is called. */
  agent?: string | null;
  /** Whether nobody else may work there meanwhile. It's refused if somebody does, and it needs objects or files. */
  alone?: boolean;
  /** Files or folders that it's going to change, from the top of the repository on. */
  files?: Array<string>;
  /** What it's about: ids or names. Say what something is in if several have its name, as in `Shop / Web`. Without these and files it's found by what the task says. */
  objects?: Array<string>;
  /** The id of a proposal that it works on. */
  proposal?: string | null;
  /** The name, the address or the id of the repository. Only needed if the landscape has several. */
  repository?: string | null;
  /** What it's about to do, in a sentence or two. */
  task?: string;
};

/** What an agent says at the end. */
export type WorkResult = {
  /** The ids of memories that turned out to be right. They're confirmed by that. */
  confirmed?: Array<string>;
  /** The ids of decisions that it made. */
  decisions?: Array<string>;
  /** Whether it ended without coming to what was wanted. */
  givenUp?: boolean;
  /** What's still to be done, each in a line. */
  left?: Array<string>;
  /** The ids of memories that it made. */
  memories?: Array<string>;
  /** The id of the proposal that it made. */
  proposal?: string | null;
  /** What came of it, in Markdown. It's kept at what it worked on. */
  summary?: string;
};

export type WorkState = "working" | "done" | "given-up" | "silent";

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
  'boards.create': { method: 'POST', path: '/boards', file: false, body: 'application/json' },
  'boards.delete': { method: 'DELETE', path: '/boards/{board}', file: false, body: null },
  'boards.drawing': { method: 'GET', path: '/boards/{board}/drawing', file: true, body: null },
  'boards.get': { method: 'GET', path: '/boards/{board}', file: false, body: null },
  'boards.list': { method: 'GET', path: '/boards', file: false, body: null },
  'breaches.list': { method: 'GET', path: '/landscapes/{landscape}/breaches', file: false, body: null },
  'breaches.summary': { method: 'GET', path: '/landscapes/{landscape}/breaches/summary', file: false, body: null },
  'catalog.get': { method: 'GET', path: '/technologies/{technology}', file: false, body: null },
  'catalog.list': { method: 'GET', path: '/technologies', file: false, body: null },
  'catalog.picture': { method: 'GET', path: '/technologies/{technology}/picture', file: true, body: null },
  'channels.create': { method: 'POST', path: '/landscapes/{landscape}/channels', file: false, body: 'application/json' },
  'channels.delete': { method: 'DELETE', path: '/landscapes/{landscape}/channels/{channel}', file: false, body: null },
  'channels.get': { method: 'GET', path: '/landscapes/{landscape}/channels/{channel}', file: false, body: null },
  'channels.list': { method: 'GET', path: '/landscapes/{landscape}/channels', file: false, body: null },
  'channels.update': { method: 'PATCH', path: '/landscapes/{landscape}/channels/{channel}', file: false, body: 'application/json' },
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
  'contracts.compare': { method: 'POST', path: '/landscapes/{landscape}/contracts/{contract}/compare', file: false, body: 'application/json' },
  'contracts.contents': { method: 'GET', path: '/landscapes/{landscape}/contracts/{contract}/contents', file: false, body: null },
  'contracts.create': { method: 'POST', path: '/landscapes/{landscape}/contracts', file: false, body: 'application/json' },
  'contracts.delete': { method: 'DELETE', path: '/landscapes/{landscape}/contracts/{contract}', file: false, body: null },
  'contracts.get': { method: 'GET', path: '/landscapes/{landscape}/contracts/{contract}', file: false, body: null },
  'contracts.list': { method: 'GET', path: '/landscapes/{landscape}/contracts', file: false, body: null },
  'contracts.update': { method: 'PATCH', path: '/landscapes/{landscape}/contracts/{contract}', file: false, body: 'application/json' },
  'dashboards.delete': { method: 'DELETE', path: '/landscapes/{landscape}/dashboards/{dashboard}', file: false, body: null },
  'dashboards.list': { method: 'GET', path: '/landscapes/{landscape}/dashboards', file: false, body: null },
  'dashboards.put': { method: 'PUT', path: '/landscapes/{landscape}/dashboards/{dashboard}', file: false, body: 'application/json' },
  'dashboards.values': { method: 'GET', path: '/landscapes/{landscape}/dashboards/{dashboard}/values', file: false, body: null },
  'decisions.create': { method: 'POST', path: '/landscapes/{landscape}/decisions', file: false, body: 'application/json' },
  'decisions.delete': { method: 'DELETE', path: '/landscapes/{landscape}/decisions/{decision}', file: false, body: null },
  'decisions.get': { method: 'GET', path: '/landscapes/{landscape}/decisions/{decision}', file: false, body: null },
  'decisions.list': { method: 'GET', path: '/landscapes/{landscape}/decisions', file: false, body: null },
  'decisions.update': { method: 'PATCH', path: '/landscapes/{landscape}/decisions/{decision}', file: false, body: 'application/json' },
  'delivery.get': { method: 'GET', path: '/landscapes/{landscape}/delivery', file: false, body: null },
  'deployments.list': { method: 'GET', path: '/landscapes/{landscape}/deployments', file: false, body: null },
  'diagramGroups.create': { method: 'POST', path: '/landscapes/{landscape}/diagram-groups', file: false, body: 'application/json' },
  'diagramGroups.delete': { method: 'DELETE', path: '/landscapes/{landscape}/diagram-groups/{group}', file: false, body: null },
  'diagramGroups.exists': { method: 'GET', path: '/landscapes/{landscape}/diagram-groups/{group}/exists', file: false, body: null },
  'diagramGroups.get': { method: 'GET', path: '/landscapes/{landscape}/diagram-groups/{group}', file: false, body: null },
  'diagramGroups.list': { method: 'GET', path: '/landscapes/{landscape}/diagram-groups', file: false, body: null },
  'diagramGroups.update': { method: 'PATCH', path: '/landscapes/{landscape}/diagram-groups/{group}', file: false, body: 'application/json' },
  'diagrams.content': { method: 'GET', path: '/landscapes/{landscape}/diagrams/{diagram}/content', file: false, body: null },
  'diagrams.create': { method: 'POST', path: '/landscapes/{landscape}/diagrams', file: false, body: 'application/json' },
  'diagrams.delete': { method: 'DELETE', path: '/landscapes/{landscape}/diagrams/{diagram}', file: false, body: null },
  'diagrams.edit': { method: 'PATCH', path: '/landscapes/{landscape}/diagrams/{diagram}/content', file: false, body: 'application/json' },
  'diagrams.exists': { method: 'GET', path: '/landscapes/{landscape}/diagrams/{diagram}/exists', file: false, body: null },
  'diagrams.fill': { method: 'POST', path: '/landscapes/{landscape}/diagrams/{diagram}/fill', file: false, body: null },
  'diagrams.get': { method: 'GET', path: '/landscapes/{landscape}/diagrams/{diagram}', file: false, body: null },
  'diagrams.list': { method: 'GET', path: '/landscapes/{landscape}/diagrams', file: false, body: null },
  'diagrams.mermaid': { method: 'GET', path: '/landscapes/{landscape}/diagrams/{diagram}/mermaid', file: true, body: null },
  'diagrams.thumbnail': { method: 'GET', path: '/landscapes/{landscape}/diagrams/{diagram}/thumbnail', file: true, body: null },
  'diagrams.thumbnails': { method: 'GET', path: '/landscapes/{landscape}/diagram-thumbnails', file: false, body: null },
  'diagrams.update': { method: 'PATCH', path: '/landscapes/{landscape}/diagrams/{diagram}', file: false, body: 'application/json' },
  'documents.attach': { method: 'POST', path: '/landscapes/{landscape}/documents/{document}/attachments', file: false, body: 'application/octet-stream' },
  'documents.attachment': { method: 'GET', path: '/landscapes/{landscape}/documents/{document}/attachments/{attachment}', file: true, body: null },
  'documents.create': { method: 'POST', path: '/landscapes/{landscape}/documents', file: false, body: 'application/json' },
  'documents.delete': { method: 'DELETE', path: '/landscapes/{landscape}/documents/{document}', file: false, body: null },
  'documents.detach': { method: 'DELETE', path: '/landscapes/{landscape}/documents/{document}/attachments/{attachment}', file: false, body: null },
  'documents.get': { method: 'GET', path: '/landscapes/{landscape}/documents/{document}', file: false, body: null },
  'documents.list': { method: 'GET', path: '/landscapes/{landscape}/documents', file: false, body: null },
  'documents.update': { method: 'PATCH', path: '/landscapes/{landscape}/documents/{document}', file: false, body: 'application/json' },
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
  'environments.create': { method: 'POST', path: '/landscapes/{landscape}/environments', file: false, body: 'application/json' },
  'environments.delete': { method: 'DELETE', path: '/landscapes/{landscape}/environments/{environment}', file: false, body: null },
  'environments.exists': { method: 'GET', path: '/landscapes/{landscape}/environments/{environment}/exists', file: false, body: null },
  'environments.get': { method: 'GET', path: '/landscapes/{landscape}/environments/{environment}', file: false, body: null },
  'environments.list': { method: 'GET', path: '/landscapes/{landscape}/environments', file: false, body: null },
  'environments.update': { method: 'PATCH', path: '/landscapes/{landscape}/environments/{environment}', file: false, body: 'application/json' },
  'exports.begin': { method: 'POST', path: '/landscapes/{landscape}/exports', file: false, body: 'application/json' },
  'findings.list': { method: 'GET', path: '/landscapes/{landscape}/findings', file: false, body: null },
  'flows.addPath': { method: 'POST', path: '/landscapes/{landscape}/flows/{flow}/steps/{step}/paths', file: false, body: 'application/json' },
  'flows.addStep': { method: 'POST', path: '/landscapes/{landscape}/flows/{flow}/steps', file: false, body: 'application/json' },
  'flows.code': { method: 'GET', path: '/landscapes/{landscape}/flows/{flow}/code', file: true, body: null },
  'flows.create': { method: 'POST', path: '/landscapes/{landscape}/flows', file: false, body: 'application/json' },
  'flows.delete': { method: 'DELETE', path: '/landscapes/{landscape}/flows/{flow}', file: false, body: null },
  'flows.deletePath': { method: 'DELETE', path: '/landscapes/{landscape}/flows/{flow}/paths/{path}', file: false, body: null },
  'flows.deleteStep': { method: 'DELETE', path: '/landscapes/{landscape}/flows/{flow}/steps/{step}', file: false, body: null },
  'flows.dynamic': { method: 'GET', path: '/landscapes/{landscape}/flows/{flow}/dynamic', file: true, body: null },
  'flows.exists': { method: 'GET', path: '/landscapes/{landscape}/flows/{flow}/exists', file: false, body: null },
  'flows.get': { method: 'GET', path: '/landscapes/{landscape}/flows/{flow}', file: false, body: null },
  'flows.list': { method: 'GET', path: '/landscapes/{landscape}/flows', file: false, body: null },
  'flows.mermaid': { method: 'GET', path: '/landscapes/{landscape}/flows/{flow}/mermaid', file: true, body: null },
  'flows.moveStep': { method: 'POST', path: '/landscapes/{landscape}/flows/{flow}/steps/{step}/move', file: false, body: 'application/json' },
  'flows.text': { method: 'GET', path: '/landscapes/{landscape}/flows/{flow}/text', file: true, body: null },
  'flows.thumbnail': { method: 'GET', path: '/landscapes/{landscape}/flows/{flow}/thumbnail', file: true, body: null },
  'flows.thumbnails': { method: 'GET', path: '/landscapes/{landscape}/flow-thumbnails', file: false, body: null },
  'flows.update': { method: 'PATCH', path: '/landscapes/{landscape}/flows/{flow}', file: false, body: 'application/json' },
  'flows.updatePath': { method: 'PATCH', path: '/landscapes/{landscape}/flows/{flow}/paths/{path}', file: false, body: 'application/json' },
  'flows.updateStep': { method: 'PATCH', path: '/landscapes/{landscape}/flows/{flow}/steps/{step}', file: false, body: 'application/json' },
  'history.changes': { method: 'GET', path: '/landscapes/{landscape}/history/{event}/changes', file: false, body: null },
  'history.get': { method: 'GET', path: '/landscapes/{landscape}/history/{event}', file: false, body: null },
  'history.list': { method: 'GET', path: '/landscapes/{landscape}/history', file: false, body: null },
  'imports.begin': { method: 'POST', path: '/landscapes/{landscape}/imports', file: false, body: 'text/plain' },
  'imports.check': { method: 'POST', path: '/landscapes/{landscape}/imports/check', file: false, body: 'text/plain' },
  'invitations.create': { method: 'POST', path: '/organizations/{organization}/invitations', file: false, body: 'application/json' },
  'invitations.list': { method: 'GET', path: '/organizations/{organization}/invitations', file: false, body: null },
  'invitations.revoke': { method: 'DELETE', path: '/organizations/{organization}/invitations/{invitation}', file: false, body: null },
  'jobs.delete': { method: 'DELETE', path: '/landscapes/{landscape}/jobs/{job}', file: false, body: null },
  'jobs.get': { method: 'GET', path: '/landscapes/{landscape}/jobs/{job}', file: false, body: null },
  'jobs.list': { method: 'GET', path: '/landscapes/{landscape}/jobs', file: false, body: null },
  'jobs.result': { method: 'GET', path: '/landscapes/{landscape}/jobs/{job}/result', file: true, body: null },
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
  'landscapes.previewCopy': { method: 'POST', path: '/landscapes/{landscape}/copy/preview', file: false, body: 'application/json' },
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
  'memories.confirm': { method: 'POST', path: '/landscapes/{landscape}/memories/{memory}/confirm', file: false, body: null },
  'memories.create': { method: 'POST', path: '/landscapes/{landscape}/memories', file: false, body: 'application/json' },
  'memories.delete': { method: 'DELETE', path: '/landscapes/{landscape}/memories/{memory}', file: false, body: null },
  'memories.get': { method: 'GET', path: '/landscapes/{landscape}/memories/{memory}', file: false, body: null },
  'memories.list': { method: 'GET', path: '/landscapes/{landscape}/memories', file: false, body: null },
  'memories.recall': { method: 'GET', path: '/landscapes/{landscape}/memory-answers', file: false, body: null },
  'memories.update': { method: 'PATCH', path: '/landscapes/{landscape}/memories/{memory}', file: false, body: 'application/json' },
  'objects.create': { method: 'POST', path: '/landscapes/{landscape}/objects', file: false, body: 'application/json' },
  'objects.csv': { method: 'GET', path: '/landscapes/{landscape}/objects.csv', file: true, body: null },
  'objects.delete': { method: 'DELETE', path: '/landscapes/{landscape}/objects/{object}', file: false, body: null },
  'objects.dependencies': { method: 'GET', path: '/landscapes/{landscape}/objects/{object}/dependencies', file: false, body: null },
  'objects.dependenciesJson': { method: 'GET', path: '/landscapes/{landscape}/dependencies.json', file: true, body: null },
  'objects.get': { method: 'GET', path: '/landscapes/{landscape}/objects/{object}', file: false, body: null },
  'objects.list': { method: 'GET', path: '/landscapes/{landscape}/objects', file: false, body: null },
  'objects.update': { method: 'PATCH', path: '/landscapes/{landscape}/objects/{object}', file: false, body: 'application/json' },
  'organizationHistory.get': { method: 'GET', path: '/organizations/{organization}/history/{event}', file: false, body: null },
  'organizationHistory.list': { method: 'GET', path: '/organizations/{organization}/history', file: false, body: null },
  'organizationStatistics.byEntity': { method: 'GET', path: '/organizations/{organization}/statistics/by-entity', file: false, body: null },
  'organizationStatistics.byType': { method: 'GET', path: '/organizations/{organization}/statistics/by-type', file: false, body: null },
  'organizations.get': { method: 'GET', path: '/organizations/{organization}', file: false, body: null },
  'organizations.list': { method: 'GET', path: '/organizations', file: false, body: null },
  'organizations.update': { method: 'PATCH', path: '/organizations/{organization}', file: false, body: 'application/json' },
  'pictures.begin': { method: 'POST', path: '/landscapes/{landscape}/diagrams/{diagram}/pictures', file: false, body: 'application/json' },
  'releases.create': { method: 'POST', path: '/landscapes/{landscape}/releases', file: false, body: 'application/json' },
  'releases.delete': { method: 'DELETE', path: '/landscapes/{landscape}/releases/{release}', file: false, body: null },
  'releases.get': { method: 'GET', path: '/landscapes/{landscape}/releases/{release}', file: false, body: null },
  'releases.list': { method: 'GET', path: '/landscapes/{landscape}/releases', file: false, body: null },
  'releases.live': { method: 'GET', path: '/landscapes/{landscape}/live-releases', file: false, body: null },
  'releases.update': { method: 'PATCH', path: '/landscapes/{landscape}/releases/{release}', file: false, body: 'application/json' },
  'replies.create': { method: 'POST', path: '/landscapes/{landscape}/comments/{comment}/replies', file: false, body: 'application/json' },
  'replies.delete': { method: 'DELETE', path: '/landscapes/{landscape}/comments/{comment}/replies/{reply}', file: false, body: null },
  'replies.get': { method: 'GET', path: '/landscapes/{landscape}/comments/{comment}/replies/{reply}', file: false, body: null },
  'replies.list': { method: 'GET', path: '/landscapes/{landscape}/comments/{comment}/replies', file: false, body: null },
  'replies.update': { method: 'PATCH', path: '/landscapes/{landscape}/comments/{comment}/replies/{reply}', file: false, body: 'application/json' },
  'repositories.delete': { method: 'DELETE', path: '/landscapes/{landscape}/repositories/{repository}', file: false, body: null },
  'repositories.list': { method: 'GET', path: '/landscapes/{landscape}/repositories', file: false, body: null },
  'repositories.put': { method: 'PUT', path: '/landscapes/{landscape}/repositories/{repository}', file: false, body: 'application/json' },
  'reverts.create': { method: 'POST', path: '/landscapes/{landscape}/reverts', file: false, body: 'application/json' },
  'reverts.get': { method: 'GET', path: '/landscapes/{landscape}/reverts/{revert}', file: false, body: null },
  'reverts.list': { method: 'GET', path: '/landscapes/{landscape}/reverts', file: false, body: null },
  'reviewRules.get': { method: 'GET', path: '/landscapes/{landscape}/review-rules', file: false, body: null },
  'reviews.ask': { method: 'PATCH', path: '/landscapes/{landscape}/drafts/{draft}/review', file: false, body: 'application/json' },
  'reviews.create': { method: 'POST', path: '/landscapes/{landscape}/drafts/{draft}/reviews', file: false, body: 'application/json' },
  'reviews.list': { method: 'GET', path: '/landscapes/{landscape}/drafts/{draft}/reviews', file: false, body: null },
  'reviews.state': { method: 'GET', path: '/landscapes/{landscape}/drafts/{draft}/review', file: false, body: null },
  'rules.create': { method: 'POST', path: '/landscapes/{landscape}/rules', file: false, body: 'application/json' },
  'rules.delete': { method: 'DELETE', path: '/landscapes/{landscape}/rules/{rule}', file: false, body: null },
  'rules.get': { method: 'GET', path: '/landscapes/{landscape}/rules/{rule}', file: false, body: null },
  'rules.list': { method: 'GET', path: '/landscapes/{landscape}/rules', file: false, body: null },
  'rules.update': { method: 'PATCH', path: '/landscapes/{landscape}/rules/{rule}', file: false, body: 'application/json' },
  'runs.against': { method: 'GET', path: '/landscapes/{landscape}/runs/against', file: false, body: null },
  'runs.delete': { method: 'DELETE', path: '/landscapes/{landscape}/runs/{look}', file: false, body: null },
  'runs.list': { method: 'GET', path: '/landscapes/{landscape}/runs', file: false, body: null },
  'runs.tell': { method: 'PUT', path: '/landscapes/{landscape}/runs', file: false, body: 'application/json' },
  'search.all': { method: 'GET', path: '/search', file: false, body: null },
  'search.landscape': { method: 'GET', path: '/landscapes/{landscape}/search', file: false, body: null },
  'statistics.byEntity': { method: 'GET', path: '/landscapes/{landscape}/statistics/by-entity', file: false, body: null },
  'statistics.byType': { method: 'GET', path: '/landscapes/{landscape}/statistics/by-type', file: false, body: null },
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
  'tasks.list': { method: 'GET', path: '/landscapes/{landscape}/tasks', file: false, body: null },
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
  'webhooks.test': { method: 'POST', path: '/webhooks/{webhook}/test', file: false, body: null },
  'webhooks.update': { method: 'PATCH', path: '/webhooks/{webhook}', file: false, body: 'application/json' },
  'work.beat': { method: 'POST', path: '/landscapes/{landscape}/work-sessions/{session}/beat', file: false, body: null },
  'work.begin': { method: 'POST', path: '/landscapes/{landscape}/work-sessions', file: false, body: 'application/json' },
  'work.brief': { method: 'POST', path: '/landscapes/{landscape}/briefing', file: false, body: 'application/json' },
  'work.finish': { method: 'POST', path: '/landscapes/{landscape}/work-sessions/{session}/finish', file: false, body: 'application/json' },
  'work.guard': { method: 'GET', path: '/landscapes/{landscape}/guard', file: false, body: null },
  'work.list': { method: 'GET', path: '/landscapes/{landscape}/work-sessions', file: false, body: null },
} as const;

export class Boards {
  constructor(private readonly call: Call) {}

  /** Adds a board: an empty one, or with an Excalidraw drawing. Needs a key that can write. */
  create(body: NewBoardFields, options?: Changing): Promise<BoardInfo> {
    return this.call.one('boards.create', {}, body, options) as Promise<BoardInfo>;
  }

  /** Takes a board away from everybody. It needs a key for admins, or the one that made it. For 30 days people can have it back. Needs a key that can write. */
  delete(at: { board: string }, options?: Changing): Promise<void> {
    return this.call.one('boards.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives what's on a board as an Excalidraw file, with its images. Objects of landscapes are boxes with their names. Needs a key that can read. */
  drawing(at: { board: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('boards.drawing', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Gives a board, without what's drawn on it. Needs a key that can read. */
  get(at: { board: string }, options?: Looking): Promise<BoardInfo> {
    return this.call.one('boards.get', at, undefined, options) as Promise<BoardInfo>;
  }

  /** Lists the boards that the key is for. Needs a key that can read. */
  list(at: { folder?: string; landscape?: string; sort?: Sort; text?: string; cursor?: string; limit?: number } = {}, options?: Looking): Promise<BoardInfoPage> {
    return this.call.one('boards.list', at, undefined, options) as Promise<BoardInfoPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { folder?: string; landscape?: string; sort?: Sort; text?: string; limit?: number } = {}, options?: Looking): AsyncIterable<BoardInfo> {
    return this.call.all('boards.list', at, options) as AsyncIterable<BoardInfo>;
  }
}

export class Breaches {
  constructor(private readonly call: Call) {}

  /** Lists what isn't as the rules about the model want it, the most severe first. Those about code need the code: see excalipanel-cli. Needs a key that can read. */
  list(at: { landscape: string; domain?: string; left?: boolean; rule?: string; severity?: Severity; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<BreachPage> {
    return this.call.one('breaches.list', at, undefined, options) as Promise<BreachPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; domain?: string; left?: boolean; rule?: string; severity?: Severity; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Breach> {
    return this.call.all('breaches.list', at, options) as AsyncIterable<Breach>;
  }

  /** Says how each rule came out, and what was looked at. Needs a key that can read. */
  summary(at: { landscape: string; draft?: string; version?: string }, options?: Looking): Promise<RulesSummary> {
    return this.call.one('breaches.summary', at, undefined, options) as Promise<RulesSummary>;
  }
}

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

export class Channels {
  constructor(private readonly call: Call) {}

  /** Adds a channel. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewChannel, options?: Changing): Promise<Channel> {
    return this.call.one('channels.create', at, body, options) as Promise<Channel>;
  }

  /** Deletes a channel. What puts something in and takes something out stays. Needs a key that can write. */
  delete(at: { landscape: string; channel: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('channels.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a channel. Needs a key that can read. */
  get(at: { landscape: string; channel: string; draft?: string; version?: string }, options?: Looking): Promise<Channel> {
    return this.call.one('channels.get', at, undefined, options) as Promise<Channel>;
  }

  /** Lists the channels that messages go through, by name. Needs a key that can read. */
  list(at: { landscape: string; broker?: Broker; object?: string; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<ChannelPage> {
    return this.call.one('channels.list', at, undefined, options) as Promise<ChannelPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; broker?: Broker; object?: string; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Channel> {
    return this.call.all('channels.list', at, options) as AsyncIterable<Channel>;
  }

  /** Changes some fields of a channel. Needs a key that can write. */
  update(at: { landscape: string; channel: string; draft?: string }, body: ChannelFields, options?: Changing): Promise<Channel> {
    return this.call.one('channels.update', at, body, options) as Promise<Channel>;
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
  list(at: { landscape: string; domain?: string; externalId?: string; from?: string; handle?: string; label?: string; relation?: Relation; status?: Status; tag?: string; technology?: string; text?: string; to?: string; via?: string; within?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<ConnectionPage> {
    return this.call.one('connections.list', at, undefined, options) as Promise<ConnectionPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; domain?: string; externalId?: string; from?: string; handle?: string; label?: string; relation?: Relation; status?: Status; tag?: string; technology?: string; text?: string; to?: string; via?: string; within?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Connection> {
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

export class Contracts {
  constructor(private readonly call: Call) {}

  /** Says what differs from how a contract was in a version, or from another text, and what of it breaks others. Nothing is changed. Needs a key that can read. */
  compare(at: { landscape: string; contract: string; draft?: string }, body: Against, options?: Changing): Promise<Compared> {
    return this.call.one('contracts.compare', at, body, options) as Promise<Compared>;
  }

  /** Gives what's in a contract: its operations with what they take and give, and its types. Needs a key that can read. */
  contents(at: { landscape: string; contract: string; draft?: string; version?: string }, options?: Looking): Promise<Contents> {
    return this.call.one('contracts.contents', at, undefined, options) as Promise<Contents>;
  }

  /** Adds a contract. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewContract, options?: Changing): Promise<Contract> {
    return this.call.one('contracts.create', at, body, options) as Promise<Contract>;
  }

  /** Deletes a contract. Needs a key that can write. */
  delete(at: { landscape: string; contract: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('contracts.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a contract with its text. Needs a key that can read. */
  get(at: { landscape: string; contract: string; draft?: string; version?: string }, options?: Looking): Promise<Contract> {
    return this.call.one('contracts.get', at, undefined, options) as Promise<Contract>;
  }

  /** Lists the contracts of interfaces by name, without their texts. Needs a key that can read. */
  list(at: { landscape: string; object?: string; text?: string; type?: ContractKind; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<ContractRowPage> {
    return this.call.one('contracts.list', at, undefined, options) as Promise<ContractRowPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; object?: string; text?: string; type?: ContractKind; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<ContractRow> {
    return this.call.all('contracts.list', at, options) as AsyncIterable<ContractRow>;
  }

  /** Changes some fields of a contract. Needs a key that can write. */
  update(at: { landscape: string; contract: string; draft?: string }, body: ContractFields, options?: Changing): Promise<Contract> {
    return this.call.one('contracts.update', at, body, options) as Promise<Contract>;
  }
}

export class Dashboards {
  constructor(private readonly call: Call) {}

  /** Deletes a dashboard with what was asked for it. Needs a key that can write. */
  delete(at: { landscape: string; dashboard: string }, options?: Changing): Promise<void> {
    return this.call.one('dashboards.delete', at, undefined, options) as Promise<void>;
  }

  /** Lists the dashboards with their tiles. Needs a key that can read. */
  list(at: { landscape: string; cursor?: string; limit?: number }, options?: Looking): Promise<DashboardPage> {
    return this.call.one('dashboards.list', at, undefined, options) as Promise<DashboardPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; limit?: number }, options?: Looking): AsyncIterable<Dashboard> {
    return this.call.all('dashboards.list', at, options) as AsyncIterable<Dashboard>;
  }

  /** Adds a dashboard, or changes it. Only people let a server ask other programs, so tiles that do can only stay as they are. Needs a key that can write. */
  put(at: { landscape: string; dashboard: string }, body: DashboardFields, options?: Changing): Promise<Dashboard> {
    return this.call.one('dashboards.put', at, body, options) as Promise<Dashboard>;
  }

  /** Gives what each tile of a dashboard shows now. Needs a key that can read. */
  values(at: { landscape: string; dashboard: string }, options?: Looking): Promise<Array<TileValue>> {
    return this.call.one('dashboards.values', at, undefined, options) as Promise<Array<TileValue>>;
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

export class DeliveryApi {
  constructor(private readonly call: Call) {}

  /** Gives four numbers about how things are brought to an environment. Needs a key that can read. */
  get(at: { landscape: string; environment?: string; object?: string; team?: string; weeks?: number }, options?: Looking): Promise<DeliveryNumbers> {
    return this.call.one('delivery.get', at, undefined, options) as Promise<DeliveryNumbers>;
  }
}

export class Deployments {
  constructor(private readonly call: Call) {}

  /** Lists what runs in which environment, and what's missing in one. Needs a key that can read. */
  list(at: { landscape: string; domain?: string; missing?: boolean; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<DeploymentPage> {
    return this.call.one('deployments.list', at, undefined, options) as Promise<DeploymentPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; domain?: string; missing?: boolean; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Deployment> {
    return this.call.all('deployments.list', at, options) as AsyncIterable<Deployment>;
  }
}

export class DiagramGroups {
  constructor(private readonly call: Call) {}

  /** Adds a group of diagrams. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewGroup, options?: Changing): Promise<DiagramGroup> {
    return this.call.one('diagramGroups.create', at, body, options) as Promise<DiagramGroup>;
  }

  /** Deletes a group. The diagrams in it stay. Needs a key that can write. */
  delete(at: { landscape: string; group: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('diagramGroups.delete', at, undefined, options) as Promise<void>;
  }

  /** Whether there's a group of diagrams. Needs a key that can read. */
  exists(at: { landscape: string; group: string; draft?: string; version?: string }, options?: Looking): Promise<Exists> {
    return this.call.one('diagramGroups.exists', at, undefined, options) as Promise<Exists>;
  }

  /** Gives a group of diagrams. Needs a key that can read. */
  get(at: { landscape: string; group: string; draft?: string; version?: string }, options?: Looking): Promise<DiagramGroup> {
    return this.call.one('diagramGroups.get', at, undefined, options) as Promise<DiagramGroup>;
  }

  /** Lists groups of diagrams by name. Needs a key that can read. */
  list(at: { landscape: string; scope?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<DiagramGroupPage> {
    return this.call.one('diagramGroups.list', at, undefined, options) as Promise<DiagramGroupPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; scope?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<DiagramGroup> {
    return this.call.all('diagramGroups.list', at, options) as AsyncIterable<DiagramGroup>;
  }

  /** Changes some fields of a group of diagrams. Needs a key that can write. */
  update(at: { landscape: string; group: string; draft?: string }, body: GroupFields, options?: Changing): Promise<DiagramGroup> {
    return this.call.one('diagramGroups.update', at, body, options) as Promise<DiagramGroup>;
  }
}

export class Diagrams {
  constructor(private readonly call: Call) {}

  /** Gives all that's on a diagram. Needs a key that can read. */
  content(at: { landscape: string; diagram: string; draft?: string; version?: string }, options?: Looking): Promise<Content> {
    return this.call.one('diagrams.content', at, undefined, options) as Promise<Content>;
  }

  /** Adds a diagram, with objects on it if you like. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewDiagram, options?: Changing): Promise<DiagramInfo> {
    return this.call.one('diagrams.create', at, body, options) as Promise<DiagramInfo>;
  }

  /** Deletes a diagram with its flows. What was on it stays in the model. Needs a key that can write. */
  delete(at: { landscape: string; diagram: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('diagrams.delete', at, undefined, options) as Promise<void>;
  }

  /** Changes what's on a diagram, piece by piece. Needs a key that can write. */
  edit(at: { landscape: string; diagram: string; draft?: string }, body: ContentFields, options?: Changing): Promise<Content> {
    return this.call.one('diagrams.edit', at, body, options) as Promise<Content>;
  }

  /** Whether there's a diagram. Needs a key that can read. */
  exists(at: { landscape: string; diagram: string; draft?: string; version?: string }, options?: Looking): Promise<Exists> {
    return this.call.one('diagrams.exists', at, undefined, options) as Promise<Exists>;
  }

  /** Puts all on a diagram that belongs there and isn't on it yet, with the connections. Needs a key that can write. */
  fill(at: { landscape: string; diagram: string; draft?: string }, options?: Changing): Promise<Content> {
    return this.call.one('diagrams.fill', at, undefined, options) as Promise<Content>;
  }

  /** Gives a diagram, without what's on it. Needs a key that can read. */
  get(at: { landscape: string; diagram: string; draft?: string; version?: string }, options?: Looking): Promise<DiagramInfo> {
    return this.call.one('diagrams.get', at, undefined, options) as Promise<DiagramInfo>;
  }

  /** Lists diagrams by name, or by group. Needs a key that can read. */
  list(at: { landscape: string; domain?: string; environment?: string; group?: string; grouped?: boolean; level?: Level; object?: string; scope?: string; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<DiagramInfoPage> {
    return this.call.one('diagrams.list', at, undefined, options) as Promise<DiagramInfoPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; domain?: string; environment?: string; group?: string; grouped?: boolean; level?: Level; object?: string; scope?: string; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<DiagramInfo> {
    return this.call.all('diagrams.list', at, options) as AsyncIterable<DiagramInfo>;
  }

  /** Gives a diagram as a C4 diagram for Mermaid. Needs a key that can read. */
  mermaid(at: { landscape: string; diagram: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('diagrams.mermaid', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Gives a small picture of a diagram. Needs a key that can read. */
  thumbnail(at: { landscape: string; diagram: string; dark?: boolean; format?: SmallFormat; height?: number; width?: number; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('diagrams.thumbnail', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Says where the small pictures of diagrams are, and which of them changed. Needs a key that can read. */
  thumbnails(at: { landscape: string; domain?: string; environment?: string; group?: string; grouped?: boolean; level?: Level; object?: string; scope?: string; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<ThumbnailPage> {
    return this.call.one('diagrams.thumbnails', at, undefined, options) as Promise<ThumbnailPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  thumbnailsAll(at: { landscape: string; domain?: string; environment?: string; group?: string; grouped?: boolean; level?: Level; object?: string; scope?: string; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Thumbnail> {
    return this.call.all('diagrams.thumbnails', at, options) as AsyncIterable<Thumbnail>;
  }

  /** Changes some fields of a diagram, or what it looks into. Needs a key that can write. */
  update(at: { landscape: string; diagram: string; draft?: string }, body: DiagramFields, options?: Changing): Promise<DiagramInfo> {
    return this.call.one('diagrams.update', at, body, options) as Promise<DiagramInfo>;
  }
}

export class Documents {
  constructor(private readonly call: Call) {}

  /** Attaches a file of up to 10 MB to a document. Needs a key that can write. */
  attach(at: { landscape: string; document: string; name?: string; draft?: string }, body: Sent, options?: Changing): Promise<Document> {
    return this.call.one('documents.attach', at, body, options) as Promise<Document>;
  }

  /** Gives a file that's attached to a document, to be saved. Needs a key that can read. */
  attachment(at: { landscape: string; document: string; attachment: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('documents.attachment', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Adds a document. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewDocument, options?: Changing): Promise<Document> {
    return this.call.one('documents.create', at, body, options) as Promise<Document>;
  }

  /** Deletes a document. Versions still have it, with its files. Needs a key that can write. */
  delete(at: { landscape: string; document: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('documents.delete', at, undefined, options) as Promise<void>;
  }

  /** Takes a file off a document. Needs a key that can write. */
  detach(at: { landscape: string; document: string; attachment: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('documents.detach', at, undefined, options) as Promise<void>;
  }

  /** Gives a document with its text. Needs a key that can read. */
  get(at: { landscape: string; document: string; draft?: string; version?: string }, options?: Looking): Promise<Document> {
    return this.call.one('documents.get', at, undefined, options) as Promise<Document>;
  }

  /** Lists documents by title, without their texts. Needs a key that can read. */
  list(at: { landscape: string; diagram?: string; object?: string; tag?: string; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<DocumentRowPage> {
    return this.call.one('documents.list', at, undefined, options) as Promise<DocumentRowPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; diagram?: string; object?: string; tag?: string; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<DocumentRow> {
    return this.call.all('documents.list', at, options) as AsyncIterable<DocumentRow>;
  }

  /** Changes some fields of a document. Needs a key that can write. */
  update(at: { landscape: string; document: string; draft?: string }, body: DocumentFields, options?: Changing): Promise<Document> {
    return this.call.one('documents.update', at, body, options) as Promise<Document>;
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

export class Environments {
  constructor(private readonly call: Call) {}

  /** Adds an environment, such as Live or Staging. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewEnvironment, options?: Changing): Promise<Environment> {
    return this.call.one('environments.create', at, body, options) as Promise<Environment>;
  }

  /** Deletes an environment with its nodes, what runs on them and its diagrams. Needs a key that can write. */
  delete(at: { landscape: string; environment: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('environments.delete', at, undefined, options) as Promise<void>;
  }

  /** Whether there's an environment. Needs a key that can read. */
  exists(at: { landscape: string; environment: string; draft?: string; version?: string }, options?: Looking): Promise<Exists> {
    return this.call.one('environments.exists', at, undefined, options) as Promise<Exists>;
  }

  /** Gives an environment. Needs a key that can read. */
  get(at: { landscape: string; environment: string; draft?: string; version?: string }, options?: Looking): Promise<Environment> {
    return this.call.one('environments.get', at, undefined, options) as Promise<Environment>;
  }

  /** Lists the environments that things run in, by name. Needs a key that can read. */
  list(at: { landscape: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<EnvironmentPage> {
    return this.call.one('environments.list', at, undefined, options) as Promise<EnvironmentPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Environment> {
    return this.call.all('environments.list', at, options) as AsyncIterable<Environment>;
  }

  /** Changes some fields of an environment. Needs a key that can write. */
  update(at: { landscape: string; environment: string; draft?: string }, body: EnvironmentFields, options?: Changing): Promise<Environment> {
    return this.call.one('environments.update', at, body, options) as Promise<Environment>;
  }
}

export class Exports {
  constructor(private readonly call: Call) {}

  /** Begins to export a landscape, or a part of it, as a file. Needs a key that can read. */
  begin(at: { landscape: string }, body: NewExport, options?: Changing): Promise<Job> {
    return this.call.one('exports.begin', at, body, options) as Promise<Job>;
  }
}

export class Findings {
  constructor(private readonly call: Call) {}

  /** Lists what's worth a look in how a landscape is put together, the most severe first. Needs a key that can read. */
  list(at: { landscape: string; domain?: string; left?: boolean; rule?: Rule; severity?: Severity; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<FindingPage> {
    return this.call.one('findings.list', at, undefined, options) as Promise<FindingPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; domain?: string; left?: boolean; rule?: Rule; severity?: Severity; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Finding> {
    return this.call.all('findings.list', at, options) as AsyncIterable<Finding>;
  }
}

export class Flows {
  constructor(private readonly call: Call) {}

  /** Adds a path to a step that has some, and gives the flow. Needs a key that can write. */
  addPath(at: { landscape: string; flow: string; step: string; draft?: string }, body: NewPath, options?: Changing): Promise<Flow> {
    return this.call.one('flows.addPath', at, body, options) as Promise<Flow>;
  }

  /** Adds a step, also on a path, and gives the flow. Needs a key that can write. */
  addStep(at: { landscape: string; flow: string; draft?: string }, body: NewStep, options?: Changing): Promise<Flow> {
    return this.call.one('flows.addStep', at, body, options) as Promise<Flow>;
  }

  /** Gives a flow as code for PlantUML. Needs a key that can read. */
  code(at: { landscape: string; flow: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('flows.code', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Adds a flow to a diagram. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewFlow, options?: Changing): Promise<Flow> {
    return this.call.one('flows.create', at, body, options) as Promise<Flow>;
  }

  /** Deletes a flow. Needs a key that can write. */
  delete(at: { landscape: string; flow: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('flows.delete', at, undefined, options) as Promise<void>;
  }

  /** Deletes a path with all that's on it, and gives the flow. Needs a key that can write. */
  deletePath(at: { landscape: string; flow: string; path: string; draft?: string }, options?: Changing): Promise<Flow> {
    return this.call.one('flows.deletePath', at, undefined, options) as Promise<Flow>;
  }

  /** Deletes a step with all that's on its paths, and gives the flow. Needs a key that can write. */
  deleteStep(at: { landscape: string; flow: string; step: string; draft?: string }, options?: Changing): Promise<Flow> {
    return this.call.one('flows.deleteStep', at, undefined, options) as Promise<Flow>;
  }

  /** Gives a flow as a dynamic diagram of C4 for Mermaid. Needs a key that can read. */
  dynamic(at: { landscape: string; flow: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('flows.dynamic', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Whether there's a flow. Needs a key that can read. */
  exists(at: { landscape: string; flow: string; draft?: string; version?: string }, options?: Looking): Promise<Exists> {
    return this.call.one('flows.exists', at, undefined, options) as Promise<Exists>;
  }

  /** Gives a flow with all of its steps. Needs a key that can read. */
  get(at: { landscape: string; flow: string; draft?: string; version?: string }, options?: Looking): Promise<Flow> {
    return this.call.one('flows.get', at, undefined, options) as Promise<Flow>;
  }

  /** Lists flows by name. Needs a key that can read. */
  list(at: { landscape: string; connection?: string; diagram?: string; object?: string; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<FlowPage> {
    return this.call.one('flows.list', at, undefined, options) as Promise<FlowPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; connection?: string; diagram?: string; object?: string; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Flow> {
    return this.call.all('flows.list', at, options) as AsyncIterable<Flow>;
  }

  /** Gives a flow as a sequence diagram for Mermaid. Needs a key that can read. */
  mermaid(at: { landscape: string; flow: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('flows.mermaid', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Moves a step with all that's on its paths, also onto a path or out of one, and gives the flow. Needs a key that can write. */
  moveStep(at: { landscape: string; flow: string; step: string; draft?: string }, body: Spot, options?: Changing): Promise<Flow> {
    return this.call.one('flows.moveStep', at, body, options) as Promise<Flow>;
  }

  /** Gives a flow as an outline to read. Needs a key that can read. */
  text(at: { landscape: string; flow: string; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('flows.text', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Gives a small picture of a flow: its diagram, with the numbers of the steps. Needs a key that can read. */
  thumbnail(at: { landscape: string; flow: string; dark?: boolean; format?: SmallFormat; height?: number; width?: number; draft?: string; version?: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('flows.thumbnail', at, undefined, options) as Promise<Uint8Array>;
  }

  /** Says where the small pictures of flows are, and which of them changed. Needs a key that can read. */
  thumbnails(at: { landscape: string; connection?: string; diagram?: string; object?: string; text?: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<ThumbnailPage> {
    return this.call.one('flows.thumbnails', at, undefined, options) as Promise<ThumbnailPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  thumbnailsAll(at: { landscape: string; connection?: string; diagram?: string; object?: string; text?: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Thumbnail> {
    return this.call.all('flows.thumbnails', at, options) as AsyncIterable<Thumbnail>;
  }

  /** Changes some fields of a flow, or all of its steps. Needs a key that can write. */
  update(at: { landscape: string; flow: string; draft?: string }, body: FlowFields, options?: Changing): Promise<Flow> {
    return this.call.one('flows.update', at, body, options) as Promise<Flow>;
  }

  /** Gives a path another name or another place, and gives the flow. Needs a key that can write. */
  updatePath(at: { landscape: string; flow: string; path: string; draft?: string }, body: PathChange, options?: Changing): Promise<Flow> {
    return this.call.one('flows.updatePath', at, body, options) as Promise<Flow>;
  }

  /** Changes some fields of a step, wherever it is in the flow, and gives the flow. Needs a key that can write. */
  updateStep(at: { landscape: string; flow: string; step: string; draft?: string }, body: StepFields, options?: Changing): Promise<Flow> {
    return this.call.one('flows.updateStep', at, body, options) as Promise<Flow>;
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

export class Imports {
  constructor(private readonly call: Call) {}

  /** Begins to import a file into a landscape, or into a proposal. With Expected-Revision only if nothing was changed since. Needs a key that can write. */
  begin(at: { landscape: string; known?: KnownWord; rest?: RestWord; draft?: string }, body: Sent, options?: Changing): Promise<Job> {
    return this.call.one('imports.begin', at, body, options) as Promise<Job>;
  }

  /** Says what importing a file would change, and what's wrong with it. Nothing is changed. Needs a key that can read. */
  check(at: { landscape: string; known?: KnownWord; rest?: RestWord; draft?: string }, body: Sent, options?: Changing): Promise<ImportCheck> {
    return this.call.one('imports.check', at, body, options) as Promise<ImportCheck>;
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

export class Jobs {
  constructor(private readonly call: Call) {}

  /** Deletes a job that isn't running, with its result. What was imported stays. Needs a key that can write. */
  delete(at: { landscape: string; job: string }, options?: Changing): Promise<void> {
    return this.call.one('jobs.delete', at, undefined, options) as Promise<void>;
  }

  /** Says how far a job is, and why it failed. Needs a key that can read. */
  get(at: { landscape: string; job: string }, options?: Looking): Promise<Job> {
    return this.call.one('jobs.get', at, undefined, options) as Promise<Job>;
  }

  /** Lists the jobs of this key, the last one first. A key for admins gets all. Needs a key that can read. */
  list(at: { landscape: string; kind?: JobKind; state?: JobState; cursor?: string; limit?: number }, options?: Looking): Promise<JobPage> {
    return this.call.one('jobs.list', at, undefined, options) as Promise<JobPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; kind?: JobKind; state?: JobState; limit?: number }, options?: Looking): AsyncIterable<Job> {
    return this.call.all('jobs.list', at, options) as AsyncIterable<Job>;
  }

  /** Gives what a job made: a file, or for an import what it changed. Needs a key that can read. */
  result(at: { landscape: string; job: string }, options?: Looking): Promise<Uint8Array> {
    return this.call.one('jobs.result', at, undefined, options) as Promise<Uint8Array>;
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
    return this.call.one('landscapes.previewCopy', at, body, options) as Promise<CopyPreview>;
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

export class Memories {
  constructor(private readonly call: Call) {}

  /** Says that a memory is still right. Needs a key that can write. */
  confirm(at: { landscape: string; memory: string }, options?: Changing): Promise<Memory> {
    return this.call.one('memories.confirm', at, undefined, options) as Promise<Memory>;
  }

  /** Notes something, confirms the same that's there, or takes the place of an older one. If there are some like it, nothing is kept and they're told. Needs a key that can write. */
  create(at: { landscape: string }, body: NewMemory, options?: Changing): Promise<Remembered> {
    return this.call.one('memories.create', at, body, options) as Promise<Remembered>;
  }

  /** Deletes a memory. Those that it took the place of count again. Needs a key that can write. */
  delete(at: { landscape: string; memory: string }, options?: Changing): Promise<void> {
    return this.call.one('memories.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a memory. Needs a key that can read. */
  get(at: { landscape: string; memory: string }, options?: Looking): Promise<LandscapeMemory> {
    return this.call.one('memories.get', at, undefined, options) as Promise<LandscapeMemory>;
  }

  /** Lists what people and programs noted, what was confirmed last first. Needs a key that can read. */
  list(at: { landscape: string; kind?: MemoryKind; object?: string; state?: MemoryState; text?: string; cursor?: string; limit?: number }, options?: Looking): Promise<LandscapeMemoryPage> {
    return this.call.one('memories.list', at, undefined, options) as Promise<LandscapeMemoryPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; kind?: MemoryKind; object?: string; state?: MemoryState; text?: string; limit?: number }, options?: Looking): AsyncIterable<LandscapeMemory> {
    return this.call.all('memories.list', at, options) as AsyncIterable<LandscapeMemory>;
  }

  /** Finds the memories that come closest to a question by their words. Needs a key that can read. */
  recall(at: { landscape: string; limit?: number; object?: string; question?: string }, options?: Looking): Promise<RecalledMemories> {
    return this.call.one('memories.recall', at, undefined, options) as Promise<RecalledMemories>;
  }

  /** Changes how a memory is written. Needs a key that can write. */
  update(at: { landscape: string; memory: string }, body: MemoryFields, options?: Changing): Promise<Memory> {
    return this.call.one('memories.update', at, body, options) as Promise<Memory>;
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
  list(at: { landscape: string; domain?: string; environment?: string; external?: boolean; externalId?: string; handle?: string; label?: string; of?: string; parent?: string; status?: Status; subtype?: Subtype; tag?: string; team?: string; technology?: string; text?: string; type?: ObjectKind; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<ObjectPage> {
    return this.call.one('objects.list', at, undefined, options) as Promise<ObjectPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; domain?: string; environment?: string; external?: boolean; externalId?: string; handle?: string; label?: string; of?: string; parent?: string; status?: Status; subtype?: Subtype; tag?: string; team?: string; technology?: string; text?: string; type?: ObjectKind; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<Object> {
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
    return this.call.one('organizationHistory.get', at, undefined, options) as Promise<EventDetails>;
  }

  /** Lists what was done to all landscapes that the key is for, the latest first. Needs a key that can read. */
  list(at: { organization: string; by?: string; deed?: Done; from?: string; kind?: string; landscape?: string; record?: string; to?: string; cursor?: string; limit?: number }, options?: Looking): Promise<EventPage> {
    return this.call.one('organizationHistory.list', at, undefined, options) as Promise<EventPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { organization: string; by?: string; deed?: Done; from?: string; kind?: string; landscape?: string; record?: string; to?: string; limit?: number }, options?: Looking): AsyncIterable<Event> {
    return this.call.all('organizationHistory.list', at, options) as AsyncIterable<Event>;
  }
}

export class OrganizationStatistics {
  constructor(private readonly call: Call) {}

  /** Lists the records that were changed in all of them, those with the most changes first. Needs a key that can read. */
  byEntity(at: { organization: string; from?: string; kind?: string; record?: string; to?: string; cursor?: string; limit?: number }, options?: Looking): Promise<EntityPage> {
    return this.call.one('organizationStatistics.byEntity', at, undefined, options) as Promise<EntityPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  byEntityAll(at: { organization: string; from?: string; kind?: string; record?: string; to?: string; limit?: number }, options?: Looking): AsyncIterable<Entity> {
    return this.call.all('organizationStatistics.byEntity', at, options) as AsyncIterable<Entity>;
  }

  /** Counts what was done to all landscapes that the key is for. Needs a key that can read. */
  byType(at: { organization: string; from?: string; to?: string }, options?: Looking): Promise<ByType> {
    return this.call.one('organizationStatistics.byType', at, undefined, options) as Promise<ByType>;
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

export class Pictures {
  constructor(private readonly call: Call) {}

  /** Begins to draw a diagram as PNG, SVG or PDF. Needs a key that can read. */
  begin(at: { landscape: string; diagram: string }, body: NewPicture, options?: Changing): Promise<Job> {
    return this.call.one('pictures.begin', at, body, options) as Promise<Job>;
  }
}

export class Releases {
  constructor(private readonly call: Call) {}

  /** Tells that something was brought to an environment, or is about to be. Needs a key that can write. */
  create(at: { landscape: string }, body: NewRelease, options?: Changing): Promise<Release> {
    return this.call.one('releases.create', at, body, options) as Promise<Release>;
  }

  /** Deletes a release, as if nobody had told of it. Needs a key that can write. */
  delete(at: { landscape: string; release: string }, options?: Changing): Promise<void> {
    return this.call.one('releases.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a release. Needs a key that can read. */
  get(at: { landscape: string; release: string }, options?: Looking): Promise<Release> {
    return this.call.one('releases.get', at, undefined, options) as Promise<Release>;
  }

  /** Lists what was brought where, the last one first. Needs a key that can read. */
  list(at: { landscape: string; environment?: string; object?: string; status?: ReleaseStatus; cursor?: string; limit?: number }, options?: Looking): Promise<ReleasePage> {
    return this.call.one('releases.list', at, undefined, options) as Promise<ReleasePage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; environment?: string; object?: string; status?: ReleaseStatus; limit?: number }, options?: Looking): AsyncIterable<Release> {
    return this.call.all('releases.list', at, options) as AsyncIterable<Release>;
  }

  /** Lists what's live of each thing in each environment. Needs a key that can read. */
  live(at: { landscape: string; cursor?: string; limit?: number }, options?: Looking): Promise<LiveReleasePage> {
    return this.call.one('releases.live', at, undefined, options) as Promise<LiveReleasePage>;
  }

  /** The same, one after the other, however many pages that takes. */
  liveAll(at: { landscape: string; limit?: number }, options?: Looking): AsyncIterable<LiveRelease> {
    return this.call.all('releases.live', at, options) as AsyncIterable<LiveRelease>;
  }

  /** Changes a release, such as from under way to live. Needs a key that can write. */
  update(at: { landscape: string; release: string }, body: ReleaseFields, options?: Changing): Promise<Release> {
    return this.call.one('releases.update', at, body, options) as Promise<Release>;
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

export class Repositories {
  constructor(private readonly call: Call) {}

  /** Deletes a repository, and takes it off all that says it's in there. Needs a key that can write. */
  delete(at: { landscape: string; repository: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('repositories.delete', at, undefined, options) as Promise<void>;
  }

  /** Lists the repositories that things in a landscape are in, by name. Needs a key that can read. */
  list(at: { landscape: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<LandscapeRepositoryPage> {
    return this.call.one('repositories.list', at, undefined, options) as Promise<LandscapeRepositoryPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<LandscapeRepository> {
    return this.call.all('repositories.list', at, options) as AsyncIterable<LandscapeRepository>;
  }

  /** Adds a repository, or changes the one with this id. Needs a key that can write. */
  put(at: { landscape: string; repository: string; draft?: string }, body: RepositoryFields, options?: Changing): Promise<LandscapeRepository> {
    return this.call.one('repositories.put', at, body, options) as Promise<LandscapeRepository>;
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

export class ReviewRules {
  constructor(private readonly call: Call) {}

  /** Gives what a landscape asks for before anything changes in it. Only people who are admins decide that, in the app. Needs a key that can read. */
  get(at: { landscape: string }, options?: Looking): Promise<Rules> {
    return this.call.one('reviewRules.get', at, undefined, options) as Promise<Rules>;
  }
}

export class Reviews {
  constructor(private readonly call: Call) {}

  /** Says that a proposal is ready for review, and asks people to look at it. Needs a key that can write. */
  ask(at: { landscape: string; draft: string }, body: ReviewFields, options?: Changing): Promise<Standing> {
    return this.call.one('reviews.ask', at, body, options) as Promise<Standing>;
  }

  /** Says something about a proposal, and whether it can be merged as it is. Needs a key that can write. */
  create(at: { landscape: string; draft: string }, body: SayReview, options?: Changing): Promise<Review> {
    return this.call.one('reviews.create', at, body, options) as Promise<Review>;
  }

  /** Lists what was said about a proposal, the first one first. Needs a key that can read. */
  list(at: { landscape: string; draft: string; cursor?: string; limit?: number }, options?: Looking): Promise<ReviewPage> {
    return this.call.one('reviews.list', at, undefined, options) as Promise<ReviewPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; draft: string; limit?: number }, options?: Looking): AsyncIterable<Review> {
    return this.call.all('reviews.list', at, options) as AsyncIterable<Review>;
  }

  /** Gives how it stands with a proposal: its state, who's asked, and what's still missing. Needs a key that can read. */
  state(at: { landscape: string; draft: string }, options?: Looking): Promise<Standing> {
    return this.call.one('reviews.state', at, undefined, options) as Promise<Standing>;
  }
}

export class RulesApi {
  constructor(private readonly call: Call) {}

  /** Adds a rule. Needs a key that can write. */
  create(at: { landscape: string; draft?: string }, body: NewRule, options?: Changing): Promise<LandscapeRule> {
    return this.call.one('rules.create', at, body, options) as Promise<LandscapeRule>;
  }

  /** Deletes a rule. Needs a key that can write. */
  delete(at: { landscape: string; rule: string; draft?: string }, options?: Changing): Promise<void> {
    return this.call.one('rules.delete', at, undefined, options) as Promise<void>;
  }

  /** Gives a rule. Needs a key that can read. */
  get(at: { landscape: string; rule: string; draft?: string; version?: string }, options?: Looking): Promise<LandscapeRule> {
    return this.call.one('rules.get', at, undefined, options) as Promise<LandscapeRule>;
  }

  /** Lists the rules of a landscape in their order. Needs a key that can read. */
  list(at: { landscape: string; draft?: string; version?: string; cursor?: string; limit?: number }, options?: Looking): Promise<LandscapeRulePage> {
    return this.call.one('rules.list', at, undefined, options) as Promise<LandscapeRulePage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; draft?: string; version?: string; limit?: number }, options?: Looking): AsyncIterable<LandscapeRule> {
    return this.call.all('rules.list', at, options) as AsyncIterable<LandscapeRule>;
  }

  /** Changes some fields of a rule. Needs a key that can write. */
  update(at: { landscape: string; rule: string; draft?: string }, body: RuleFields, options?: Changing): Promise<LandscapeRule> {
    return this.call.one('rules.update', at, body, options) as Promise<LandscapeRule>;
  }
}

export class Runs {
  constructor(private readonly call: Call) {}

  /** Holds what runs against an environment: what's only there, only in the model, or different. Needs a key that can read. */
  against(at: { landscape: string; environment?: string }, options?: Looking): Promise<RunsAgainstModel> {
    return this.call.one('runs.against', at, undefined, options) as Promise<RunsAgainstModel>;
  }

  /** Forgets what was found in a cluster. Needs a key that can write. */
  delete(at: { landscape: string; look: string }, options?: Changing): Promise<void> {
    return this.call.one('runs.delete', at, undefined, options) as Promise<void>;
  }

  /** Lists what was found running, one for each cluster in an environment. Needs a key that can read. */
  list(at: { landscape: string; cursor?: string; limit?: number }, options?: Looking): Promise<ClusterLookPage> {
    return this.call.one('runs.list', at, undefined, options) as Promise<ClusterLookPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; limit?: number }, options?: Looking): AsyncIterable<ClusterLook> {
    return this.call.all('runs.list', at, options) as AsyncIterable<ClusterLook>;
  }

  /** Tells what runs in a cluster. What it told before is replaced. Needs a key that can write. */
  tell(at: { landscape: string }, body: NewClusterLook, options?: Changing): Promise<ClusterLook> {
    return this.call.one('runs.tell', at, body, options) as Promise<ClusterLook>;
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
    return this.call.one('statistics.byEntity', at, undefined, options) as Promise<EntityPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  byEntityAll(at: { landscape: string; from?: string; kind?: string; record?: string; to?: string; limit?: number }, options?: Looking): AsyncIterable<Entity> {
    return this.call.all('statistics.byEntity', at, options) as AsyncIterable<Entity>;
  }

  /** Counts what was done to a landscape by what kind of deed it was, and by kind of record. Needs a key that can read. */
  byType(at: { landscape: string; from?: string; to?: string }, options?: Looking): Promise<ByType> {
    return this.call.one('statistics.byType', at, undefined, options) as Promise<ByType>;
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

export class Tasks {
  constructor(private readonly call: Call) {}

  /** Lists comments that somebody has something to do about, by their day. They're changed as comments. Needs a key that can read. */
  list(at: { landscape: string; done?: boolean; object?: string; to?: string; until?: string; cursor?: string; limit?: number }, options?: Looking): Promise<TaskInfoPage> {
    return this.call.one('tasks.list', at, undefined, options) as Promise<TaskInfoPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; done?: boolean; object?: string; to?: string; until?: string; limit?: number }, options?: Looking): AsyncIterable<TaskInfo> {
    return this.call.all('tasks.list', at, options) as AsyncIterable<TaskInfo>;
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

  /** Sends a test there at once, and tells what came of it. Needs a key that can look after the organization. */
  test(at: { webhook: string }, options?: Changing): Promise<WebhookTest> {
    return this.call.one('webhooks.test', at, undefined, options) as Promise<WebhookTest>;
  }

  /** Changes a webhook, or turns it on or off. Needs a key that can look after the organization. */
  update(at: { webhook: string }, body: HookFields, options?: Changing): Promise<HookInfo> {
    return this.call.one('webhooks.update', at, body, options) as Promise<HookInfo>;
  }
}

export class WorkApi {
  constructor(private readonly call: Call) {}

  /** Says that an agent is still at it. It ends by itself after 30 minutes without. Needs a key that can write. */
  beat(at: { landscape: string; session: string }, options?: Changing): Promise<Work> {
    return this.call.one('work.beat', at, undefined, options) as Promise<Work>;
  }

  /** Says what an agent is about to do and where, and gives it what to know for that. Needs a key that can write. */
  begin(at: { landscape: string }, body: NewWork, options?: Changing): Promise<WorkBegun> {
    return this.call.one('work.begin', at, body, options) as Promise<WorkBegun>;
  }

  /** Gives what one has to know for a task: objects, owners, decisions, rules, memories and who else works there. It changes nothing. Needs a key that can read. */
  brief(at: { landscape: string }, body: WorkPlan, options?: Changing): Promise<TaskBriefing> {
    return this.call.one('work.brief', at, body, options) as Promise<TaskBriefing>;
  }

  /** Ends a session, with what came of it and what's left to do. Needs a key that can write. */
  finish(at: { landscape: string; session: string }, body: WorkResult, options?: Changing): Promise<Work> {
    return this.call.one('work.finish', at, body, options) as Promise<Work>;
  }

  /** Gives what holds for a file before it's changed: rules, who works there and memories. Needs a key that can read. */
  guard(at: { landscape: string; path?: string; repository?: string; session?: string }, options?: Looking): Promise<FileGuard> {
    return this.call.one('work.guard', at, undefined, options) as Promise<FileGuard>;
  }

  /** Lists the sessions of agents, the last one first. Needs a key that can read. */
  list(at: { landscape: string; object?: string; state?: WorkState; cursor?: string; limit?: number }, options?: Looking): Promise<WorkPage> {
    return this.call.one('work.list', at, undefined, options) as Promise<WorkPage>;
  }

  /** The same, one after the other, however many pages that takes. */
  all(at: { landscape: string; object?: string; state?: WorkState; limit?: number }, options?: Looking): AsyncIterable<Work> {
    return this.call.all('work.list', at, options) as AsyncIterable<Work>;
  }
}

/** Everything, in groups. */
export abstract class Groups {
  readonly boards: Boards;
  readonly breaches: Breaches;
  readonly catalog: Catalog;
  readonly channels: Channels;
  readonly comments: Comments;
  readonly connections: Connections;
  readonly contracts: Contracts;
  readonly dashboards: Dashboards;
  readonly decisions: Decisions;
  readonly delivery: DeliveryApi;
  readonly deployments: Deployments;
  readonly diagramGroups: DiagramGroups;
  readonly diagrams: Diagrams;
  readonly documents: Documents;
  readonly domains: Domains;
  readonly drafts: Drafts;
  readonly environments: Environments;
  readonly exports: Exports;
  readonly findings: Findings;
  readonly flows: Flows;
  readonly history: History;
  readonly imports: Imports;
  readonly invitations: Invitations;
  readonly jobs: Jobs;
  readonly landscapeTechnologies: LandscapeTechnologies;
  readonly landscapes: Landscapes;
  readonly links: Links;
  readonly members: Members;
  readonly memories: Memories;
  readonly objects: Objects;
  readonly organizationHistory: OrganizationHistory;
  readonly organizationStatistics: OrganizationStatistics;
  readonly organizations: Organizations;
  readonly pictures: Pictures;
  readonly releases: Releases;
  readonly replies: Replies;
  readonly repositories: Repositories;
  readonly reverts: Reverts;
  readonly reviewRules: ReviewRules;
  readonly reviews: Reviews;
  readonly rules: RulesApi;
  readonly runs: Runs;
  readonly search: Search;
  readonly statistics: Statistics;
  readonly tagGroups: TagGroups;
  readonly tags: Tags;
  readonly tasks: Tasks;
  readonly teams: Teams;
  readonly technologies: Technologies;
  readonly versions: Versions;
  readonly webhookEvents: WebhookEvents;
  readonly webhooks: Webhooks;
  readonly work: WorkApi;

  constructor(call: Call) {
    this.boards = new Boards(call);
    this.breaches = new Breaches(call);
    this.catalog = new Catalog(call);
    this.channels = new Channels(call);
    this.comments = new Comments(call);
    this.connections = new Connections(call);
    this.contracts = new Contracts(call);
    this.dashboards = new Dashboards(call);
    this.decisions = new Decisions(call);
    this.delivery = new DeliveryApi(call);
    this.deployments = new Deployments(call);
    this.diagramGroups = new DiagramGroups(call);
    this.diagrams = new Diagrams(call);
    this.documents = new Documents(call);
    this.domains = new Domains(call);
    this.drafts = new Drafts(call);
    this.environments = new Environments(call);
    this.exports = new Exports(call);
    this.findings = new Findings(call);
    this.flows = new Flows(call);
    this.history = new History(call);
    this.imports = new Imports(call);
    this.invitations = new Invitations(call);
    this.jobs = new Jobs(call);
    this.landscapeTechnologies = new LandscapeTechnologies(call);
    this.landscapes = new Landscapes(call);
    this.links = new Links(call);
    this.members = new Members(call);
    this.memories = new Memories(call);
    this.objects = new Objects(call);
    this.organizationHistory = new OrganizationHistory(call);
    this.organizationStatistics = new OrganizationStatistics(call);
    this.organizations = new Organizations(call);
    this.pictures = new Pictures(call);
    this.releases = new Releases(call);
    this.replies = new Replies(call);
    this.repositories = new Repositories(call);
    this.reverts = new Reverts(call);
    this.reviewRules = new ReviewRules(call);
    this.reviews = new Reviews(call);
    this.rules = new RulesApi(call);
    this.runs = new Runs(call);
    this.search = new Search(call);
    this.statistics = new Statistics(call);
    this.tagGroups = new TagGroups(call);
    this.tags = new Tags(call);
    this.tasks = new Tasks(call);
    this.teams = new Teams(call);
    this.technologies = new Technologies(call);
    this.versions = new Versions(call);
    this.webhookEvents = new WebhookEvents(call);
    this.webhooks = new Webhooks(call);
    this.work = new WorkApi(call);
  }
}
