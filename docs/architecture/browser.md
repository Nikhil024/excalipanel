# Editing in a browser

A shared landscape can be edited without the app on a computer: it runs on a page of the server. It's the same program, made for browsers, and
not a second one that has to keep up. Whoever may edit a landscape finds **Edit in the browser** at it on the pages of the server, if
whoever runs that has [turned it on](#for-whoever-runs-the-server). For those who may only look there are [links](links.md).

![A landscape in a browser](screenshots/500-in-a-browser.png)

It's all there: objects and connections, diagrams, tags, teams and technologies, flows, proposals, versions, decisions, comments, search,
filters, import and export. Others see what you do at once, wherever they are, and you see them. [Working on it together](working-together.md) is
as in the app.

![In the dark, as the computer has it](screenshots/501-in-the-dark.png)
![A flow is told](screenshots/503-a-flow-is-told.png)
![A proposal](screenshots/509-a-proposal.png)
![Something to decide before it's merged](screenshots/510-to-decide.png)

[Boards](boards.md) open the same way: **Open in the browser** on the page of the board. A tab has one board, and what's different is the same as for landscapes.

![A board in a browser](screenshots/884-a-board-in-a-browser.png)

## What's different

- **There's nothing to install and nothing to save.** What you do is sent at once. The tab has one landscape, and as many of its diagrams as you like
- **Files** come from the browser's own window, or are dropped onto the diagram: pictures, drawings, and models to import. What you export goes where your
  downloads go. **Make a copy as a file…** is for the app on a computer
- **Some keys belong to the browser.** `Ctrl+W`, `Ctrl+T`, `Ctrl+N` and `Ctrl+Tab` do what they always do there, and `F5` loads the page again. The next tab of the app
  is `Alt+]`, the one before `Alt+[`, closing one is `Alt+Shift+W`, and presenting `Alt+Shift+P`. All others are as in the app, and can be changed
- **How it looks** is remembered by that browser: light or dark, the language, keys, and the tools that are shown. Nothing of a landscape is

![Export](screenshots/516-export.png)

### Without a connection

You can go on, and it's sent once there's a connection. But it's only in this tab until then: a page has no safe place on your computer. So the
browser asks before you close a tab that has something that isn't sent. The app on a computer keeps it over a restart as well.

![Not connected](screenshots/518-not-connected.png)

### Signed out in between

A session ends after a while, or somebody ends it. What you did stays on the page, and you can go on. Sign in in the other tab that's offered, come
back, and it's sent. If somebody else has signed in with the same browser, nothing of yours is sent in their name.

![Signed out](screenshots/519-signed-out.png)

If you may only look at it from now on, what you did and isn't sent yet is put aside, where you can save it as a file. If you may not even look at it any more, it's gone from the page.

## What's not there

What can't be in a page isn't shown, instead of failing once it's clicked.

| | Why | Instead |
|---|---|---|
| Files of your own, new projects, several landscapes in one window | A page can't open or save files by itself | The app on a computer |
| Shared landscapes without a connection from the beginning, and what waits over a restart | Nothing of a landscape is kept in the browser, as others may use it too | The app on a computer |
| AI that reads pictures or draws, and AI apps that work in the editor | No other program can reach a page. Explaining and suggesting texts [is there](ai.md#in-the-browser) | The app, or [assistants on the server](assistants.md) |
| The library of things to draw with | It's in files | Copy and paste |
| Fonts of your computer in drawings | A page can't read them. Latin, Greek and Cyrillic letters are there, but Chinese, Japanese, Korean, Arabic, Hebrew and Indian ones are missing **on diagrams**, where there's a gap instead. In lists and fields they're right, and what's stored is right as well | The app on a computer |
| Screen readers | It's one picture for the browser. The app on a computer tells what's in it | The app, or [links](links.md) |
| Copying a **picture** to the clipboard, and **Paste** in a menu, without `https` | Browsers don't let pages do that then. Copying and pasting with keys always works | `Ctrl+V`, or export |
| More than about six tabs of one server at once, without HTTP/2 | Each has a connection for what others do, and browsers don't open more. A proxy with `https` usually has HTTP/2 | |
| Updates, and links that begin with `excalipanel://` | The server hands out its own version | |

Keys are called by their names on Windows and Linux. On a Mac it's `Cmd` where it says `Ctrl`.

It was only tried with Chromium. It needs WebAssembly and WebGL, which Firefox and Safari have too, but nobody has looked at it there yet, nor with a real phone or tablet.

## For whoever runs the server

The image that `service/Dockerfile` makes has it already. Otherwise build it, and say where it is:

    rustup target add wasm32-unknown-unknown
    service/editor/build.sh /srv/excalipanel/editor
    EXCALIPANEL_EDITOR=/srv/excalipanel/editor …

Without `EXCALIPANEL_EDITOR` nothing of this is there, and nobody is told of it. If something in the folder is missing, the server says so and doesn't start.
Have it be of the same version as the server.

`build.sh` gets `wasm-bindgen` in the version of `Cargo.lock` and `wasm-opt` from GitHub, or from crates.io and npm. With `brotli` or `node` on the computer
the files are packed even smaller. It takes about ten minutes and 4 GB of memory.

| | Size |
|---|---|
| The program | 16.9 MB |
| As it's sent, with Brotli | 4.7 MB |
| With gzip | 6.6 MB |

It's fetched once for each version, and comes from the browser's memory after that. One and a half megabytes of the program are fonts, which are in it so that everybody sees the same.

If people reach your server at home without `https`, all but what's in the table above works.

## How it's built

```mermaid
flowchart LR
  subgraph page[A page: /edit/…]
    js[editor.js, page.js\nkeys, clipboard, files]
    app[The app\nas WebAssembly]
    js --- app
  end
  subgraph server[The server]
    hands[browser.rs\nhands it out]
    api[The same requests\nas from the app]
    rules[Who may do what]
    api --> rules
  end
  hands -->|to whoever may edit| page
  app -->|fetch, with the cookie| api
  api -->|events, in order| app
```

**One program.** There was a choice between a second editor for browsers, pictures that the server draws, and the app itself on a canvas. The app is written with egui, which
runs in browsers, and only little of it is tied to a computer: with that left out it's all there from the first day, with the same rules and the same drawing. The price is its size, and that a screen reader finds nothing in it.
What's different is in few places:

| | On a computer | In a page |
|---|---|---|
| `src/shared/wire.rs`, `src/web/wire.rs` | Requests with `ureq`, on threads | Requests with `fetch`, which nothing waits for. What's asked, in which order, and what's done if it fails is written once, in `src/shared/line.rs` |
| `src/web/page.rs` | | What happens to the page: something is pasted, dropped, or somebody comes back to it |
| `src/web/mod.rs`, `service/editor/page.js` | | What only a script can do |
| `src/app.rs`: `read_file`, `write_file` | Files | What was chosen, and downloads |
| `IN_A_PAGE` | | Asked by whatever isn't shown there |

**No rights of its own.** The page is only handed out to those who may edit, but nothing depends on that. All it does is asked for like from the app, and the server looks at who may do what each
time, also in [what's locked](sharing.md#what-a-lock-is-about). A landscape that isn't there, one of another organization, and one that isn't for somebody are the same page.

**No secrets in it.** The browser sends the cookie by itself, and no script can read that. Nothing of it is in an address or in what the browser remembers. What changes something
has to have the header `X-Excalipanel`, which a page of somebody else can't send. `X-Excalipanel-As` says for whom the page was opened, and the server refuses it if somebody else is signed in by then.

**Nothing from elsewhere.** The page may only load what's from its own server, and has no script in itself. Only if somebody [chose an AI service](ai.md#in-the-browser), and the
organization allows AI, the page may also ask that one address, for them alone. `wasm-unsafe-eval` is what lets WebAssembly run at all, and doesn't let scripts be made from text.
egui sets two styles that this refuses. They're for pages below the canvas, which there are none of, so a browser's console mentions them and nothing is missing.

## Where it's shown

`service/tests/editing.rs` is about the server: who gets the page, what's in it, and that nobody can do more with it than without. It runs with all other tests.

`service/tests/editing_in_a_browser.rs` has Chromium with the real app and a real server, and is worked with mouse, keyboard and fingers. After each step it's looked at what the server has. In one of them Ben has
the same landscape open in the app on a computer. It needs a build that tells where things are on the canvas:

    FEATURES=browser-tests service/editor/build.sh target/editor-tests
    EXCALIPANEL_EDITOR=target/editor-tests cargo test -p excalipanel-service --test editing_in_a_browser -- --ignored

| | There | Shown by | Tests of the app that it does again |
|---|---|---|---|
| Objects and connections: added, found, connected, named, undone and done again | Yes | `objects and connections` | `objects_are_found_before_they_are_made`, `lines_are_connections_of_the_model`, `the_side_changes_the_object_everywhere` |
| Placements: moved, sized, taken off, deleted everywhere with what goes along | Yes | `places and sizes` | `places_and_sizes_are_of_one_diagram`, `what_is_needed_cant_be_deleted`, `objects_go_back_one_at_a_time` |
| Going in and out, and new diagrams inside | Yes | `into something and out again` | `diagrams_belong_to_what_has_something_inside`, `objects_are_opened_on_a_diagram` |
| Several at once, and duplicates | Yes | `several at once` | `several_are_changed_at_once`, `duplicates_are_objects_of_their_own` |
| Tags, teams, technologies and their pictures | Yes | `tags, teams and technologies` | `tags_are_given_to_several_and_filtered`, `objects_have_the_icon_of_a_technology`, `technologies_of_ones_own_have_pictures`, `teams_own_objects_and_nothing_else` |
| Documentation and links | Yes | `documentation and links` | `documentation_is_written_and_read_safely`, `links_lead_to_pages_and_files_and_nowhere_else` |
| Drawing on a diagram: notes, shapes, pictures | Yes | `drawing on a diagram` | `drawing_tools_leave_the_model_whole`, `sticky_notes_are_placed_and_written_on`, `pictures_go_along` |
| All diagrams, groups of them, domains | Yes | `the page with all diagrams` | `diagrams_are_managed_on_a_page`, `diagrams_are_copied_and_moved`, `domains_are_managed` |
| Objects, connections, dependencies, model viewer, overview, health check | Yes | `tables` | `the_model_shows_itself` |
| Flows: steps, messages, ways to go | Yes | `flows are written` | `flows_of_a_diagram`, `steps_that_tell`, `messages_and_responses`, `steps_are_edited`, `a_choice_of_paths` |
| Flows: told | Yes | `a flow is told` | `a_flow_is_told` |
| Proposals, what differs, and merging with something to decide | Yes | `a proposal is merged` | `a_proposal_is_drawn_up`, `a_proposal_is_merged` |
| Versions, history, and going back | Yes | `versions and history` | `versions_can_only_be_looked_at`, `it_goes_back_with_a_reason` |
| Decisions | Yes | `decisions` | `decisions_are_written_and_kept` |
| Comments, mentions and answers | Yes | `comments` | `a_question_is_asked_and_settled` |
| Links for others, and locks | Yes | `links for others, and locks` | `links_for_others_are_made`, `locked_things_are_shown_as_such` |
| Search, and texts on the canvas | Yes | `search` | `everything_is_found_with_where_it_is`, `what_is_found_is_opened`, `texts_and_frames_are_found` |
| Filters | Yes | `filters` | `a_diagram_is_filtered` |
| Export: PDF, JSON, PNG, and a copy as a file | Yes | `getting it out` | `exports_are_asked_for`, `exports_of_drawings_still_work` |
| Import | Yes | `a model is imported` | `models_are_imported` |
| Keys, and those that a browser would take | Yes | `keys` | `diagrams_are_made_with_the_keyboard` |
| Copy, cut and paste: within a tab, between tabs, text, pictures, by the menu | Yes | `copying and pasting` | `objects_are_pasted_whole`, `copy_paste_duplicate`, `text_is_pasted_as_it_is` |
| Dropping files | Yes | `dropping files` | `drawings_are_mapped_by_hand` |
| Without a connection, and back | Yes | `without a connection` | `work_goes_on_without_a_connection`, `lost_answers_do_nothing_twice` |
| Signed out, somebody else signed in, and back | Yes | `signed out in between` | `the_app_asks_to_sign_in_once_more`, `nothing_is_left_of_another_account` |
| Losing the right to edit, and to look | Yes | `rights that are taken` | `rights_are_asked_for_again` |
| What isn't there isn't shown, and no secrets are anywhere | Yes | `what is not there` |  |
| Wheel, pinch, one finger, twice the dots, another size | Yes | `wheel, fingers and screens` | `zooming_keeps_the_point_under_the_mouse` |
| Presenting | Yes | `presenting` | `frames_are_presented` |
| Light and dark | Yes | `light and dark` | `diagrams_are_readable_in_the_dark` |
| A tab in the background | Yes | `a tab in the background` |  |
| With somebody at a computer at the same time | Yes | `with somebody at a computer` | `two_people_work_on_one_diagram`, `cursors_of_others` |
| Without https | Yes | `without https` |  |
| Boards: two draw at once, without a connection, and objects made of what's drawn | Yes | `two people on one board`, `a board without a connection`, `a board becomes objects` | `two_people_draw_on_one_board`, `a_board_without_a_connection`, `from_a_landscape_and_into_one` |
| Texts that an AI suggests, and a service that lets no page ask it | Yes | `texts by a service of ones own` | `suggestions_are_taken_over_one_by_one` |

**Not all of the app's tests can be done again this way.** Most of them look into the app's memory, or do something to it that nobody can do from the outside, and what they check
is code that's the same here. The ones in the table are done again as far as somebody could do them with mouse and keyboard, and not to the letter. Not done again are those about

- files, crashes, templates, AI apps, pictures read by AI, and updates, which aren't there
- plain drawings: the 124 in `tests/ui.rs`. Shapes, notes, frames, pictures and text are tried on diagrams, but not each tool with all it can do, such as elbow arrows, cropping, charts and the laser
- how fast it is with a very large landscape (`architecture_scale.rs`), which was only measured on a computer
- each language, and texts from right to left
- parts of some areas: archived proposals, weekly versions, parallel paths of flows, pinned filters, groups on a diagram, and technologies of the organization. They're there and are the same
