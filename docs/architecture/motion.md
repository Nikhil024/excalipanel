# Motion

Diagrams show how things get from one state to the next, and which way a connection goes. All of it is only drawing: the project,
what's undone, saved, exported and told to others is there at once, as if nothing moved.

![Marks on connections](screenshots/641-marks-drift.gif)

## How much

**Motion** in the preferences, under Appearance:

| | What moves |
|---|---|
| **As the computer has it** | Little if the computer is set to show fewer animations, or else full. That's how it is at first |
| **Full** | All of what's below |
| **Little** | Only what's short and shows where something went: objects that appear, glide and fade, the camera, and the rest stepping back. Nothing drifts, and a time-lapse is a row of stills |
| **None** | Nothing. All is where it belongs at once |

![The choice](screenshots/659-how-much-moves.png)

On Windows it goes by **Animation effects**, on GNOME and other desktops by their setting for animations or for reduced motion, on
KDE by a speed of animations that's instant, and in a browser by `prefers-reduced-motion`. It's looked at again when you come back to the window.

## Connections

![A line at the pointer](screenshots/642-a-line-at-the-pointer.png)

- Short marks go along each connection, from where it starts to where it goes. With one that goes both ways there are some for each
  way, and where there's no direction nothing moves
- On dashed and dotted lines the dashes and dots themselves go. Dots go faster
- Whatever else happens, they go on without a jump
- Pointing at a connection or selecting it gives it a light
- **Marks drift along it**, at the side of a connection, turns that off for one line on one diagram. That's kept in the project, so it's
  still for others too
- With more than 300 connections in view only the ones you look at have marks

## Looking at one object

![The rest steps back](screenshots/644-the-rest-steps-back.png)

Select an object, and after half a second the rest steps back. What it's connected with stays, and so does what it's in or what's in it. A click
elsewhere ends it. It isn't done while you drag, type or draw, with several selected, while a flow is told, and when
[filters](guide.md#focusing-and-hiding) are on, as you've said already what you want to see then.

## What comes, goes and moves

![New things appear](screenshots/646-what-is-new-appears.png)

New objects appear, and then lines are drawn from where they start. What's taken away fades. That's also so for undo, for AI apps
that you let in, and for what others do in a shared landscape, whose pointers glide as well.

![Arranging](screenshots/648-arranging.png)

What was moved by something else than your hand goes to its place in 0.4 seconds: **Arrange all of it** in the menu of a diagram's name,
opening an object where it is, undo, or somebody else. What you drag is where your pointer is. If more than 600 objects
change at once, they're just there.

## The camera

![Into a system and out again](screenshots/650-into-a-system.png)

Going into a system starts from where that is, and going out ends there. Going to something that was found, or fitting all in, is a
glide too. It takes 0.25 to 0.4 seconds. A click or the wheel stops it where it is, and a key where it was going. From far away
it only comes in from that side.

## Flows

![A flow that tells itself](screenshots/654-a-flow.gif)

While a flow is told, a message travels along the line of the step. **Play by itself**, or `P`, goes on after each step has been there for
long enough to read it: 1.8 to 12 seconds, going by how much there is to read. The speed next to it is 0.5, 1, 1.5 or 2. `Space` pauses it, and goes on by a step when it
isn't playing. Where one of several paths is taken it waits until you choose, and goes on by itself after that. It follows into other flows, and comes back.

## How far something reaches

![Distances](screenshots/655-how-far-it-reaches.png)

**Show its dependencies here** in the menu of an object, or **Show how far it reaches** on the page Dependencies, colours what it needs and what needs it by
the number of steps, with the number at the corner. The marks go the way the dependency does: from what needs something to
what's needed. Select another object to have it be about that one. `Escape` ends it. It's all of the model that counts, also ways over what isn't on this
diagram, and it says how many are reached that aren't.

## What goes through something

![A light runs along it](screenshots/825-a-light-runs-along-it.gif)

While a drawing is only looked at (**View mode**, `Alt+R`, a landscape that you may only see, or a version of the past), click an object or a line.
What goes through it lights up and the rest steps back. A light sets off from what's furthest before it, comes to what you clicked, and goes on
until it ends, over and over. What it comes to shines for a moment.

- What comes to it has one colour, and what goes on from it another. It goes by the arrows as they're drawn on this diagram, so all that lights up can be
  seen. **Show how far it reaches** is about all of the model
- **All the way** follows it to the end, and **What's next to it** only one line far. That stays so for the next click
- A frame stands for all that's in it. A line that goes both ways has a light each way. One without a direction shows what's next to an object, and nothing
  goes along it
- If a flow tells of it, its name is there too, and plays it
- Going on to something else in the tree at the side takes the light along. A click beside everything, or `Escape`, ends it. Moving the canvas doesn't, and a double click goes
  into something as ever
- With **Little** and **None** all of it is lit at once and nothing runs. That's also so for more than 150 lines

[A shared link](links.md) does the same in the browser, and its address has what's lit in it.

![In a link](screenshots/829-a-click-in-a-link.gif)

## Time-lapse

![The time-lapse](screenshots/669-the-film.gif)

**Time-lapse** on the page History shows the versions of a project as a short film.

- It's about the diagram on which most changed. Each version that changed something on it is one part, and the last is how it is now, if that's
  another. It takes two of them
- What's new appears with a light, what changed lights up, and what's gone is struck through and stays as a shadow until something else is
  there. Moving alone isn't told as a change, but shown
- The words are the names and notes of the versions, so it's worth writing them
- The last 10 versions are told one by one. Those before them are how it starts
- The button with the three lines chooses the versions. What changed in one that's left out is told with the next. That's remembered until you close the project

| Key | Does |
|---|---|
| `Space` | Plays and pauses |
| `Left`, `Right` | The version before, and the next |
| `Home`, `End` | The start and the end |
| `Escape` | Closes it |

**Export as GIF…** makes a file of 960, 1280 or 1920 dots across, light or dark as the app is. It's made on this computer and can be cancelled. For a shared
landscape it takes the right to export. There's no MP4, as its codecs aren't free to give away.

A shared landscape has the versions that were kept on the server, and these are told. What the server noted between two versions
isn't: it has who did what, but not the whole landscape for each moment.

## What it costs

A frame with 1,000 objects and 975 connections on one diagram, in ms, on a computer with 4 cores, with optimisation. It's what the app
works out and hands to the graphics card, and not what that does:

| | None | Full |
|---|---|---|
| 30 of them in view | 5.1 | 4.9 |
| The same with one selected | 6.4 | 9.5 |
| All of them in view | 12.0 | 11.7 |

Marks that drift need 30 frames in a second, for as long as there are some in view and the window can be seen. In a real window without a graphics
card that was about half of one core. While nothing moves, nothing is painted. `a_thousand_objects_stay_quick` measures it again.

## How it's built

`src/architecture_ui/motion.rs` looks at the elements once in each frame, and compares them with those of the last one. Whoever changed
something doesn't have to know of it. That has a few parts:

| File | What it has |
|---|---|
| `motion/engine.rs` | Values that go from one to another by a key. The time is egui's, so tests know what's there at each moment |
| `motion/stage.rs` | What came, went and moved |
| `motion/lines.rs` | Ways along lines, the marks, and lines while they move |
| `motion/camera.rs` | From one view to another. `Canvas::view` is where it goes, and `Canvas::placed` where it is |
| `motion/reach.rs` | Dependencies by distance |
| `motion/through.rs` | The light along what goes through something. What that is says `architecture/through.rs`, and for links `service/web/viewer/through.js` |
| `motion/system.rs` | What the computer is set to |
| `autoplay.rs` | Flows that tell themselves |
| `film.rs`, `timelapse.rs`, `gif.rs` | What a film shows at a moment, the window with it, and the file. The screen and the file are drawn by the same code |

Objects that move are the same pictures at another place. Lines that move are drawn anew in each frame without their hand-drawn look, and get it back
once they're there.

Nothing moves unless `App::follow_system_motion` was called or `Preferences::motion` is set. That's so for all tests but
`tests/architecture_motion.rs`, and for those in a browser. To make the pictures again:

    EXCALIPANEL_SHOTS=$PWD/docs/architecture/screenshots cargo test --test architecture_motion

| What | Shown by | Pictures |
|---|---|---|
| Values, curves, the camera, what came and went | Tests in `motion/*.rs`, `gif.rs` | |
| At rest nothing is painted | `nothing_is_painted_while_nothing_moves` | |
| Marks | `marks_drift_along_connections` | [640](screenshots/640-marks-drift.png), [641](screenshots/641-marks-drift.gif), [642](screenshots/642-a-line-at-the-pointer.png), [643](screenshots/643-marks-in-the-dark.png) |
| One object | `the_rest_steps_back` | [644](screenshots/644-the-rest-steps-back.png), [645](screenshots/645-the-rest-steps-back-in-the-dark.png) |
| Coming and going | `things_come_and_go` | [646](screenshots/646-what-is-new-appears.png), [647](screenshots/647-what-is-gone-fades.png) |
| Gliding | `objects_glide` | [648](screenshots/648-arranging.png), [649](screenshots/649-opened-in-place.png) |
| The camera | `the_camera_glides` | [650](screenshots/650-into-a-system.png), [651](screenshots/651-to-what-was-found.png) |
| Flows | `a_flow_plays_by_itself` | [652](screenshots/652-a-message-travels.png), [653](screenshots/653-which-way.png), [654](screenshots/654-a-flow.gif) |
| Dependencies | `dependencies_are_coloured_by_distance` | [655](screenshots/655-how-far-it-reaches.png), [656](screenshots/656-how-far-in-the-dark.png), [657](screenshots/657-how-far-without-motion.png) |
| What goes through something | `a_click_lights_up_what_goes_through`, `a_light_runs_along_it`, tests in `architecture/through.rs` | [820](screenshots/820-what-goes-through-it.png), [821](screenshots/821-all-the-way.png), [822](screenshots/822-whats-next-to-it.png), [823](screenshots/823-through-a-line.png), [824](screenshots/824-through-a-line-in-the-dark.png), [825](screenshots/825-a-light-runs-along-it.gif) |
| The same in a link | `what_goes_through_something_is_as_in_the_app` in `service/tests/viewer.rs`, `a_click_in_a_link_lights_up_what_goes_through` in `service/tests/browser.rs` | [826](screenshots/826-a-click-in-a-link.png), [827](screenshots/827-a-click-in-a-link-in-the-dark.png), [828](screenshots/828-a-click-on-a-phone.png), [829](screenshots/829-a-click-in-a-link.gif) |
| Pointers of others | `cursors_of_others_glide` | [658](screenshots/658-somebody-else-moves.png) |
| How much | `how_much_moves_is_chosen` | [659](screenshots/659-how-much-moves.png) |
| Time-lapse | `versions_are_told_as_a_film`, `a_film_becomes_a_file`, `a_film_needs_a_past` | [660](screenshots/660-the-way-to-the-film.png) to [669](screenshots/669-the-film.gif) |

### Not shown

- **Windows:** nobody has looked at motion there. The code was only checked by the compiler
- **Browsers:** marks that go along connections were seen in [Chromium](screenshots/480-edited-from-home.png), and nothing else of it. Neither Firefox nor Safari were tried
- **The settings of desktops:** reading their answers is tested, but no desktop was at hand to give one
- **A server:** the pointers of others and what they change were told to the app by a test
