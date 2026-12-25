# Excalidraw RS

![Excalidraw RS for Windows: hand-drawn like diagrams, a native Rust app, works offline, AI apps can draw too, free and open source](docs/banner.png)

A native Windows drawing app: [Excalidraw](https://github.com/excalidraw/excalidraw)'s editor rewritten in Rust.
No browser or web view is involved. It reads and writes regular `.excalidraw` files, and copies and pastes
elements in the web app's clipboard format.

This is an independent project, not made or endorsed by the Excalidraw team.

[![Support me on Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/venom21)

## Run

The [latest release](https://github.com/Venom-a/excalidraw-rs/releases/latest) has two downloads for 64-bit Windows 10 and 11:

- **Installer** (`-setup.exe`): adds the app to the Start menu and opens `.excalidraw` files with it. It needs no
  administrator.
- **Portable** (`-portable.zip`): extract it and start `excalidraw-rs.exe`. That one file can be put anywhere.

They aren't signed, so Windows may warn about an unknown publisher the first time.

The app tells when there's a newer version, and installs it from Help > Check for updates when you say so. For that it
asks GitHub for the newest release when it starts and once a day, which can be turned off there. A download is only used
if it has the SHA-256 that GitHub gives for it. Version 1.0.0 can't do this: from there, download a newer one by hand.

To build it yourself, with [Rust](https://rustup.rs) installed:

    cargo build --release

The program is then `target\release\excalidraw-rs.exe`. `installer\build.ps1` makes both downloads.

Pass it a drawing to open it, or use Windows' "Open with". Press `?` in the app for its keyboard shortcuts.

The app runs once: starting it again, or opening another drawing, goes to the window that's there. Each drawing has a tab: `+` or Ctrl+N starts one, Ctrl+Tab switches, Ctrl+W closes. The Tools menu ticks which tools the toolbar shows; the others keep their shortcuts. Edit > Preferences (Ctrl+K) has the theme,
the canvas background, a switch for the hints above the canvas, the shortcuts, which can all be changed, AI, the language, and updates. The 29 languages besides English use the
original Excalidraw's own translations, and ones made with AI for what it has no text for, such as "File"; those haven't
been checked by native speakers. Corrections go in `assets/ours`. Arabic, Hebrew and Persian are written from right to left, but the window isn't mirrored.

Preferences and the recovery copy of unsaved work are kept in `%APPDATA%\excalidraw-rs`.

## Text to diagram

Text to diagram, the last tool in the toolbar (or M), draws what you describe: flowcharts with groups and colours, sequence, class, state and entity
relationship diagrams, and mind maps. It shows a preview, and you can ask for changes before inserting it. What's inserted is made of ordinary
shapes and arrows. The Mermaid to Excalidraw page next to it does the same with Mermaid you write or paste, without any AI.

It needs an AI service, chosen in Preferences > AI: Claude, ChatGPT,
Gemini, or any other that's compatible with OpenAI, such as Ollama on your own computer. The first three need an API key
of yours, and may charge for it. The key is stored encrypted by Windows, for your user on that computer only, and is sent
to that service alone. So is what you write; the drawing itself isn't sent.

## Draw with Claude and other AI apps

AI apps that support MCP can look at the open drawing, make diagrams, add, change and delete elements, and open and
save drawings. No API key is needed. Preferences > AI has a button for each:

- **Claude Code**: connects right away, also with the copy that comes with the Claude desktop app. New sessions have it.
- **Claude chats** (desktop app): makes an extension file, to drag into the Claude window.
- **Cursor** and **VS Code**: opens the editor, which asks to install it.
- Any other app: "Set up by hand" has the settings to copy.

They start the program from where it is. If it's moved, open the same page again: it offers to fix the connection.

Then ask for something like "draw how signing in works in Excalidraw". The window opens by itself if it isn't open yet.
It draws in the tab in front. Each change is one step to undo with Ctrl+Z.
An AI app opens drawings in tabs of their own, so it can't discard unsaved changes, and has to say explicitly that it replaces another file.

With `--mcp` the program has no window, and passes on requests to the one that's open: over a connection within the
computer, with a key in `%USERPROFILE%\.excalidraw-rs` that changes each time. Access can be turned off in the same place.

## Differences from the web app

- The tabs, the menus, the toolbar on the left and the properties on the right are arranged differently on purpose.
- No live collaboration, shareable links, shape library, charts, wireframe to code, search or presentation mode.
- Mermaid's flowcharts, sequence, class, state and entity relationship diagrams and mind maps can be drawn, its charts and timelines can't.
  Diagrams are arranged by the app's own layout, so boxes aren't in exactly the same places as in the web app.
- In Text to diagram, the conversation is kept until the app is closed. Older ones can't be gone back to.
- Elbow arrows go around the shapes they connect, but not around others, and their segments can't be moved by hand.
- Web embeds show the page's address, not the page, as there's no browser in the app. A double-click opens it in yours.
- Not there: the shortcuts S, G, I, Shift+S, Shift+G and Shift+F for colour, eyedropper and font popups, dragging tools
  out of the toolbar, and drawing part of an ellipse.
- Each tool has one shortcut, a letter. The numbers, and X for drawing, don't pick tools. Redo is Ctrl+Shift+Z, not Ctrl+Y,
  and Ctrl+K opens the preferences. Any of them can be changed, and no two things get the same one.
- Images can't be cropped in the app. Crops made in the web app do show.
- Emoji are drawn in one colour.
- Cascadia and Liberation Sans aren't bundled. Cascadia Mono (or Consolas) and Arial from Windows are used instead.

## Code

| File | What it does |
| --- | --- |
| `rough.rs`, `freehand.rs` | The hand-drawn look, ported so that the same seed gives the same strokes |
| `model.rs` | The file format. Properties it doesn't know are kept |
| `text.rs`, `shape.rs`, `raster.rs`, `export.rs` | From elements to outlines, pixels, PNG and SVG |
| `editor.rs` | Every editing operation, with undo, independent of the UI |
| `elbow.rs`, `note.rs`, `fill.rs`, `recognize.rs` | Elbow arrows' paths, sticky notes, the bucket, and drawing to shapes |
| `mcp.rs`, `link.rs`, `agent.rs`, `layout.rs`, `connect.rs` | For AI apps: the protocol, the connection to the window, the tools, arranging diagrams, and setting them up |
| `describe.rs`, `ai.rs`, `secret.rs` | Text to diagram: its dialog, the AI services, and keeping their keys encrypted |
| `mermaid.rs`, `diagram.rs` | Reads Mermaid, and draws what it describes |
| `keys.rs` | The shortcuts, and the user's changes to them |
| `lang.rs` | Looks texts up in `assets/locales`, which are the original's files, and `assets/ours`, and orders right-to-left text |
| `update.rs` | Finds newer releases on GitHub, checks and installs them |
| `single.rs` | Goes to the running window instead of starting twice |
| `window.rs` | Takes Windows' title bar away, so that the menu bar can be in its place |
| `canvas.rs`, `ui.rs`, `preferences.rs`, `app.rs` | Mouse and drawing area, panels and dialogs, preferences, files and shortcuts |

`cargo test` compares strokes with output of the original code, and drives the whole app with simulated input.
Screenshots of those runs end up in `target\tmp`.

## License

[MIT](LICENSE), like Excalidraw, which much of this is ported from. Licences of the projects, fonts and libraries this
builds on are in `licenses`.
