# Links

A link shows a landscape, or a part of it, to people who have no account and no app. It opens in any browser. It's only for
[landscapes on a server](sharing.md): files of your own never have one.

![What somebody with a link sees](screenshots/300-a-link.png)

**Whoever has the address sees what the link shows.** It can be passed on, and nobody is told that it was. So give it to those it's for,
and use a password or an end where that's not enough.

Links to [boards](boards.md#links) are made on the page of the board, and work the same way.

## What a link is for

| | Shows | Doesn't show |
|---|---|---|
| Landscape | All domains, objects, connections, diagrams and flows | |
| Domain | What's in it, and the diagrams of all that | Other domains |
| Object | It, what's in it, and the diagrams that look into these | What it's in, by name or otherwise |
| Diagram | The diagram, what's on it, and its flows | Everything else, also a connection that was left off it |
| Flow | The flow, its diagram, and what's on that | Other flows |

- `inside` widens a link to a diagram by what's inside of the things on it, and one to a flow by the flows that it leads to. It's never on
  by itself
- [Contracts, channels and documents](contracts-and-documents.md#in-links) that are about what it shows are in it if that's ticked, and files of these documents
  only if that's ticked too. Links from before have neither
- [Dashboards](dashboards.md#in-links) that are ticked for links, with numbers of what the link shows and nothing else. Links from before have them as well, as it's ticked at the dashboard
- On the diagrams of a domain or an object there can be **things from elsewhere**. Of these there's only what the diagram says itself: name,
  type, caption, status, technologies, tags and teams. There's no description, no links, and no way into them
- Where a line stands for a connection further inside, the diagram names its two ends, and what it goes through. So does the link
- It shows **how things are now**, and follows each change within a second or so. Or it's for one **version**, which stays as it is, or for one
  **proposal**. Both say so at the top

### Never in it

Comments, who's there now, names and addresses of people, who changed what and when, the history, decisions, other versions and proposals,
notes of a version, ids of other programs, names that AI apps gave to things, where things are in the code, rules, settings, and fields that this version doesn't know.

- **Links and addresses in texts**: only those to web pages. Paths of files, mail addresses, and links with a key or a password are taken out,
  also out of names, captions and what's drawn. That goes by how things are written, as for an [export](exchange.md#leaving-out-whats-private). It can't
  know that a name is a secret, or that a page is only for your own network. **Read what you give away**
- **Images** have no notes in them, such as where a photo was taken. If one is cropped, or sticks out of a frame, only the
  part that's seen is sent. Large photos are made smaller, to what can be seen of them. Vector images are
  sent as dots, as there can be anything in them
- **What's drawn but can't be seen**, because it was deleted, is fully clear, or is outside of its frame, isn't sent. What lies behind something else is, as in any
  picture, and so is all of a text that a frame only cuts through
- **Ids**: a link has names of its own for all things. They're of no use with another link, and tell nothing

### When what it's for is gone

A link never shows something else instead, and least of all how things are now.

| | The link says |
|---|---|
| The version was deleted | That it was deleted |
| The proposal was merged, put aside or deleted | That it was one of these. Taken up again, it works again |
| The diagram, object, domain or flow was deleted | That it was deleted. If that's undone, it works again |
| It's past its end | That it was only for some time |
| It was revoked, never was there, links are turned off, or the landscape was deleted | That it doesn't work. Which of these it is isn't told |

## Only for people who sign in

An organization can have everybody who uses a link say who they are, with its [single sign-on](single-sign-on.md). **Whoever has a link has to sign in too** is in the settings, for its admins.

![A link that asks who one is](screenshots/441-a-link-asks.png)

- It goes for **all links**, also for those that are out already and those that people have open. Whoever looked without it sees nothing more, from that moment
- People with an address at one of the organization's own domains can use links then, and those at other domains that are named there, such as those of a partner. The identity provider has to know them too, as
  guests for example. Everybody else is refused
- They're guests: they get no account, are in no list of people, and see what this one link shows and nothing else. For another link they sign in again, which most providers do without asking
- It counts for eight hours, or for as long as the provider says. If a domain is taken out, its people are out at once
- A link with a password still needs that too
- Who looked at what is in the [audit log](audit-log.md)
- In a page of somebody else there's only a button that opens the link in a tab, as nobody can sign in inside of another page

## Making and revoking them

In the app: **Links for others…** in the menu next to the name of a shared landscape.

![A new link](screenshots/388-new-link.png)

- An admin first has to turn links on for the organization (`links`). They're off to begin with. With `editorsShare`, editors make them
  too, for landscapes that they can change. Viewers never do
- **Opens where I am now** is on at first: the link begins with your diagram, the place and size, what's selected, the filters, and the step of a flow that's told. If it doesn't show some of
  that, it's made without. Filters by kind are left out, as links have none of these
- The address is shown **once**, when the link is made. The server only keeps what it needs to recognise it, so nobody can look it up later. If it's
  lost, or got to the wrong people, **give the link a new address**: the old one stops working
- **Revoking** a link closes it at once, also where it's open. So does turning off links for the organization, for all of them. Turned on again,
  those that weren't revoked work as before
- Links stay when whoever made them leaves the organization. The list says who it was

What somebody saw, copied or photographed before is theirs. No server can take that back.

### Passwords

![A link with a password](screenshots/317-a-password.png)

- Before the password nothing is told, not even what it's called
- After it, a browser tab can look for 8 hours. A new password, a new address, or revoking ends that at once, everywhere
- After 5 wrong tries, that address has to wait for a quarter of an hour. For one link there can be 60 wrong ones in that time from everywhere
  together. So somebody who has the link can keep others out for that long, but not find out the password
- It's kept as a hash (Argon2id). It's sent in the body of a request, and is in no address and no log. A session is kept the same way as those of people

The server has to know where a request comes from. It takes the last entry of `X-Forwarded-For`, which the proxy before it adds. Caddy does that by
itself, nginx needs `proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;`. Without it, everybody counts as one address.

**The address is a secret too**, and the logs of a proxy usually have it. Keep these logs to yourself, or leave out the paths that begin with `/view/` and
`/embed/`.

## Looking at it

| | |
|---|---|
| Drag, wheel | Move it |
| `Ctrl` and wheel, two fingers, `+`, `-`, `0` | Zoom, and all of it |
| Click, `Enter` | What's written about it, with [what goes through it](motion.md#what-goes-through-something) lit up |
| Double click, or the arrow in the corner | Go into it |
| `/` | Search what the link shows |
| `Left`, `Right`, `Escape` | Tell a flow, and stop |

The address in the browser always has what's in view behind the `#`: the diagram, what's in the middle and how large, what's selected, the filters,
and the step of a flow. Copy it to show somebody the same. That part never gets to the server.

The light runs along what goes through it, unless your computer is set to show fewer animations. **All the way** and **What’s next to it** at the side say how far.

## In other pages

![A flow in a page of documentation](screenshots/319-a-flow-in-a-page.png)

**Share** in the viewer has the code for it, in four sizes. It looks like this:

    <iframe src="https://diagrams.example.com/embed/…#d=…" title="Place an order" width="100%" height="480" style="border: 0"
      loading="lazy" referrerpolicy="no-referrer" sandbox="allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox"></iframe>

- At first there's **only a picture**. The rest is loaded once somebody clicks on it
- **No page can have a link in a frame until it's allowed** for that link (`hosts`), such as `https://wiki.example.com` or
  `https://*.example.com`. The browser refuses all others. If a frame is within another frame, the pages around both have to be in the list
- **A password** can be entered in the frame. No cookie is used, as browsers block these there. What's given for the password stays in the page, so another
  page asks again. **Open in a tab** is always there
- Zooming takes `Ctrl` and the wheel, as the wheel alone scrolls the page around it

### What other programs do with it

**None of these was tried.** What's here is from what they're known to do. Try it with yours before you count on it.

| | |
|---|---|
| Confluence Cloud | Its iframe macro takes an address, not code. The pages are at `https://<name>.atlassian.net`, but some macros put a frame of another address around it, which then has to be allowed too. An admin can restrict which pages may be shown |
| Notion | `/embed` takes the address. Notion may show frames by way of another service, and then it isn't clear which address has to be allowed. If it stays empty, use a plain link |
| Miro | Takes an address or code for some services that it knows. Others may only become a card that leads there |
| SharePoint | The Embed part takes code. An admin has to allow the address of your server under *HTML Field Security*, and `https://<name>.sharepoint.com` has to be allowed for the link |

If one of them shows nothing, open the tools of the browser: a line about `frame-ancestors` names the address that's missing.

### In documentation of events

[An example](../../service/examples/eventcatalog) puts a flow into a page of EventCatalog. Its README tells what was tried.

## For programs

Programs with a key [have an API of their own](api-people.md#links). This is what the app uses.

All of these are for whoever may share the landscape, with a session as in the other requests. Others get `403`, or `404` if the landscape isn't
for them.

| Request | |
|---|---|
| `GET /api/landscapes/{l}/links` | `{ "on": true, "links": [link] }`. `on` is whether the organization has links turned on |
| `POST /api/landscapes/{l}/links` | Makes one. `201` with `{ "link": link, "address": "…", "embed": "<iframe …>" }`. **Only now** is there an address |
| `PATCH /api/landscapes/{l}/links/{id}` | Changes `name`, `inside`, `written`, `files`, `password`, `hosts`, `ends`. What's left out stays. `null` takes away a password or an end. Gives the link |
| `POST /api/landscapes/{l}/links/{id}/rotate` | A new address. The same answer as for making one |
| `POST /api/landscapes/{l}/links/{id}/view` | `{ "fragment": "d=…" }` for a view, to be put behind the `#` of an address that somebody has |
| `DELETE /api/landscapes/{l}/links/{id}` | Revokes it. `204` |
| `DELETE /api/landscapes/{l}/links` | Revokes all of the landscape. `204` |

To make one:

```json
{
  "name": "For the auditors",
  "what": { "kind": "diagram", "id": "<id>" },
  "inside": false,
  "written": false,
  "files": false,
  "source": { "kind": "version", "id": "<id>" },
  "password": "at least 8 signs",
  "hosts": ["https://wiki.example.com"],
  "ends": 1798804800000,
  "view": {
    "diagram": "<id>", "select": "<id>", "flow": "<id>", "step": "<id>", "camera": [420, 300, 1.25],
    "focus": [{ "about": "tag", "value": "<id>" }], "hide": [{ "about": "status", "value": "future" }], "dark": false
  }
}
```

Only `what` is needed. `kind` is `landscape` (without an id), `domain`, `object`, `diagram` or `flow`. `source` is `live` if nothing is said, or a `version`
or a `draft`. `about` is `tag`, `technology`, `team` or `status`. The ids are those of the landscape; the answer has them as the link calls them. Something
that the link doesn't show can't be in its view. Fields that aren't known are refused.

A link in an answer:

```json
{
  "id": "…", "name": "For the auditors", "what": { "kind": "diagram", "id": "…" }, "whatName": "Business", "inside": false, "written": false, "files": false,
  "source": { "kind": "version", "id": "…" }, "sourceName": "Q4", "password": true, "hosts": [], "ends": null, "created": 1798718400000,
  "madeBy": "Ann", "state": "works"
}
```

`state` is `works`, `off`, `ended`, or `gone` if what it's for isn't there. Those who have the landscape open get the event `links`, with nothing in
it, when any link of it was made, changed or revoked.

### What a browser asks for

| Request | |
|---|---|
| `GET /view/{token}`, `/embed/{token}` | The page, which is the same for every link. Its `frame-ancestors` are the `hosts` |
| `GET /view/{token}/about` | The title, the label, and what comes first |
| `GET /view/{token}/model` | All that's shown, but for pictures |
| `GET /view/{token}/diagrams/{id}` | A diagram as SVG, `?dark` for the dark. Images are in it |
| `GET /view/{token}/events` | `ready` and `changed`, each with a `print` that differs if anything shown does, and `closed` |
| `POST /view/{token}/password` | `{ "password": "…" }` gives `{ "session": "…" }`, for the header `X-Excalipanel-Link` of the others |

Nothing of this is kept by browsers or proxies (`no-store`), and search engines are told to stay away. It doesn't matter whether somebody is signed in: that's never
looked at here.

## How it's built

- `service/src/shown.rs` has the only place that decides what a link may have, `allowed`. From that a **new model** is made, field by field. The
  texts and the pictures are both made of this one, so what isn't in it can't get out. A field that's added to the model later isn't shown until
  somebody puts it in there, and a test fails until they've listed it
- `service/src/links.rs` has `reach`. Each request goes through it, each time: is there such a link, are links on, has it ended, was the password given, is the version
  still there. Only then there's something to take an answer from
- `service/src/viewer.rs` has the addresses. Diagrams are drawn by the app's own code, so they look the same
- `service/web/viewer` is plain HTML, CSS and JavaScript, without a build step, and with nothing from elsewhere. Texts only ever become text. The page may only run its own
  files. `play.js` and `filters.js` are written anew from `Player` and `Overlay`, and tests compare them on random flows and filters
