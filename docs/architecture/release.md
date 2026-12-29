# Whether it's ready

What was tried for a release of the desktop app at the end of phase 2, on what, and what's still open. **On Linux it can be used.
On Windows it has only been compiled, so it shouldn't be given to anybody there before somebody has gone through
[the list below](#before-a-release-for-windows).**

## What was tried

Ubuntu 24.04 in a container, 4 cores, no graphics card (Vulkan and OpenGL in software), Rust 1.100.

| | Linux | Windows |
|---|---|---|
| A clean build from a fresh clone, `cargo build --release --locked` | Yes | No |
| Compiles, with all tests (`cargo check --all-targets`) | Yes | Yes, for `x86_64-pc-windows-gnu`, from Linux |
| `cargo test` | All pass. Two need a keyring, and pass with one | No |
| `cargo clippy --all-targets` | Nothing to say | No |
| Starts in a real window and opens a project | Yes, under X11 | No |
| Installer, portable copy, AppImage | No. Only the desktop file and the type of file | No |
| Updates | Off, as there are no releases. Tried with a server of the tests | No |
| API keys are locked away | With gnome-keyring | No |

`cargo test` without a keyring fails in `keys_are_kept_apart_and_only_sent_safely` and `a_description_becomes_a_diagram`, as it
did before this fork.

## What has to hold

| | Shown by |
|---|---|
| Somebody new gets from nothing to a merged proposal, without a network | `from_nothing_to_a_merged_proposal`, also run in a network namespace that has none. [290](screenshots/290-decided-in-a-proposal.png) to [292](screenshots/292-after-going-back.png) |
| A save that's cut off leaves a file that opens, from before or after | `a_save_that_is_cut_off_leaves_a_whole_file`: the app is killed 24 times while it saves, about half of them in the middle of writing. The file is one from before there were versions, so that's also how a file is brought up to date |
| The app is killed with unsaved work | `a_crash_loses_no_project`, `files_are_saved_opened_and_recovered` |
| A file of a newer app is left alone | `a_crash_loses_no_project`, `newer_schemas_are_refused` |
| What this app doesn't know stays in the file | `unknown_parts_of_a_file_are_kept`, `every_field_is_in_the_schema_and_survives` |
| Settings of Excalidraw RS are copied, and never changed | `both_apps_keep_to_themselves` |
| Drawings stay as they are | `plain_drawings` (15), `reference`, `render`, `like_original`, `editor`, and `ui` with 123 of the app as it was |
| Drawings become diagrams and go out again | `drawings_are_mapped_by_hand`, `diagrams_go_out_as_drawings_and_come_back` |
| Only the keyboard | `diagrams_are_made_with_the_keyboard`, `it_can_be_read_and_worked_without_a_mouse`. All that can be clicked has a name for screen readers, which the tests find it by |
| Large texts | Pages of versions, proposals and decisions at 150% in a small window: [294](screenshots/294-large-history.png) to [298](screenshots/298-large-merge.png). Two things were covered by others there, which was mended |
| Contrast | `texts_stand_out`: texts on pages, in fields and on chosen lines have at least 4.5 to 1, in the light and in the dark. Grey and red ones and two labels had a little less, which was mended for all of the app. What the user colours isn't looked at |
| In the dark | `diagrams_are_readable_in_the_dark`, `the_pages_fit_in_the_dark_and_when_small`, [293](screenshots/293-dark-decision.png) |
| Other languages | The app is in 30 languages as before, with right-to-left. **All of architecture projects is in English only** |
| Large projects | [Measurements](measurements.md) up to 10,000 objects |

There's only one version of the format so far. Fields that were added since phase 1 are optional, so files of both phases open in
both. An app of phase 1 keeps the new fields as they are, but knows nothing of them.

## Reviews

Somebody who hadn't written them looked through the parts that could do most harm, and wrote a test for whatever they found:

- [Versions, proposals and decisions](status-history.md#after-a-review): 23 findings
- [AI and tools for AI apps](status-ai.md#after-a-review): 26 findings

All are mended, or said to be meant. The tests are in `architecture_history_reviewed` and `architecture_ai_reviewed`.

## Still open

- **No real AI service and no AI app was tried.** What leaves the app, and what's done with answers, was only tried with services of
  the tests. How good the answers are isn't known
- **Real files of IcePanel** weren't at hand. The texts for Mermaid and PlantUML were read by the real ones, by hand
- **Files grow with each version**, as each has the whole model. With 10,000 objects, 6 versions and a proposal it's 75 MB instead of
  7. With 1,000 objects a version takes a little less than 1 MB
- **Slower than 60 frames a second with 10,000 objects:** the pages with dependencies and diagrams, the model viewer, and filters
  on a very large diagram
- **A screen reader** wasn't tried, only the names that it would read
- **The icon** is that of Excalidraw RS
- **Two people can't work on the same file.** Saving writes over what somebody else saved meanwhile, unless the app saves by itself.
  That's for phase 3

## Before a release for Windows

1. `cargo test` and `installer\build.ps1`
2. Install it next to Excalidraw RS, start both, and see that each has its own settings and window
3. Double-click an `.excalipanel` file, with the app closed and open. See that `.excalidraw` files still open in what they did
4. Save, kill the app in the task manager while there's unsaved work, and start it again
5. Save an API key, restart, and use it
6. Connect an AI app, as in [agents](agents.md)
7. Uninstall it, and see that Excalidraw RS still has its types of files
