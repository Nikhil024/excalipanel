# How fast large projects are

To measure again, and compare with [the last time](measurements.json):

    cargo test --release --test architecture_scale -- --ignored --nocapture measure

It fails if something takes more than twice as long as in that file, on a computer with the same processor. With
`EXCALIPANEL_BASELINE=1` the file is written again, and `EXCALIPANEL_SIZES=100,1000` leaves out the largest. It takes about two
minutes, after a build that takes much longer. Building without `--release` gives numbers that say nothing.

## What's measured

`tests/support/scale.rs` makes a project with exactly as many objects as wanted, always the same one: a system for each 25
objects with 8 apps and stores in it and 2 components in each of these, 3 connections for 2 objects, a diagram of each system,
tags, teams, technologies, and flows of 12 steps. **The wall** is one diagram with half of all objects, 1,000 at most.

p50 is what half of the times stay below, and p95 what 95 of 100 do. A frame has to be done in 16.7 ms to be shown 60 times a
second. What the graphics card does after it isn't measured, nor is anything of a real window.

Measured on Intel(R) Xeon(R) Processor @ 2.10GHz, 4 threads and 16 GB, with Linux. It's a virtual machine that others
used too, but little at the time (a load of 1.6 when it began). Three runs after each other had the same p50, give or take a
tenth. p95 can be somebody else's doing.

## Now

| Milliseconds, p50 / p95 | 100 objects | 1,000 | 10,000 |
|---|---|---|---|
| Open: read, and check that it is whole | 0.85 / 0.92 | 7.9 / 8.4 | 101 / 105 |
| Open in the app, to the first picture | 7.7 / 8.5 | 36.0 / 37.3 | 166 / 179 |
| Save to disk | 0.38 / 0.56 | 2.2 / 2.4 | 19.7 / 23.5 |
| Search the model | 0.28 / 0.50 | 2.7 / 4.6 | 35.9 / 61.2 |
| Rename: the model alone | 0.35 / 0.38 | 3.5 / 3.9 | 57.8 / 61.7 |
| Undo: the model alone | 0.13 / 0.18 | 1.5 / 1.7 | 22.7 / 24.6 |
| Rename, with a small diagram shown anew | 2.2 / 2.3 | 6.0 / 6.3 | 75.5 / 94.9 |
| Rename, with the wall shown anew | 3.4 / 3.6 | 48.0 / 50.6 | 199 / 291 |
| A frame at rest, a small diagram | 0.71 / 0.76 | 0.73 / 0.82 | 0.88 / 1.2 |
| A frame at rest, the wall | 1.1 / 1.2 | 5.8 / 5.9 | 21.9 / 24.9 |
| A frame at rest with filters, the wall | 1.2 / 1.2 | 7.6 / 7.8 | 33.6 / 41.2 |
| Pan, a small diagram | 0.72 / 0.80 | 0.72 / 0.82 | 0.85 / 0.93 |
| Pan, the wall | 1.0 / 1.1 | 5.2 / 6.1 | 14.0 / 20.1 |
| A step of a flow, a small diagram | 0.38 / 0.60 | 0.62 / 1.0 | 0.71 / 0.99 |
| A step of a flow, the wall | 0.53 / 0.61 | 4.0 / 4.4 | 13.1 / 16.4 |
| Go to another diagram | 8.6 / 15.8 | 11.7 / 19.8 | 5.7 / 21.4 |
| Page with all diagrams | 0.83 / 0.93 | 3.5 / 4.5 | 30.9 / 33.3 |
| Model viewer | 0.71 / 0.76 | 2.9 / 3.1 | 33.6 / 36.1 |
| Dependencies | 1.5 / 1.6 | 4.4 / 4.6 | 49.9 / 51.6 |
| A report of all, as Markdown | 6.7 / 7.5 | 74.3 / 76.4 | 965 / 1002 |

At most the program took 47, 208, 583 MB of memory, for 100, 1,000 and 10,000 objects. The first has the fonts and the
app itself. Each size is measured in the same run as those before it, so it has what they left.

### With a history

The same with 2,000 entries in the history, 6 versions and an open proposal, as after some years. Each version has the whole
model again in the file, so a file with 10,000 objects grows from 7 to 75 MB, and that's what opening and saving take time for.
A change and taking it back don't depend on how long the history is.

| Milliseconds, p50 / p95 | 100 objects | 1,000 | 10,000 |
|---|---|---|---|
| Open: read and check | 9.9 / 11.6 | 55.8 / 71.1 | 547 / 627 |
| Save to disk | 5.6 / 6.7 | 25.8 / 35.3 | 228 / 241 |
| A change | 0.35 / 0.51 | 3.6 / 3.8 | 59.8 / 63.7 |
| Undo | 0.13 / 0.15 | 1.5 / 1.7 | 27.0 / 29.5 |
| A frame of the history page | 2.6 / 2.7 | 3.4 / 3.6 | 4.2 / 4.4 |

## What was slow

| p50 with 10,000 objects | Before | After |
|---|---|---|
| Rename: the model alone | 90.7 | 57.8 |
| Undo: the model alone | 31.5 | 22.7 |
| A change | 100 | 59.8 |
| A frame at rest, a small diagram | 20.9 | 0.88 |
| Pan, a small diagram | 20.3 | 0.85 |
| Rename, with a small diagram shown anew | 198 | 75.5 |
| A step of a flow, a small diagram | 15.4 | 0.71 |
| A frame at rest, the wall | 59.9 | 21.9 |
| Pan, the wall | 52.1 | 14.0 |
| Rename, with the wall shown anew | 315 | 199 |
| A step of a flow, the wall | 35.1 | 13.1 |
| Go to another diagram | 36.4 | 5.7 |
| Page with all diagrams | 79.6 | 30.9 |
| Dependencies | 78.8 | 49.9 |
| Model viewer | 67.5 | 33.6 |

- **Copies of the model.** The interface had one for each frame, and a transaction several. Now copies share all that wasn't
  changed (`Shared` in `data.rs`), so they cost nothing
- **The tree at the side** was worked out for every frame. Now that's only done after a change, or when something is searched
  or folded
- **What's out of sight.** The strokes of everything outside of the window were worked out for each frame and thrown away
- **Finding elements.** Laying out a diagram looked through all elements for each one, so twice as many took four times as long
- **Checking a change** looked objects up in a slow way, and fitted the frames of all diagrams again. Now it's only the diagrams
  that the change can have to do with. The whole model is still checked each time, on purpose: that's what keeps it whole
- **A report** of 10,000 objects took 3.6 seconds, most of which it looked for numbers for connections of the same name, and for
  the flows of each object by itself. Now it's one
- **The page with all diagrams** made pictures of all of them, seen or not, and kept them all

What still grows with the model is the check of a change, the lookups that are made after it, and frames with filters. The last
work out what's hidden for each frame, which is fast enough up to here.

## What can't happen

These run with all other tests, with numbers that are made up but the same each time. `EXCALIPANEL_SEEDS=500` looks for longer.

| Test in `architecture_scale` | Shows |
|---|---|
| `transactions_can_be_repeated_and_taken_back` | Whatever is asked for, a project is whole after it or as it was. Sending the same twice does nothing twice. The same steps give the same project again, and taking all back gives the first one |
| `broken_references_are_found` | A reference to nowhere or to the wrong kind of thing, anywhere in a file, is found, and so is an id that's there twice |
| `frames_fit_after_any_change` | Looking only at some diagrams after a change is enough |
| `going_around_for_long_changes_nothing` | 600 changes of tab, diagram and page neither change the project nor need more and more memory |
| `changes_for_long_stay_in_bounds` | 1,600 changes don't either, but for the history, which is there to stay |
| `large_projects_dont_freeze` | With 10,000 objects, everything ends well within generous limits, even in a build for tests |
