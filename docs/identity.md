# A fork next to Excalidraw RS

Excalipanel was made from [Excalidraw RS](https://github.com/Venom-a/excalidraw-rs) 1.7.0. Somebody can have both, so whatever
either writes to is its own. The names are in [`src/identity.rs`](../src/identity.rs), and `tests/identity.rs` watches over them.

| | Excalidraw RS | Excalipanel |
|---|---|---|
| Program | `excalidraw-rs` | `excalipanel` |
| Window's class and title | `excalidraw-rs`, Excalidraw RS | `excalipanel`, Excalipanel |
| Settings, library, recovered work, on Windows | `%APPDATA%\excalidraw-rs` | `%APPDATA%\excalipanel` |
| The same on Linux | `~/.config/excalidraw-rs` | `~/.config/excalipanel` |
| Where AI apps find the window, on Windows | `~\.excalidraw-rs` | `~\.excalipanel` |
| The same on Linux | `windows` in the settings folder | The same, in its own folder |
| Only one window: Linux socket, Windows mutex | `excalidraw-rs-<hash>`, `ExcalidrawRS-<hash>` | `excalipanel-<hash>`, `Excalipanel-<hash>` |
| Key for saved API keys, on Linux | In the keyring as `excalidraw-rs` | As `excalipanel` |
| Name in the settings of AI apps | `excalidraw` or `excalidraw-rs` | `excalipanel` or `excalipanel-app` |
| Windows installer | `{6F0C1B52…}`, `Excalidraw RS` | `{B3A0D6C7…}`, `Excalipanel` |
| Types of files, on Windows | `ExcalidrawRS.Drawing` | `Excalipanel.Drawing`, `Excalipanel.Project` |
| Linux menu | `excalidraw-rs.desktop` | `excalipanel.desktop` |
| Downloaded updates | `excalidraw-rs-update` in the temporary folder | `excalipanel-update` |

## Files

- `.excalipanel` files are only this app's, so its installer ties them to it. On Linux, `linux/excalipanel.xml` says what they
  are. The AppImage has it, but no tool has to use it: `xdg-mime install linux/excalipanel.xml` does it by hand
- `.excalidraw` files open in either. The installer asks, and doesn't suggest it if another app opens them already. Uninstalling
  gives them back to the app that had them before

## Updates

There are no releases of the fork yet, so `CHANNEL` in `src/identity.rs` is empty: the app asks nobody and offers nothing. Once
there are releases that were checked, setting it turns updates on, also in the AppImage. Even then only a release counts whose
files are called `excalipanel-…` and are in the fork's repository. One of Excalidraw RS never does, whatever its number.

To try updates out, build with `EXCALIPANEL_UPDATES` set to the address of a release on a server of your own.

## Your settings from Excalidraw RS

The first time Excalipanel starts, it begins with a copy of the settings and the library of Excalidraw RS, if there are any.
It never changes or moves the originals, and after that the two have nothing to do with each other.

- API keys aren't copied. Enter them again in the preferences
- Neither is unsaved work: start Excalidraw RS to have it recovered
- AI apps that are connected to Excalidraw RS stay so. Connect Excalipanel in Preferences > AI as well
- To start from nothing, delete the folder of Excalipanel and make an empty one. To copy again, only delete it

## What's still as in Excalidraw RS

- The Rust package and library, `excalidraw-rs` and `excalidraw_rs`. Nobody but programmers sees them
- `"source": "excalidraw-rs"` in `.excalidraw` files and libraries, which stay exactly as they were
- `io.github.venom-a.fonts:` before the names of fonts in drawings, or older drawings would lose theirs
- The icon
- **Donate** in the Help menu, which is for the author of Excalidraw RS
- All licences: [LICENSE](../LICENSE) and those in [`licenses`](../licenses)
