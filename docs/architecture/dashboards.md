# Dashboards

A page with tiles: numbers of the landscape, how they were over time, lists, whether something is fine, notes, and what other programs say. Each landscape can have several.

![At a glance](screenshots/910-at-a-glance.png)
![The same in the dark](screenshots/910-at-a-glance-dark.png)
![How releases go](screenshots/911-how-releases-go.png)

- [Tiles](#tiles), [arranging them](#arranging-them), [the landscape's own numbers](#the-landscapes-own-numbers), [over time](#over-time)
- [Tiles from outside](#tiles-from-outside), [in links](#in-links), [who may do what](#who-may-do-what), [limits](#limits), [how it's kept](#how-its-kept), [what was tried](#what-was-tried)

## Tiles

**Make one of what there is** begins with what the landscape has already. **Add a tile…** asks what it tells about and how it's shown:

| | |
|---|---|
| A number | with what it's of, or since when it's known. A click leads to the page that it's from |
| How it was over time | a line. Pointing at it says what it was then. **As a table** has all of it as text |
| A list | the things behind a number, the worst first. A click leads to one |
| Whether it's fine | *Fine*, *Worth a look* or *Bad*, with a sign for each, by two limits. If the second is lower than the first, less is worse. Without limits, findings, broken rules, tasks and what runs otherwise are fine as long as there are none |

![As a table](screenshots/912-as-a-table.png)

A **note** is Markdown, and can name objects as elsewhere.

![A new tile](screenshots/915-a-new-tile.png)

## Arranging them

With **Arrange** on, a tile is dragged by its middle and sized by its corner. The others make room, and go up where there's room above them. With the keyboard: `Tab` goes to a tile, the arrow keys move it, with `Shift` they change its
size, `Enter` changes what it is, and `Delete` takes it away. Each of these is one step to undo in a file. In a narrow window tiles are below each other in the same order.

![Arranging](screenshots/913-arranging.png)
![In a narrow window](screenshots/914-in-a-narrow-window.png)

## The landscape's own numbers

| | What's counted |
|---|---|
| Objects | Actors, systems, apps, stores, components and code that aren't removed. Nodes and instances aren't counted. The list has them by kind |
| Connections | Those between such objects. The list has what's connected most |
| Findings | [What stands out](insights.md), without what was left as it is |
| Broken rules | How often a [rule](code.md#rules) about the model is broken. Those about code need a folder, and aren't looked at here |
| In the code | How much of the model was found [in the code](code.md#the-model-against-the-code) when that was looked at last |
| How often, From commit to live, Failed or taken back, Until it's right again | [The four numbers](releases-and-reviews.md#the-four-numbers) for an environment, over 4, 13, 26 or 52 weeks |
| Open tasks | [Those of a shared landscape](releases-and-reviews.md#tasks). A list has those that are due first |
| Runs otherwise than in the model | What's different, only running, or only in the model, in [what runs](what-runs.md) |
| Ready of what runs | How many are ready of those that there are to be, in percent, rounded down. More than there are to be of one thing don't make up for what's missing of another |

The first four can be for one domain. The others that have to do with an environment are for the one that people use, if none is chosen. **Where there's no number it says why**, and never nought in its place.

## Over time

| | Where the line comes from |
|---|---|
| The four numbers, In the code | From the releases, and from the days that are in the model. The same in a file and on a server |
| All others, on a server | The server notes each number that a dashboard has once a day, for 750 days, by the days of UTC. It begins when the tile is added. Those of other programs go with their tile |
| Objects, connections, findings and broken rules in a file | From the versions that were kept: the last 200, or the last 30 for what's found and for rules. The others have no past in a file |

## Tiles from outside

**Prometheus**: an address and a query. As a number it has to give one series, such as with `sum(…)`. As a line it's asked for the time that you choose, in about 120 steps. As a list it can be several series, with their labels.
**Any address that answers with JSON**: with a path to what's meant, such as `data.items[0].count`, `items[*].name` for each of a list, or `["a.b"]` for a name with a dot. A line comes of pairs of a time and a number, or of a single number
that's noted each day.

![From outside](screenshots/918-from-outside.png)
![A tile from Prometheus](screenshots/916-a-tile-from-prometheus.png)

**On a computer nobody is asked by opening a dashboard.** **Ask other programs…** lists the addresses, and **Ask them** asks each once. What they say is only shown, and isn't in the file. Each can have a token, which is kept encrypted on this computer and isn't in the
file either. It's only sent to the server that it was given for.

![Who's asked](screenshots/917-who-is-asked.png)

**On a server, the server asks**: every 5 minutes while somebody looked within a day, and twice a day if nobody did.

- Only an admin adds such a tile or changes what it asks, as the server could reach what others can't. Editors can move it, and everybody who sees the landscape sees its address and what it says. So nothing that's secret belongs in the address
- The address has to be on the internet, as for [webhooks](api-events.md#where-it-can-be-sent). For one of your own network whoever runs the server names it in `EXCALIPANEL_ASKS_INSIDE`, such as `http://prometheus:9090`
- Nothing that an answer leads to is followed. A token is encrypted, never shown again, and gone once the tile asks another server
- What's wrong is said in the tile: the address, the token, the query, or the path

In a browser without a server, a page can't ask others.

## In links

**Show it in links for others**, in the menu of a dashboard, has [links](links.md) to a landscape, a domain or an object show it too. They only get numbers of what's in the link, worked out from nothing else: objects, connections, findings, and notes. Releases, tasks, rules,
the code, what runs and **everything from outside is left out**, without saying so. The past of a number is only there for a link to the whole landscape. Links to a version, a proposal, a diagram or a flow have none.

![In a link](screenshots/920-in-a-link.png)
![The same in the dark](screenshots/920-in-a-link-dark.png)

## Who may do what

| | Looks | Edits | Admin | Guest by link | Key that reads | that writes | that's for admins |
|---|---|---|---|---|---|---|---|
| See them | yes | yes | yes | those that are ticked | yes | yes | yes |
| Add, arrange, change, delete | no | yes | yes | no | no | yes | yes |
| Have the server ask other programs | no | no | yes | no | no | no | no |
| Ask again now | no | yes | yes | no | no | no | no |

If two people change the same dashboard, the second one is told and sees what the first one did. Over the [API](api.md) `GET …/dashboards/{dashboard}/values` has what each tile shows.

## Limits

| | |
|---|---|
| Dashboards of a landscape, tiles on one | 30, 40 |
| Tiles of a landscape that ask others on a server | 50, 4 of them at once, and 8 of an organization |
| An answer | 1 MB, 15 seconds, 750 points, 50 lines |
| A note, a query | 10,000 letters, 4000 |

## How it's kept

In a file beside the model, as `dashboards`, and on a server in a table. Versions and proposals don't have them. A file with one is of [schema 3](contract.md#versions-of-the-format), and one without stays as it was. A tile that a newer app made is kept as it is, and says so. If a file has tiles that lie over each other, outside of the grid, or more of them than there can be, as many as there can be are shown in order, and it's only
written like that once somebody changes the dashboard. Publishing a
file takes them along. Tiles that ask others only come along if an admin publishes it, and never with their tokens.

## What was tried

- `cargo test -p excalipanel-service --test world -- --ignored a_real_prometheus_is_asked` with the image `prom/prometheus` of 2027-01-01: a number, a line, a list, a query with a mistake, one without an answer, and one with 64 series
- With 10,000 objects and 5000 things that run, in a build for tests on a busy computer: 1.4 s until all numbers are there, and 3 ms for each frame after that, as they're only worked out again after a change
- Everything else with servers of the tests' own. Grafana, Thanos, Mimir and hosted ones weren't tried. They answer the same questions, and some want more than a token
