# Flows

A flow tells what happens on a diagram, one step after the other. A diagram can have any number of them. **Flows**, next
to the way at the top, lists them at the right: make one, open it, play it, or choose more in its menu.

![A flow with a choice and parallel paths](screenshots/67-paths.png)

## Steps

| Step | Is about |
|---|---|
| Introduction, conclusion | The whole journey: all that the flow uses is shown |
| Information | Nothing in particular |
| Process | One object |
| Message, response | A connection, from one of its ends to the other |
| Choice of paths | One of its paths is taken |
| Parallel paths | All of its paths are taken at once |
| Another flow | A flow on this or any other diagram |

Select what a step is about, and add what's suggested. One object gives a process. A line, or two objects in the order you
select them, gives a message. If several connections fit, you're asked which. Against the arrow it's a response, which only
turns this step around, and never the connection.

- New steps come after the chosen one, or at the end of the chosen path
- Drag a step by its handle, also onto a path or out of it. The numbers go by the place: 3a.1 is the first step on the
  first path of step 3
- **Add alternatives** and **Add something at the same time**, below a step, put it on the first of two paths
- Taking away a path leaves the others. Taking away a step takes what's on its paths along

| Key | Does |
|---|---|
| `Shift+Enter` | Adds a step about what's selected on the diagram |
| `Enter` in a title | Keeps it and adds the next step |
| `Up`, `Down` | Another step |
| `Alt+Up`, `Alt+Down` | Moves the step |
| `Enter`, `Ctrl+D`, `Del` | Its title, a copy, takes it away |

These are for the chosen step as long as nothing on the diagram is selected.

### When the model changes

![Steps that need a connection](screenshots/137-flows-need-this.png)

Before you delete, take off or move something that steps are about, you see all of these steps, also those inside of paths and
in other flows. They can go along with their connection, stay to be mended later, or be taken out. Cancelling changes
nothing, and undo takes back all of it at once. A copy of a diagram has copies of its flows.

A step without what it's about asks to be mended. A copy of such a
step has nothing chosen, as nothing new may lead nowhere.

## Playing

![A response while a flow is told](screenshots/76-in-the-dark.png)

`Right` and `Left` go on and back, `Escape` ends it. With `P` it [plays by itself](motion.md#flows), and waits where you have to choose. Any step can be clicked in the list, or by its number on the
diagram. Buttons show everything instead of dimming the rest, and hide the details, the names of connections and the titles on the diagram.

The title of the step is next to its number on the diagram. With everything shown, those of all steps are.

![The title of a step](screenshots/692-the-title-of-a-step.png)
![All titles](screenshots/693-all-titles.png)

`Alt+P` goes from the steps to playing, beginning at the chosen one, and back to the one that's told. The pencil in the bar does that too. If no flow is open, it plays the first one of the diagram.

- At a choice, take one of the paths. Going on without it takes the one that was taken last, or else the first. The same
  comes after each
- Parallel paths come one after the other. Start with any of them, or go on after all of them at any time
- Another flow is only entered with **Follow it** or `Enter`. Going on skips it. At its end, or with **Return**, you're at
  the step after it. A flow that's being told already can't be followed again, so two that lead to each other end
- Going back after a click on a step leads through those before it

Nothing can be changed meanwhile, and playing isn't a change either: there's no revision and nothing to undo. After it, the
same diagram is there, with the same in view and selected as before.

### With filters

[Filters](guide.md#focusing-and-hiding) stay on. If they hide what a step is about, the bar says so, and **Show what steps
need** shows it as long as the flow is told. Your filters stay as they are, and are the same again afterwards.

## All flows

![The list of flows](screenshots/140-flow-index.png)

The page **Flows** at the side has those of all diagrams. Sort them, look for those that nothing leads to or that have to be
mended, or for those you changed lately. They also go by the domain, by how many people worked on them, and by how often they were opened and changed in a time.
**Copy as…** gives one as text, PlantUML or Mermaid. Pin one to have it on the overview. The side of an object or a connection lists the
flows that tell of it, each leading to the first step that does.

![Copying a flow from the list](screenshots/691-copy-a-flow-from-the-list.png)

## As a diagram of its own

The menu of a flow shows it as a [dynamic diagram of C4](c4.md#what-happens-in-which-order), with numbered lines, or as a sequence diagram. Both can be exported as
PNG, SVG, PDF and Mermaid. They're made of the flow, so there's nothing to change on them.

## Copying as text

The menu of a flow has three texts: an outline, [Mermaid](https://mermaid.js.org/syntax/sequenceDiagram.html) and
[PlantUML](https://plantuml.com/sequence-diagram). They have the same participants, and the same steps in the same order
with the same numbers. A fourth one is `C4Dynamic` for Mermaid, which has only the messages. All of these are in English, whatever the language of the app.

What a sequence diagram has no words for is told as close as can be:

| In the flow | Mermaid | PlantUML |
|---|---|---|
| Process | A message to itself | The same |
| Introduction, information, conclusion, title of a choice | A note over all participants | The same |
| Details | A note over those of the step, in lines of about 72 letters | The same |
| Response | A dashed arrow | The same |
| What a connection goes through | "via" with its name | The same |
| Parallel paths | `par`, `and` | `par`, `else` |
| Another flow | A note with its name and diagram | `ref` with these |
| Actor, store, anything else | `actor`, `participant` | `actor`, `database`, `participant` |
| A step about something that's gone, or not chosen yet | A note that says so | The same |

- Another flow is only named and never written out
- Participants are called by their name, as in `p_orders_db`, so that moving steps doesn't change them. With the same name
  twice, there's a number at the end, and the label says what each is in
- Whatever the user wrote stays text. In Mermaid, signs that could mean something are written as `#35;`, and in PlantUML as
  `<U+0023>`. Line ends in names become spaces, and signs that turn the direction of writing are left out

### What was checked

The tests compare the texts for one flow with files in `tests/data/architecture/flows`, and read those for all sorts of
hostile names again.

- Mermaid is read with the app's own reader in `src/mermaid.rs`, and each line is checked for signs without a code
- PlantUML is read with a small strict reader in `tests/architecture_flow_model.rs`, which only takes what's written here
- The real Mermaid 13.0.0 and PlantUML 1.2025.4 were tried by hand: with that flow, and with the 35 hostile names in each place
  where there's a text. Both draw all of them, and all of it stays text, with no links and no images. The tests don't run
  them, as they're not needed to build the app. To get the files: `EXCALIPANEL_CODE=<folder> cargo test hostile_texts`

## For developers

- `src/architecture/flows.rs`: changes to steps, numbers, what's wrong, what's lit, and `Player`, which only knows where it
  is. No interface
- `src/architecture/flow_text.rs`: the three texts
- `src/architecture_ui/flows.rs` and `playback.rs`: the panel, and telling a flow
- A change of steps is one `patch` with the whole list. Paths can be `MAX_PATH_DEPTH` deep
- While a flow is told, `App::view` is on. Whatever takes the user elsewhere ends it: another tab, diagram or page
