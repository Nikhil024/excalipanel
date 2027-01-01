# What's done of the backlog

What was asked for after it is in [the second one](backlog-2.md).

Each ticket with what shows that it does what was asked. The tests with a name in `architecture_ui` work the real app
with mouse and keyboard; the pictures are from the same runs. To make them again:

    EXCALIPANEL_SHOTS=$PWD/docs/architecture/screenshots cargo test --test architecture_ui

## Phase 0

| Ticket | Shown by |
|---|---|
| F01 Contract | `architecture_contract`, [contract](contract.md), [schema 1](schema-1.json), [schema 2](schema-2.json), [schema 3](schema-3.json) |
| F02 Baseline for plain drawings | `plain_drawings`, [baseline](baseline.md) |
| F03 Graph | `architecture_model`: cycles, missing parents, connections to nowhere, ids used twice, and a model without diagrams |
| F04 Placements | `architecture_model`; `places_and_sizes_are_of_one_diagram` |
| F05 Transactions | `architecture_model`: all or nothing, stale writes, typed errors, replay |
| F06 Files | `a_project_is_made_saved_and_opened`, `a_crash_loses_no_project`, `unknown_parts_of_a_file_are_kept`. [21](screenshots/21-recovered.png), [22](screenshots/22-newer-file.png) |
| F07 Undo | `tabs_share_a_project`, `architecture_scene`. [23](screenshots/23-undone-elsewhere.png) |
| F08 Diagrams as elements | `architecture_scene`, `drawing_tools_leave_the_model_whole`, `objects_are_pasted_whole`, `marks_of_a_diagram_stay_out_of_drawings`, `what_cant_be_kept_is_said`. [38](screenshots/38-pasted-in-a-drawing.png) |
| F09 Tabs | `tabs_share_a_project`, `names_in_the_tree_arent_lost`, `nothing_is_drawn_without_a_diagram`. [24](screenshots/24-unsaved-project.png), [40](screenshots/40-no-diagram.png) |
| M01 Containment and names | `architecture_model`; [27](screenshots/27-taken-name.png) |
| M02 Landscapes and diagrams | `diagrams_belong_to_what_has_something_inside`. [01](screenshots/01-home.png), [02](screenshots/02-new-project.png), [25](screenshots/25-no-diagram-name.png), [26](screenshots/26-two-domains.png) |
| M03 Adding objects | `objects_are_found_before_they_are_made`. [03](screenshots/03-first-object.png), [06](screenshots/06-existing-first.png) |
| M04 The side | `the_side_changes_the_object_everywhere`. [28](screenshots/28-invalid-name.png), [29](screenshots/29-deprecated.png), [30](screenshots/30-same-on-support.png) |
| M05 Places and what's drawn | `places_and_sizes_are_of_one_diagram`, `objects_go_back_one_at_a_time`. [31](screenshots/31-resized.png) |
| M06 Connections | `lines_are_connections_of_the_model`. [04](screenshots/04-new-connection.png), [07](screenshots/07-reuse-connection.png), [32](screenshots/32-parallel-connections.png), [33](screenshots/33-connect-to-new.png), [34](screenshots/34-connected-to-new.png) |
| M07 Direction and route | `routes_are_of_one_diagram`. [35](screenshots/35-orthogonal.png), [36](screenshots/36-turned-around.png) |
| M08 Taking off and deleting | `what_is_needed_cant_be_deleted`, `checkout`. [11](screenshots/11-removed-from-support.png), [12](screenshots/12-delete-preview.png), [37](screenshots/37-cant-delete.png) |
| M09 Going into things | `checkout`. [13](screenshots/13-into-checkout.png) to [17](screenshots/17-back-at-support.png) |
| M10 Checkout | `checkout`. [18](screenshots/18-after-restart-business.png), [19](screenshots/19-after-restart-support.png), [20](screenshots/20-plain-drawing.png), and below |

### What Checkout printed

    Checkout Hj3p6H1a7ipZGXwdBuVCI, Bank Mni0U2FPXDef59LShe04-, connection 6h60giEqSk5RV5fbluHYq
    placement v2zZT6Lt531LLGy8ueIJE on Business stays at [520.0, 205.0]
    placement S3xihBDIynPYGfxrB5VXQ on Support goes from [180.0, 185.0] to [510.0, 245.0]
    Bank taken off Support and back with placement o4PJ8G0ju3C_6EkW6Dcb2
    deleting Bank would take: [("Connections", ["Authorizes card payment (Checkout to Bank)"]), ("It disappears from", ["Business", "Support"])]
    after a restart: 8 objects, 3 connections, 4 diagrams, all with the same ids

The ids are other ones each time.

### Not shown

- **Windows.** All of this ran on Linux, in a container, with a software renderer. The tests have no window; a saved
  project was also opened in a real one, under X11 ([39](screenshots/39-real-window.png)). Nothing was
  tried on Windows, neither the installer nor a double click on an `.excalipanel` file
- **A power cut** while saving. The file is synced and then put in place at once; only killing the app was tried
- The installers tie `.excalipanel` files to the app [since phase 2](status-quality.md), but the one for Windows was never run
- The texts of architecture projects are in English only

## Phase 1

The tests with a name in `architecture_*` other than `_model`, `_logic`, `_exchange` and `_flow_model` work the real app. For
all pictures again:

    EXCALIPANEL_SHOTS=$PWD/docs/architecture/screenshots cargo test

Flows (W01 to W08, W12 to W14) are in [their own table](status-flows.md), and so are
[tables and knowledge](status-knowledge.md) (L04 to L06, T01 to T07, T10).

| Ticket | Shown by |
|---|---|
| D01 Diagram inventory | `diagrams_are_managed_on_a_page`. [53](screenshots/53-diagrams.png), [54](screenshots/54-delete-group.png) |
| D02 Copy and move diagrams | `diagrams_are_copied_and_moved`, `flows_are_copied_with_their_diagram`. [55](screenshots/55-cant-move.png) |
| D03 Landing view of a scope | `going_into_something_leads_where_its_wanted`. [56](screenshots/56-landing.png) |
| D04 Clone objects | `duplicates_are_objects_of_their_own`. [43](screenshots/43-duplicated.png) |
| D05 Convert and reparent | `kinds_and_parents_change_safely`. [44](screenshots/44-cant-convert.png), [45](screenshots/45-convert.png) |
| D06 Retarget and fork connections | `ends_of_lines_are_moved`. [46](screenshots/46-move-end.png) |
| D07 Connections through something | `connections_go_through_something`. [41](screenshots/41-via.png), [42](screenshots/42-via-deleted.png) |
| D08 Lower connections | `lower_connections_are_shown_on_demand`. [47](screenshots/47-lower-connections.png), [48](screenshots/48-lower-shown.png) |
| D09 Objects opened in place | `objects_are_opened_on_a_diagram`. [49](screenshots/49-opened.png), [50](screenshots/50-closed-again.png) |
| D10, D11 Groups and their frames | `groups_go_around_their_members`. [51](screenshots/51-groups.png), [52](screenshots/52-nested-groups.png) |
| D12 Keyboard and looks | `diagrams_are_made_with_the_keyboard`, `diagrams_are_readable_in_the_dark`. [57](screenshots/57-kind-by-name.png), [58](screenshots/58-dark.png) |
| L01 Landscapes and domains | `domains_are_managed`, `landscapes_are_switched_and_deleted`. [111](screenshots/111-one-domain.png) to [114](screenshots/114-delete-landscape.png) |
| L02 Between domains | `objects_move_between_domains`. [115](screenshots/115-move-domain.png) |
| L03 Copy landscapes | `landscapes_are_copied`. [116](screenshots/116-copied-into.png) |
| L07 Search | `everything_is_found_with_where_it_is`, `what_is_found_is_opened`, `drafts_are_searched_too`. [138](screenshots/138-two-stores.png), [139](screenshots/139-a-step-is-found.png) |
| L08 Dependencies | `dependencies_are_explored`. [117](screenshots/117-dependencies.png), [118](screenshots/118-dependency.png) |
| L09 Model viewer | `the_model_shows_itself`. [119](screenshots/119-viewer.png), [120](screenshots/120-viewer-lower.png) |
| L10 Overview | `the_overview_knows_what_was_used`. [121](screenshots/121-overview.png) |
| L11 First steps | `the_first_time_is_easy`. [122](screenshots/122-start.png) to [124](screenshots/124-example-inside.png) |
| T08 Filters | `categories_are_combined`, `counts_agree_with_the_tables`, `a_diagram_is_filtered`. [131](screenshots/131-filters.png) to [133](screenshots/133-legend.png) |
| T09 Filters in the viewer | `pinned_filters_stay`, `whatever_is_inside_is_hidden_too`. [134](screenshots/134-filtered-viewer.png) |
| W09 Flows with filters | `filters_and_flows_go_together`, `a_flow_is_shown_on_its_diagram`. [135](screenshots/135-a-step-is-hidden.png), [136](screenshots/136-shown-for-now.png), [144](screenshots/144-exported-path.png) |
| W10 List of flows | `flows_are_listed`, `objects_lead_to_their_flows`. [140](screenshots/140-flow-index.png), [141](screenshots/141-flows-in-the-overview.png) |
| W11 What flows need | `steps_go_along_with_their_connection`, `what_flows_need_isnt_taken_away_unasked`, `flows_are_copied_with_their_diagram`. [137](screenshots/137-flows-need-this.png) |
| X01 Exchange format | `what_is_given_away_has_nothing_private`, `mistakes_are_told_with_their_place`, [schema 1](exchange-1.json), [schema 2](exchange-2.json), [schema 3](exchange-3.json) |
| X02 Import JSON and YAML | `yaml_and_json_are_read_alike`, `the_same_file_is_read_again`, `mistakes_are_told_with_their_place` |
| X03 Import page | `models_are_imported`. [125](screenshots/125-import.png) to [127](screenshots/127-imported.png) |
| X04 Drawings in and out | `drawings_are_mapped_by_hand`, `diagrams_go_out_as_drawings_and_come_back`. [128](screenshots/128-shapes.png), [129](screenshots/129-mapped.png) |
| X05 Model as JSON | `scopes_have_what_is_in_them`, `exports_are_read_again` |
| X06 Tables as CSV | `tables_are_safe_to_open` |
| X07 Dependencies as JSON | `dependencies_are_given_as_data` |
| X08 SVG and PNG | `pictures_look_as_they_should` with [these](../../tests/data/architecture/export), `whatever_is_hidden_doesnt_leak`, `sizes_have_an_end`. [142](screenshots/142-export-a-picture.png), [143](screenshots/143-exported-as-filtered.png) |
| X09 Documents | `reports_say_the_same_in_every_format`. [146](screenshots/146-web-page.png) |
| X10 Printed reports | `reports_are_printed_whole`, `printed_reports_can_be_gone_through`, which read the files with `pdftotext`. [145](screenshots/145-export-a-report.png), [147](screenshots/147-printed.png), [148](screenshots/148-printed-languages.png) |
| X11 IcePanel's files | `icepanel_files_are_read_as_far_as_known`. **Only with files made for the test**, see below |
| X12 Older exports | `exports_of_drawings_still_work`, `plain_drawings`, `render`, `ui` |
| X13 Parts and formats | `parts_and_formats_go_together`, `exports_say_what_they_cant`. [130](screenshots/130-export.png), [table](exchange.md#what-goes-into-what) |

### After a review

Somebody who hadn't written it looked for mistakes in what imports, exports, copies and saves, and found twelve. All of them
are mended, each with a test in `architecture_reviewed`. The review didn't get to playing flows in several tabs, or to AI apps
that change a project while a window waits for an answer.

### Not shown, or not as asked

- **Windows**, as in phase 0: nothing of this was tried there
- **X11:** no real export of IcePanel was at hand. The app says so when it reads one. What it doesn't know is counted and told
- **W13, W14:** the real Mermaid and PlantUML were only tried in phase 2, by hand: [what was checked](flows.md#what-was-checked)
- **T05:** clouds have letters on a colour, not the logos of the vendors
- **T10:** "no authored diagram" is taken as "on no diagram"
- **X10:** the tests that read the PDFs again pass over that if `pdftotext` isn't installed
- The texts of architecture projects are in English only, and the reports are too

## Phase 2

| Tickets | Where |
|---|---|
| V01 to V11, R01 to R03: history, versions, proposals, decisions | [Table](status-history.md), [what it does](history.md) |
| A01 to A09: AI, tools for AI apps, C4 of Mermaid | [Table](status-ai.md), [AI in the app](ai.md), [AI apps](agents.md) |
| Q01 to Q03: an identity of its own, examples, measurements | [Table](status-quality.md), [names](../identity.md), [measurements](measurements.md) |
| Q04: whether it's ready | [Release check](release.md), with what was tried and what wasn't |

## Phase 3

It needs a server, and somebody who confirms who people are. Neither was chosen when this was made, so both stay open: the server is one program that
runs anywhere, and signing in goes by OpenID Connect, which nearly all providers speak. Nothing was put online.

| Tickets | Where |
|---|---|
| C01 to C05, C09, C10, C12 to C16, C19 to C21: the server, and working together in the app | [Table](status-sharing.md), [how it's built](sharing.md), [in the app](working-together.md) |
| N01 to N05: comments, and the health check | [Table](status-sharing.md), [what they do](comments.md) |
| C06 to C08, C11, C17, C18: organizations, people, teams, what's used | [Table](status-organizations.md), [what it does](organizations.md) |
| S01 to S08: links, and the viewer in the browser | [Table](status-web.md), [what a link shows](links.md) |

C22, editing in a browser, was made along with phase 5: [what it does, and what shows it](browser.md).

## Phase 4

| Tickets | Where |
|---|---|
| I01 to I18: the API, clients, pipelines, webhooks, assistants | [Table](status-api.md), [for other programs](api.md), [assistants](assistants.md) |

## Phase 5

| Tickets | Where |
|---|---|
| E01, E02, E03, E10: single sign-on, links that need it, the audit log and sending it on | [Table](status-enterprise.md), [single sign-on](single-sign-on.md), [audit log](audit-log.md) |
| E04 to E09: where a server is, encryption, names and access, updates, plans, a look back at a year | [Table](status-operating.md), [running a server](operating.md), [on a NAS](nas.md), [encryption](encryption.md), [access](access.md) |
| Z01: all of it at once | [Table](status-operating.md#the-whole-z01), [what there is and what isn't](capabilities.json) |
