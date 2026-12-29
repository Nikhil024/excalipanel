# What's done: tables and knowledge

The tests in `architecture_inventory` and `architecture_knowledge` work the real app with mouse and keyboard.
`architecture_logic` has what's behind them, without an interface. The pictures are from the first two:

    EXCALIPANEL_SHOTS=docs/architecture/screenshots cargo test --test architecture_inventory --test architecture_knowledge

| Ticket | Tests | Pictures |
|---|---|---|
| L04 Object inventory | `objects_that_are_nowhere_are_in_the_table`, `a_search_shows_where_things_are_and_can_be_opened`, `objects_are_made_copied_and_deleted_in_the_table`, `several_rows_are_chosen_with_ctrl_and_shift`, `a_large_model_stays_quick`; `objects_are_a_tree_with_what_fits`, `copies_have_all_thats_inside` | [80](screenshots/80-objects.png), [81](screenshots/81-objects-open.png), [82](screenshots/82-search.png), [83](screenshots/83-nothing-fits.png), [84](screenshots/84-no-objects.png), [85](screenshots/85-new-object.png) |
| L05 Connection inventory | `parallel_connections_are_apart_and_changed_at_once`; `connections_are_found_by_what_they_join` | [86](screenshots/86-connections.png), [87](screenshots/87-connections-chosen.png) |
| L06 References and batches | `hidden_lines_stay_and_counts_follow`, `what_cant_be_done_for_all_is_done_for_none`, `several_are_taken_off_or_deleted_after_a_preview` | [88](screenshots/88-references.png), [89](screenshots/89-take-off.png), [90](screenshots/90-delete-several.png) |
| T01 Documentation | `documentation_is_written_and_read_safely`, `connections_and_diagrams_have_documentation_too`; `markdown_is_read`, `lines_have_emphasis_and_links`, `odd_texts_are_no_trouble`, `marks_go_on_and_off` | [93](screenshots/93-documentation.png), [94](screenshots/94-documentation-page.png) |
| T02 Links | `links_lead_to_pages_and_files_and_nowhere_else`; `only_known_kinds_of_links_lead_anywhere`, `local_paths_arent_shared` | [95](screenshots/95-new-link.png), [96](screenshots/96-links.png), [97](screenshots/97-open-link.png), [98](screenshots/98-missing-file.png) |
| T03 Tag groups and tags | `tags_are_kept_in_groups` | [99](screenshots/99-no-tags.png), [100](screenshots/100-tags.png), [101](screenshots/101-delete-tag-group.png) |
| T04 Assign and filter tags | `tags_are_given_to_several_and_filtered` | [102](screenshots/102-mixed-tags.png), [103](screenshots/103-tag-filter.png) |
| T05 Technologies and icons | `objects_have_the_icon_of_a_technology`; `the_catalog_has_no_missing_or_double_icons`, `an_object_has_the_icon_that_was_chosen_or_its_first` | [104](screenshots/104-technologies.png), [105](screenshots/105-catalog.png) |
| T06 Own technologies and usage | `technologies_of_ones_own_have_pictures`, `use_is_ranked_for_a_domain_or_for_all`; `pictures_are_checked_and_made_small`, `uses_are_of_things_and_not_of_places` | [106](screenshots/106-own-technology.png), [107](screenshots/107-own-icon.png), [108](screenshots/108-ranking.png) |
| T07 Teams | `teams_own_objects_and_nothing_else` | [109](screenshots/109-teams.png) |
| T10 Documentation gaps | `gaps_are_counted_and_lead_to_their_rows`; `gaps_are_what_the_filter_finds` | [91](screenshots/91-gaps.png) |

[92](screenshots/92-view-mode.png) is the table in view mode, and [110](screenshots/110-dark.png) in the dark.

## Not as asked, or not quite

- **T05:** the icons for AWS, Azure, Google Cloud and Kubernetes are letters on a colour, not the vendors' logos, whose
  licences and trademark rules would have to be cleared first
- **T02:** local paths are left out of **Copy** in the window for documentation, and of [exports](exchange.md) unless that's
  turned off. Files that count as programs aren't opened, which on some drives is every file
- **T01:** Markdown has no tables, footnotes or pictures. Bold is painted twice, as the app's fonts have no bold letters
- Names and descriptions in the catalog are in English only, like all texts of architecture projects
