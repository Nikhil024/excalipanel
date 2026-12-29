# What's done of the backlog

Each ticket with what shows that it does what was asked. The tests with a name in `architecture_ui` work the real app
with mouse and keyboard; the pictures are from the same runs. To make them again:

    EXCALIPANEL_SHOTS=docs/architecture/screenshots cargo test --test architecture_ui

## Phase 0

| Ticket | Shown by |
|---|---|
| F01 Contract | `architecture_contract`, [contract](contract.md), [schema](schema-1.json) |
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
- The installers don't tie `.excalipanel` files to the app yet. Open them from the app, or drop them on it
- The texts of architecture projects are in English only

## Later phases

Nothing of phases 1 to 5 is done. Phases 3 to 5 need a service and an identity provider, which have to be chosen first.
