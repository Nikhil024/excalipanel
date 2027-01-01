# Excalipanel

![A diagram of a small shop, with its model at the side](docs/architecture/screenshots/123-example.png)

Model software architecture once, and show it on as many diagrams as you like, on a canvas that also draws anything else.
A native app for Windows and Linux, written in Rust, that works offline. No browser inside.

**This is a fork of [Excalidraw RS](https://github.com/Venom-a/excalidraw-rs) by Venom-a**, which brings
[Excalidraw](https://github.com/excalidraw/excalidraw)'s editor to the desktop. Nearly all of the drawing, and much else, is
their work. Excalipanel adds the architecture projects. It's an independent project: neither made nor endorsed by the authors
of Excalidraw RS, the Excalidraw team, or IcePanel. If the drawing is what you need, get Excalidraw RS, and
[support its author](https://ko-fi.com/venom21).

## Architecture projects

- One model of your actors, systems, apps, stores and components. Rename one, and it has the new name on every diagram
- [All diagrams of the C4 model](docs/architecture/c4.md): context, containers, components and code, the landscape of all
  systems, what runs where, and flows as dynamic or sequence diagrams
- [Motion](docs/architecture/motion.md) that tells something: marks that go along connections, flows that play by themselves, how far a change
  reaches, a light that runs along what goes through something you click while looking, and a time-lapse of all versions, also as a GIF. As much of it as you like, or none
- Diagrams that lead into each other, groups for regions and networks, tags, technologies, teams, and flows that play step by
  step
- Examples to start from, tables of all there is, search, import, and export as pictures, tables, documents and JSON
- [What the model tells you](docs/architecture/insights.md): a radar of technologies, who owns what, rings and other findings, and how complete it is
- [Contracts, channels and documents](docs/architecture/contracts-and-documents.md) next to the model: APIs and what would break others who use them, who puts messages in and who takes them out, and pages with files
- [Memory, and sessions of agents](docs/architecture/memory-and-sessions.md): what one has to know about a part, for people and AI apps, and who works on what
- [What runs in Kubernetes](docs/architecture/what-runs.md) against what the model says, and [dashboards](docs/architecture/dashboards.md) of the landscape's numbers and those of other programs
- [The code and the model](docs/architecture/code.md) held against each other, with rules for both, in the app and with a program for the command line
- [The model as YAML](docs/architecture/by-hand.md) to write by hand, and import from Structurizr, LikeC4 and Backstage
- Versions to look at and go back to, proposals that are worked out on a copy and merged field by field, and a record of
  decisions
- AI only if you turn it on: texts and explanations with a preview of what's sent, and tools with which AI apps such as
  Claude Code read your models and, with your leave, change them
- If you want it, [a server of your own](service/README.md) for landscapes and [boards](docs/architecture/boards.md) that several people work on at once, with comments, teams, and links
  that show a part of one in any browser. People sign in with a password or with your identity provider, and it keeps all in one
  file or in PostgreSQL. Without it nothing is missing, and nothing is ever sent
- Everything in one `.excalipanel` file of yours. `.excalidraw` files stay regular ones

See [the guide](docs/architecture/guide.md).

## Get it

There are no downloads yet, so [build it](#build-it). The app doesn't look for updates, and never takes those of Excalidraw RS.
Both can be on the same computer, each with its own settings, library and recovered work.
[More on that](docs/identity.md), and on your settings from Excalidraw RS.

## Drawing, as in Excalidraw RS

- Excalidraw's drawing tools and hand-drawn look, with tabs, dark mode and 30 languages
- A home page to start a drawing, open a file, or go on with a recent one
- Snapping to other shapes, zen mode, view mode and a minimap, in the Edit menu and with a right click on the canvas
- **Fonts**: Excalidraw's own and all those on your computer, with a search and favourites
- **Right-to-left texts**, such as Arabic and Hebrew, with buttons for the direction
- **Library**: keep shapes and images to use again, and add any of the 230 public libraries of icons and diagram parts without leaving the app
- **Presentations**: each frame is a slide. Put them in order in the slides panel, and press F5 to show them full screen, by hand or by themselves
- **PDF and PowerPoint**: a page for each frame. PowerPoint gets shapes and texts you can edit, or images
- **Charts**: type numbers in a table, or paste cells from Excel or Google Sheets, for a bar, line or radar chart
- **Command palette**: Ctrl+/ finds anything the app does
- **Text to diagram**: describe a diagram and an AI service of your choice draws it. It needs your own API key, or a model
  on your computer such as Ollama
- **Mermaid to Excalidraw**: turns Mermaid into shapes you can edit, without AI
- **Drawing with AI apps**: Claude, Cursor, VS Code and others can draw, add images and export in the open window. Connect them in Preferences > AI

Press `?` in the app for the shortcuts, and Ctrl+, for the preferences.

## Differences from the web app

- No live collaboration or shareable links
- Web embeds only show the page's address
- Emoji are drawn in one colour
- Some shortcuts differ. All tool, view and editor shortcuts can be changed

## Build it

With [Rust](https://rustup.rs) installed:

    cargo build --release

The program is `target/release/excalipanel`.

`installer\build.ps1` makes the Windows downloads, and `linux\build.ps1` the AppImage, in Docker. `cargo test` runs the tests.

To look at an example, open the one that's here:

    cargo run --release -- assets/architecture/checkout.excalipanel

To try working together, links, the API and assistants as well, start a server on your own computer that has the example, three people to be, and a sign-in of its own. It says what to open, and forgets everything when it's stopped:

    cargo run --release -p excalipanel-demo

The server is a program of its own: `cargo build --release -p excalipanel-service`, and `cargo test --workspace` tests both.

## License

[MIT](LICENSE), like Excalidraw RS and Excalidraw, which this is made from and which have their copyright in there. Licences of
the fonts and libraries are in `licenses`.
