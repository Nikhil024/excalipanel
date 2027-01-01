# Contracts, channels and documents

What's written next to a model: the contracts of its interfaces, the channels that messages go through, and pages about more than one thing. Each is a
record of its own with a page in the list at the side, and all of them name objects, diagrams, decisions and each other.

- [Contracts](#contracts), and [what breaks others](#what-breaks-others)
- [Channels](#channels), and [those the model has already](#channels-that-the-model-has-already)
- [Documents](#documents), [files](#files), [names in a text](#names-in-a-text) and [a folder of Markdown](#a-folder-of-markdown)
- [In shared landscapes](#in-shared-landscapes), [in links](#in-links) and [in everything else](#in-everything-else)
- [For other programs](#for-other-programs), [limits](#limits) and [how it's built](#how-its-built)

*Online store, to explore* in the examples has some of each.

## Contracts

![A contract](screenshots/730-a-contract.png)

A contract has a name, a kind, a version, a few words, the addresses of its servers, who offers it and who uses it, and the text itself. Several can
offer the same one, and several can use it, whatever level they're of.

| Kind | Is read from |
|---|---|
| OpenAPI | OpenAPI 3.0 and 3.1, and Swagger 2 as far as it says the same, in JSON or YAML: by tag, with parameters, bodies, answers and schemas |
| gRPC | Files of Protocol Buffers: services with their methods, messages, enums, and what's in what |
| GraphQL | The language for schemas: queries, mutations, subscriptions and all types |
| AsyncAPI | AsyncAPI 2 and 3 in JSON or YAML: channels with who sends and who receives, and messages |
| MCP | The answer to `tools/list`, `{ "tools": [...] }`: each tool with what it takes and gives |

- **From a file…** takes in a file, says which kind it is by what's in it, and names it as it names itself. **New contract** begins with nothing. Files
  can be dropped on the page
- **Contents** has everything in groups at the left, with a search, and one thing at the right. Click a type to see what's in it, and **Back** to go
  back. **Text** is the text as it is
- **It's all read here.** Nothing is fetched and nothing is run. An address is opened in your browser if you click it, and never by itself. What a
  contract takes in from other files or addresses (`$ref`, `import`) isn't followed, and is named as it's written there
- If a text can't be read, it's shown as it's written, with the reason and the line if that's known
- At the side of an object are the contracts that it offers and those it uses, the channels it has a part in, and documents about it. **Write about it**
  begins a new one of each

![At the side of an object](screenshots/746-at-the-side-of-an-object.png)

![Services of gRPC](screenshots/732-a-contract-of-services.png)

![With the reason why it can't be read](screenshots/735-a-contract-that-cant-be-read.png)

**Read it again** looks at the file that it came from. That's only done when you click it. A file in the folder of the project, or one that you chose
since the app was started, is read right away. For any other the app asks where it is, so that a project from somebody else can't have a file of
yours read. What comes of it is shown as what would change, and **Take it over** puts it in.

The tools of an MCP server that's running aren't asked for by the app. Save the answer to `tools/list` and take in that.

### What breaks others

**What changed** compares a contract with how it was in a [version](history.md) of the project, with how things are now if a proposal is shown, or with a
file that would take its place.

![What breaks others](screenshots/733-what-breaks-others.png)

These are fixed rules, without AI. What somebody who uses the contract **sends** (parameters, bodies, arguments, what they publish) and what they **get**
(answers, results, what they receive) aren't the same thing: what's missing hurts at one end, and what's new and needed at the other.

| What's different | In what's sent | In what comes back |
|---|---|---|
| An operation, a channel's message or a tool is gone | Breaks others | |
| Something new that has to be sent | Breaks others | |
| Something new that can be left out | Does no harm | Does no harm |
| A field is gone | Worth a look. Breaks others in GraphQL, where it's refused | Breaks others |
| Another type | Breaks others, unless the new one takes all of the old one, such as a number in place of an integer | Breaks others, unless all of the new one is in the old one |
| It has to be there now | Breaks others, unless there's a value for whoever leaves it out | Does no harm |
| It can be left out now | Does no harm | Breaks others |
| Only one of some values now, or fewer of them | Breaks others | Does no harm |
| More values, or any value | Does no harm | Worth a look: not everybody may know what to do with those |
| Other limits, such as a longer text | Worth a look | Worth a look |
| Another value if nothing is said | Worth a look | Does no harm |
| An answer or a message is gone | | Breaks others. For an answer of OpenAPI only if it says that all went well |
| A new answer that says that all went well | | Worth a look |
| It's on its way out now | Worth a look | Worth a look |
| An address of a server is gone | Worth a look | |

- A type that's used both ways has the weightier of the two. One that's used nowhere does no harm
- **OpenAPI**: `/orders/{id}` and `/orders/{number}` are the same address. Types that have another name, or none any more, and are the same otherwise
  are the same. If a body or an answer can't be written in a way any more, such as `application/json`, that breaks others
- **gRPC** goes by numbers, as that's what is sent. Another name for the same number is worth a look, as it changes code and JSON. Another number breaks
  others. Types that are the same on the wire, such as `int32` and `int64`, are worth a look. So is a number that was taken out without being reserved.
  Another package breaks others, as methods are called by its name too
- **GraphQL**: names of types are a part of it, so another name is another type. What a field takes is sent, wherever the type with that field comes out
- Other descriptions aren't listed. How many there are is said below
- What isn't seen: what a server does, who may call it (`security`), rules that are only in a description, `not` and conditions in JSON Schema, and how others really use it

## Channels

![A channel](screenshots/736-a-channel.png)

A channel is a topic, a queue or a stream with those that put messages in and those that take them out: several at each end. A connection only has two.
It also has a broker (Kafka, NATS, RabbitMQ, SQS, Redis, Pulsar or something else), what the broker calls it, a few words, the format of its messages
with their schema, and the topic or queue that **stands for it on diagrams**, if there's one.

- The table can be narrowed down by broker, and to those that nobody puts anything into or takes anything out of
- The picture at the side shows up to seven at each end. Click one to go there. The lists below have all of them
- A schema can be JSON Schema, Avro, Protobuf or words. The first three are shown as fields, and as text if they can't be read
- Channels change nothing on a diagram, and connections change nothing in a channel. Who has a part in it is said in the channel

The [findings](insights.md#findings) say which channels nobody takes anything out of, and into which nobody puts anything. One without anybody at either
end counts for both.

![A finding about a channel](screenshots/739-nobody-takes-it-out.png)

### Channels that the model has already

**From the model…** looks for channels in what's there. Nothing is made before you've seen it and ticked what you want.

![Channels of the model](screenshots/738-channels-of-the-model.png)

- Each store that's a **topic** or a **queue** is one, unless it's removed
- What *publishes to*, *sends to* or *writes to* it puts messages in. What *consumes*, *receives* or *reads from* it takes them out. Without a kind the
  arrow decides: what goes to the store puts in, and what leads away from it takes out
- A connection that goes **through** the store has somebody at both ends
- The broker is guessed by technologies, and then by the name of the store and of what it's in
- One that has a channel already only gets those that it doesn't have yet. Nobody is ever taken out

## Documents

![A document](screenshots/740-a-document.png)

A document has a title, a text in Markdown, tags, and links to as many objects, diagrams and decisions as it's about. Objects and decisions list it
at their side. A diagram has it behind the page in its bar at the top, below its own words.

**Write…** opens a window with the text next to how it looks. What's typed is kept as you go, and is one step to undo.

![Writing](screenshots/744-writing-a-document.png)

![What's about a diagram](screenshots/749-what-is-about-a-diagram.png)

Texts are shown as text. HTML in them is shown as it's typed, and never does anything.

### Files

Drop a file on a document, paste a picture, or use **Attach a file…**. While you write, it goes to where the cursor is. Pictures (PNG, JPEG, GIF, WebP and
BMP) are shown in the text. Any other file is a line with its name and size and a button to save it, SVG and HTML included.

They're in the project file, as images on diagrams are. A file that isn't attached anywhere any more goes when the project is saved, unless a version or
a proposal still has it.

### Names in a text

Type `#` and a few letters of a name in a description, a document or a decision, and choose with the arrow keys and Enter, or with the mouse. Escape makes
it a plain word.

![Choosing a name](screenshots/743-choosing-a-name.png)

- It can be an object, a diagram, a decision, a document, a contract or a channel
- It's shown with the name that it has **now**, and leads there. If it's gone, its last name is shown struck out with *(gone)*. If that comes back, for
  example by undoing, so does the link

  ![Gone](screenshots/745-a-name-that-is-gone.png)

- What's named says so at its own end, below **Mentioned in**
- In the text it's `[Shop](record:object/x4f)`, a link like any other. An attached file is `[Prices](attachment:x5a)`, with `!` in front for a picture

![Mentioned in](screenshots/742-mentioned-in.png)

![A decision that's named](screenshots/748-a-decision-that-is-named.png)

### A folder of Markdown

**From Markdown… → All of a folder…** takes in documents and decisions that are files already. You choose the folder, and see what would come of each
file before anything happens. **The files are only ever read.**

![Pages of a folder](screenshots/747-pages-of-a-folder.png)

- A file is a **decision** if it's called like one (`0007-…`, or in a folder `adr` or `decisions`) and has the parts of one. Its number, status and date
  come along, and *Context*, *Decision* and *Consequences* go where they belong. You can change what each is taken as
- The title is the first heading, or `title` at the top. Tags at the top are set if there are tags by these names
- Links between the files that you take over become names that follow. Pictures of the folder are attached. Other links into the folder become plain
  words, as the paths mean nothing in here
- What has the same name as something that's there already isn't ticked, so that you can do it again later for what's new
- Links to files outside of the folder are left alone: symbolic links aren't followed, and `../` leads nowhere

In the browser version you choose files, as a page can't look into a folder.

## In shared landscapes

Whoever may change a landscape may change all three, and whoever may look at it sees them. They're merged field by field in proposals, and what's attached
is merged file by file. Undo is one's own.

**Attached files are kept on the server** in the same table as images: in SQLite or [PostgreSQL](postgres.md), [encrypted](encryption.md) if all is, in
every [backup](operating.md), and gone with the landscape. When a landscape is moved between the two or copied, they come along.

- They're only given to those who may see the landscape, and only if something in it has them
- They're always sent to be **saved**: with `Content-Disposition: attachment`, `nosniff`, and a policy that lets nothing run. PNG, JPEG, GIF, WebP, BMP, PDF
  and plain text have their own type, and everything else is `application/octet-stream`, SVG and HTML included. What a file says of itself counts for
  nothing
- A landscape that's copied to another organization has its contracts without the path of the file, and without addresses of this server and of people

**An app of before this** can't read these records. As long as a landscape has none, it goes on as before. Once there's one, the server doesn't send it
what it can't read, and tells it why: *There are contracts, channels or documents in this landscape, which this version of the app doesn't know*. It
doesn't ask again and again, and what was done in it and not sent yet stays there. It works again once these are gone.

![A document that two people write](screenshots/753-a-document-that-is-shared.png)

## In links

A [link](links.md) can have what's written as well. When you make one, **Also the documents, contracts and channels that are about it** is ticked if there are
any. Files are another box, which isn't. Links from before, and those that a program makes without saying so, have none of it.

![What a link has](screenshots/754-what-a-link-has.png)

![In a browser, without an account](screenshots/750-in-a-link.png)

![A contract in a link](screenshots/751-a-contract-in-a-link.png)

- A contract or a channel is in it if one of those at its ends is told of as a whole. A document is if it's about such an object, or about a diagram of the
  link. All others aren't there, and nothing says that they are
- Of those at the other ends, only what the link shows is named
- In every text, also in descriptions, a name of something that the link doesn't show is *something that isn't shown*. Without the box for files, a file
  is only the words that lead to it
- What's in a contract is only sent when somebody opens it. Files come to be saved. Pictures are made anew first, without what a camera wrote into them
- Tags, linked decisions, addresses of pages and paths of files are never in it

## In everything else

| Where | What |
|---|---|
| Search | All three by name. Contracts by kind and version, and channels by topic |
| Reports | What's about the part that the report is of: contracts with their operations, channels with both ends, and documents with their text |
| CSV | Contracts and channels as tables, below **Export** |
| [Exchange format](exchange.md) | Version 3 has all of them. Attached files stay here, and so do links to decisions. A file that needs none of this is still version 1 or 2 |
| Copies of a landscape | All of it, with names in texts that lead to the copies |
| Versions, proposals and history | Like all other records. A version keeps the files it had |
| AI | The tools for models know all three. Nothing of them is sent anywhere by itself |

A project without any of these is written as before, byte for byte. With one, its file says schema 3, and older apps say that they can't open it.

## For other programs

In the [API](api-model.md) below `/landscapes/{landscape}`:

| | |
|---|---|
| `contracts`, `contracts/{contract}` | Lists without texts, narrowed down by `type`, `object` and `text`. Gives, adds, changes and deletes one |
| `contracts/{contract}/contents` | What's in it, as JSON that's the same for all kinds, or why it can't be read |
| `contracts/{contract}/compare` | What differs from a `version`, or from another `text`, with what breaks others. It changes nothing, so a key that only reads may ask |
| `channels`, `channels/{channel}` | The same for channels, narrowed down by `broker`, `object` and `text` |
| `documents`, `documents/{document}` | The same for documents, narrowed down by `tag`, `object`, `diagram` and `text` |
| `documents/{document}/attachments` | Adds a file, with its `name` in the query. `/{attachment}` gives it or takes it off |

A build can stop if a change would break others: send the new text to `compare`, and look at `breaks`.

[Tools for AI apps](agents.md) are `list_records`, `search_model`, `get_record`, `change_model` and `delete_from_model` as for everything else, and
`compare_contract`.

## Limits

| | Most |
|---|---|
| Text of a contract, schema of a channel | 1 MB. Up to 200,000 characters can be typed in the app |
| Operations, fields | 5,000 and 60,000 of one contract. What's more is said, and can be seen in the text |
| Texts that are kept of one contract, with one that's referred to counted each time | 16 MB |
| Schemas in each other | 12 deep. A ring is cut where it closes, and says so |
| Differences | 2,000 |
| Text of a document | 256 kB |
| A file | 10 MB |
| All attached files of a landscape | 50 MB, as the documents say how large they are. A server doesn't count again, as with images: who may change a landscape is trusted with that |
| A folder of Markdown | 500 pages, 8 folders deep, and 20,000 files looked at |

## How it's built

- `src/architecture/written.rs` has the records, `contracts/` reads each kind into one outline and compares two of these, `channels.rs` finds channels,
  `mentions.rs` has names in texts, and `documents.rs` has files and folders. They know nothing of windows, and are tested by themselves in
  `tests/architecture_contracts.rs` and `tests/architecture_written.rs`
- JSON and YAML become the same nodes, with a count of how many there may be, so that aliases which stand for each other a million times end. Protocol
  Buffers and GraphQL are read by parsers of our own, which only know what's shown. Every schema that's followed costs a step out of 500,000
- References from these records are taken out when something is deleted, like all others. Names in texts stay, so that a text is never changed behind
  anybody's back
- An outline is read once for each text, and a comparison once for each pair

How long it takes, in a build without optimizations and on a machine that was busy with other things. A release is several times faster, but that wasn't
measured. `cargo test --test architecture_written_ui -- --ignored --nocapture` measures it again.

| | |
|---|---|
| A contract of 794 kB with 2,000 operations and 2,000 types is read | 363 ms, once |
| It's compared with another text, both of which are read for that | 632 ms, once |
| Names in the texts of 1,000 documents are looked up, for **Mentioned in** | 81 ms after each change |
| A frame of the page with that contract and 1,000 others | 18 ms |
| A frame of 1,000 channels, and of 1,000 documents | 13 ms and 12 ms |
