# What's done of quality in phase 2

The pictures are from the same runs as the tests. To make them again:

    EXCALIPANEL_SHOTS=$PWD/docs/architecture/screenshots cargo test --test identity --test architecture_templates

| Ticket | Tests | Pictures |
|---|---|---|
| Q01 An identity of its own | `identity`: `both_apps_keep_to_themselves`, `releases_of_the_other_app_change_nothing` with a staged server, `ai_apps_know_both`, `the_program_says_who_it_is` with the real program, `installers_have_names_of_their_own`, `notices_are_kept`. In `update.rs`: `releases_of_the_other_app_are_not_for_this_one`, and downloads and installing as before. [The list of names](../identity.md) | [240](screenshots/240-updates-off.png) |
| Q02 Examples | `architecture_templates`: `each_example_is_used_twice`, `examples_show_what_there_is`, `diagrams_can_be_read`, `every_example_opens`, `examples_are_chosen_from_a_page`, `files_are_as_the_app_would_write_them` | [241](screenshots/241-home.png), [242](screenshots/242-examples.png), [243](screenshots/243-news-reader.png), [244](screenshots/244-examples-dark.png), [245](screenshots/245-deployment-flow.png). The run also makes `template-*.png` of all 36 diagrams of the ten new examples, which aren't kept here |
| Q03 Correctness and scale | `architecture_scale`, and [the measurements](measurements.md) | |

## How the examples are looked at

`diagrams_can_be_read` goes through each diagram as it's drawn. It finds boxes on each other, texts on boxes, on other texts or
on the edge of a frame, lines through boxes or texts that they've nothing to do with, and captions that are cut off or left out.
Somebody also looked at a picture of every diagram.

## Not shown, or not as asked

- **Windows.** The installer, the portable copy, the mutex, the file types and the details of the program were changed, but
  nothing of it was run or even compiled there. The tests only read `setup.iss`
- **The AppImage** wasn't built. `appimage.sh` was only checked for its syntax. The desktop file and the file type were tried with
  `desktop-file-validate` and `xdg-mime`, in a folder of their own
- **The two apps weren't run at once.** The tests give this app a copy of what the other one leaves, and see that nothing in
  there changes, not even the time of a file. The same was seen with the real program in a real window, under X11, which began
  with the dark mode that was set in the other app: [246](screenshots/246-next-to-the-other.png)
- **The icon** is still that of Excalidraw RS, so the two look the same in a menu but for their names
- **The settings of the other app** are copied the first time, without asking. A note says so once. Whoever has used builds of
  the fork from before this finds everything there, except for unsaved work and API keys
- **Updates** were tried with a server on this computer. The fork has no releases, so there's nothing real to try them with
- The examples, and their page, are only in English
- **Measured without a window**, a graphics card or a screen reader, on a machine that others used too. How long it takes until
  a picture is on a real screen isn't known
- **More than 10,000 objects**, and diagrams with more than 1,000, weren't tried
- The check of the whole model after each change was made faster, but not taken apart. It's most of what a change takes in a large
  model
