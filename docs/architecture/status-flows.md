# What's done of flows

What each does is in [flows](flows.md). The tests are in `tests/architecture_flows.rs`, which works the real app, and in
`tests/architecture_flow_model.rs`, marked with M. To make the pictures again:

    EXCALIPANEL_SHOTS=docs/architecture/screenshots cargo test --test architecture_flows

| Ticket | Shown by | Pictures |
|---|---|---|
| W01 Flows of a diagram | `flows_of_a_diagram`; M `copies_of_flows_are_their_own`, `flows_are_saved_whole` | [60](screenshots/60-no-flows.png), [61](screenshots/61-flows.png) |
| W02 Steps that tell | `steps_that_tell`; M `broken_steps_are_noticed` | [62](screenshots/62-steps-that-tell.png), [63](screenshots/63-broken-step.png) |
| W03 Messages and responses | `messages_and_responses`; M `selections_become_steps` | [64](screenshots/64-which-connection.png), [65](screenshots/65-response.png) |
| W04 Editing | `steps_are_edited`; M `numbers_go_by_place`, `steps_go_anywhere`, `steps_are_added_copied_and_removed` | [66](screenshots/66-dragging.png) |
| W05 Alternate paths | `a_choice_of_paths`; M `paths_are_changed_one_by_one`, `choices_lead_to_the_same_continuation` | [67](screenshots/67-paths.png), [68](screenshots/68-choice.png) |
| W06 Parallel paths | `parallel_paths`; M `parallel_paths_are_explored`, `steps_point_out_what_they_are_about` | [69](screenshots/69-parallel.png) |
| W07 Another flow | `another_flow_is_followed`; M `other_flows_are_followed_and_left`, `missing_and_last_flows` | [70](screenshots/70-another-flow.png), [71](screenshots/71-followed.png) |
| W08 Playing | `a_flow_is_told`, `flows_keep_out_of_the_way`; M `any_step_can_be_gone_to` | [72](screenshots/72-told-from-the-start.png), [73](screenshots/73-a-message.png), [74](screenshots/74-everything-shown.png), [75](screenshots/75-a-response.png), [76](screenshots/76-in-the-dark.png), [78](screenshots/78-small-window.png), [79](screenshots/79-told-in-a-small-window.png) |
| W12 Text | `flows_are_copied_as_text`; M `the_outline_has_it_all`, [golden](../../tests/data/architecture/flows/shop.txt) | [77](screenshots/77-copy-as.png) |
| W13 Mermaid | The same; M `mermaid_can_be_read_again`, `names_in_the_code_stay`, `hostile_texts_stay_texts`, [golden](../../tests/data/architecture/flows/shop.mmd) | |
| W14 PlantUML | The same; M `plantuml_says_the_same`, [golden](../../tests/data/architecture/flows/shop.puml) | |

## Not shown

- The real Mermaid and PlantUML were tried by hand and not by the tests, see [what was checked](flows.md#what-was-checked)
- Details are shown as they're typed, without the looks of Markdown
- The texts of the interface are in English only, as elsewhere in architecture projects
