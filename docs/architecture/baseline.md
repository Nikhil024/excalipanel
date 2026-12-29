# Baseline for plain drawings

What the tests gave at revision `8fe4728`, before any work on architecture, and what
`tests/plain_drawings.rs` adds to them. Compare with this before blaming or trusting a change.

## How it was run

    cargo test --no-fail-fast -- --test-threads=4
    cargo test --test plain_drawings

Ubuntu 24.04.5 in a container with 4 cores, as root, without a display, a D-Bus session or a keyring.
Rust 1.100.1, debug build. The window tests draw with Vulkan on lavapipe (software) of Mesa 25.2.8.
Windows was not run, so nothing here says anything about its window, title bar, fonts or key storage.

## Results at 8fe4728

| Tests | Passed | Failed | Ignored |
| --- | --- | --- | --- |
| `src/lib.rs` | 94 | 2 | 3 |
| `src/main.rs` | 0 | 0 | 0 |
| `tests/agent.rs` | 10 | 0 | 0 |
| `tests/diagrams.rs` | 4 | 0 | 0 |
| `tests/editor.rs` | 23 | 0 | 0 |
| `tests/like_original.rs` | 1 | 0 | 0 |
| `tests/reference.rs` | 2 | 0 | 0 |
| `tests/render.rs` | 4 | 0 | 0 |
| `tests/ui.rs` | 122 | 1 | 1 |
| Doc tests | 0 | 0 | 0 |
| Together | 260 | 3 | 4 |

The ignored ones are marked so in the source.

## Failures

None of them has to do with drawings. They were left as they are.

- `ai::tests::keys_are_kept_apart_and_only_sent_safely` and `a_description_becomes_a_diagram` (in `tests/ui.rs`)
  need a keyring to encrypt the key of an AI service. Alone they failed 5 times out of 5. With gnome-keyring
  unlocked in a D-Bus session of its own, both pass.
- `library::tests::libraries_are_kept_in_files` depends on timing. Libraries are sorted by the millisecond they
  were added in, and on a fast disk both get the same one, so the order of the folder decides. Alone it failed
  24 times out of 30.

## What the new tests cover

15 tests, all passing, on five small files in `tests/data/plain`:

- `image`: two images of one file, one of them cropped and mirrored, and a file nothing uses
- `arrow`: two shapes with labels, and an arrow with a label that's attached to both
- `direction`: Hebrew and Arabic with Latin and digits, also in a shape and with a direction that was chosen
- `frame`: a freehand stroke and a shape in a frame, and a stroke outside of it
- `unknown`: properties, types, app state and `customData` of others, something locked, something deleted

They go through opening, saving, copying to another tab, undo and redo, drawing again, SVG, PNG and PDF,
and the tools for AI apps by their protocol. Elements are compared by id as JSON, without `index`, without
properties that are null and without empty `pressures`. Bindings, app state and used files are compared as well.

There are no pictures to compare with, as fonts and rounding differ between computers. A picture has to be the
same as the one before it, and some colours are looked for in it. A PDF is only checked for its start, pages and size.

## Behaviour that new formats have to reckon with

These hold now, and a test fails if they change:

- Files that no element uses are dropped on saving.
- Unknown keys at the top of a file are dropped, and `source` becomes `excalidraw-rs`.
- Unknown keys in `appState` are kept, even if they're null. They aren't on the clipboard.
- Unknown properties of elements are kept, unless they're null.
- Unknown properties of bindings are dropped, such as `focus` and `gap` of older files.
- `customData` is kept to the letter, also in copies. An id in there is the same in every copy.
- Elements that are marked as deleted are dropped.
- Nothing is written under a key with `excalipanel` in it for a plain drawing.
