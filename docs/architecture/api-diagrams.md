# Diagrams and flows for other programs

How to change what's on a diagram, and the steps of a flow, with the [API](api.md). All of this works on proposals with `?draft=<id>`, and can
be looked at in versions with `?version=<id>`. The examples leave out the beginning of the addresses, `/api/v1/landscapes/<landscape>`.

## Lists

`GET /diagrams` says what there is, without what's on it: how many objects, connections and drawn elements each has, and how many flows. It can be
searched by `text`, `scope`, `domain`, `level`, `group` and by an `object` that's on it. `scope` can be a domain or an object. With
`grouped=true`, those of the same scope and group come together, in the order that the app has them in.

A new one gets its `level` from its `scope`. With the landscape as its scope it's a landscape diagram. Say `"level": "deployment"` with an
`environment` for what runs there, and `code` if it's right in an app. `"fill": true` puts all on it that belongs there, and `POST /diagrams/<id>/fill` does that for one that's there.
`GET /diagrams/<id>/mermaid` gives it as a C4 diagram for Mermaid.

Groups are at `/diagram-groups`. If one is deleted, its diagrams stay.

## What's on a diagram

`GET /diagrams/<id>/content` gives it: `placements` are the objects, `edges` the connections that are drawn, and `drawing` and `under` what's
drawn by hand over and behind them. `PATCH` changes it piece by piece, each by its id. All that isn't said stays, and `null` takes something off.

```json
{
  "placements": {
    "p-shop": { "x": 480 },
    "p-bank": null,
    "my-own-id": { "object": "<object>", "x": 60, "y": 400 }
  },
  "place": ["<object>", "<object>"],
  "edges": { "e-pays": { "route": "straight" } },
  "drawing": { "note": { "type": "text", "text": "Until March", "x": 60, "y": 20 } }
}
```

- **Without a place** an object goes where there's room, as in the app: in layers, as the connections lead, below what's there. That's for all in
  `place`, and for new `placements` without `x` and `y`. What's on it already stays where it is
- **Lines** are drawn for the connections of what's new. `"lines": false` leaves them out. A new one in `edges` only needs its `connection`: its ends
  are found, also if they're inside of something that's shown
- **Drawn elements** are those of Excalidraw. It's enough to say what changes. A new one needs a `type`, and a text gets the size it's drawn with. One
  that's said in `under` goes behind the objects. An image has to be in the landscape already, which for now only the app can do
- **Frames** of groups and of opened objects fit what's in them afterwards, as in the app
- What the app would refuse is refused here: `wrong.field` says what it was, such as `placements.my-own-id.object`

### If others work on it too

Send the `Revision` you saw as `Expected-Revision`. Two can change the same diagram as long as it isn't the same thing:

| You change | Somebody changed since | |
|---|---|---|
| `x` of an object | `y` of it, or another object | Both stay |
| A drawn element | Another one | Both stay |
| `x` of an object | `x` of it | `both`, with `placements.<id>.x`. Nothing of yours is done |
| A drawn element | The same one, whatever of it | `both`, with `drawing.<id>` |
| Anything of an object | It was taken off | `both` |
| An object, which you take off | A line to it was drawn, or the other way around | `both`, with `edges.<id>` |

If any part of it can't be done, nothing is. Objects that are laid out are laid out by what you saw, so they can end up on something that was added
meanwhile.

## Flows

A flow has its `steps`, and those of kind `alternate` and `parallel` have `paths` with steps of their own, up to 16 deep. You can send all of them at
once. Ids that are missing are made. A `message` that only says its `connection` goes as the connection does, or against it with `response`.

Single steps have addresses of their own, wherever they are in the flow. Each answer is the whole flow.

| | |
|---|---|
| `POST /flows/<flow>/steps` | Adds one: `{ "step": { "kind": "information", "title": "…" }, "at": { "path": "<path>" } }` |
| `PATCH /flows/<flow>/steps/<step>` | Changes some fields. Another `kind` keeps only the title and the detail |
| `POST /flows/<flow>/steps/<step>/move` | Moves it with all that's on its paths: `{ "before": "<step>" }`, `{ "after": "<step>" }` or to the end of a path with `{ "path": "<path>" }` |
| `DELETE /flows/<flow>/steps/<step>` | Deletes it with all that's on its paths |
| `POST /flows/<flow>/steps/<step>/paths`, `PATCH` and `DELETE /flows/<flow>/paths/<path>` | Adds, renames, moves and deletes paths |

The steps of a flow are one thing: if two change steps of the same flow with an `Expected-Revision`, the second one gets `both`.

`GET /flows/<flow>/text`, `/mermaid` and `/code` give it as an outline, as a sequence diagram for Mermaid and as PlantUML, just as
[the app copies them](flows.md#copying-as-text).

## Small pictures

`GET /diagrams/<id>/thumbnail` and `GET /flows/<id>/thumbnail` give a PNG, or an SVG with `format=svg`, of up to 1024 pixels. `dark=true` is for dark
pages. The one of a flow has the numbers of its steps.

`GET /diagram-thumbnails` and `GET /flow-thumbnails` say where they are. `print` is another one once a picture looks different, so only those have to be
fetched again. Both count as exports, as drawing takes a while. For larger pictures there are [jobs](api-jobs.md#pictures).

## Where it is

`service/src/v1/diagrams.rs`, `flows.rs` and `pictures.rs`. The tests are in `service/tests/v1_diagrams.rs`:

| | Test |
|---|---|
| A nested step that's moved by a program is so in the app, also while the flow is open there | `a_nested_step_that_was_moved_is_so_in_the_app` |
| Thumbnails are byte for byte what the app draws | `thumbnails_are_what_the_app_draws` |
| A stale change is refused, and nothing of others is lost | `a_stale_patch_loses_nothing` |
| Other organizations, other landscapes, keys that only read or were revoked | `only_who_may_gets_at_diagrams` |
