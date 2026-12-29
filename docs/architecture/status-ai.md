# What's done of AI and agents

What each does is in [AI in the app](ai.md), [agents](agents.md) and [import](exchange.md#c4-diagrams-of-mermaid). The tests marked T are in
`tests/architecture_tools.rs`, and those marked A in `tests/architecture_ai.rs`. Both work the real app. Services are small ones within the
tests; nothing was ever sent to a real one. To make the pictures again:

    EXCALIPANEL_SHOTS=$PWD/docs/architecture/screenshots cargo test --test architecture_ai --test architecture_tools

| Ticket | Shown by | Pictures |
|---|---|---|
| A01 Control AI use | A `nothing_is_sent_unless_its_on`, `private_things_stay_here`, `local_means_local`, `losing_a_key_loses_nothing_else`; `ai::tests`: `questions_are_sent_as_they_are_shown`, `a_key_isnt_repeated`, `addresses_of_this_computer_are_told_apart` | [210](screenshots/210-ai-is-off.png) to [213](screenshots/213-lost-key.png) |
| A02 Suggest texts | A `suggestions_are_taken_over_one_by_one`, `connections_and_diagrams_are_described`, `odd_suggestions_are_no_use` | [214](screenshots/214-failed.png) to [216](screenshots/216-one-taken-over.png) |
| A03 Explain | A `statements_lead_to_the_model`, `lonely_things_stay_lonely`, `a_domain_is_left_out` | [217](screenshots/217-explained.png) to [219](screenshots/219-without-payments.png) |
| A04 Read tools | T `models_are_read_whatever_is_in_front`, `how_things_are_now_is_what_counts`, `the_real_program_passes_them_on` | |
| A05 Write tools | T `without_leave_nothing_is_changed`, `changes_are_made_together`, `what_comes_with_a_change_is_told_first`, `how_things_are_now_is_what_counts`, `flows_arent_changed_while_theyre_told` | [200](screenshots/200-changed-by-an-app.png) |
| A06 Proposals from code | T `code_becomes_a_proposal`, `unclear_proposals_wait`, `the_workflow_is_a_prompt`, [workflow](agent-workflow.md) | [201](screenshots/201-proposal.png) to [203](screenshots/203-proposed-again.png), [207](screenshots/207-proposal-waits.png) |
| A07 Read a picture | A `a_picture_becomes_domains`, `unreadable_names_can_be_typed`, `readings_are_doubted`. The picture is drawn by the test | [220](screenshots/220-picture-to-send.png) to [223](screenshots/223-typed-in.png) |
| A08 Mermaid C4 | T `c4_diagrams_become_a_model`, `c4_mistakes_are_told`, `other_mermaid_stays_shapes` | [204](screenshots/204-import-c4.png) to [206](screenshots/206-c4-containers.png) |
| A09 Setup and safety | T `instructions_in_texts_do_nothing`, `the_real_program_passes_them_on`, [agents](agents.md) | |

## After a review

Somebody who hadn't written it looked for mistakes, and found 26, with a test for each in `tests/architecture_ai_reviewed.rs`. All are
mended. The worst were:

- `undo_model_change` and the `undo` of drawings worked without your leave. An app could also take back what you or another app had done,
  and saving over the file of another project replaced its model
- Paths with spaces in them, mail addresses in links, signs that nobody sees, and decisions that weren't made yet or were also about a
  domain that's left out went to the service
- What was found by its name was offered as new once it had another one, and what was left out came back. Something called like the
  system it's in stopped the whole list
- In C4, one name for two things could move something to another system without a word
- Some answers of a service, and long C4 code, stopped the window for minutes
- Apps changed things while you were typing at the side or playing a flow

`any_c4_can_be_tried`, `any_proposal_can_be_tried` and `any_change_can_be_tried` do random things a few thousand times each, and look at whether
what comes of it fits together. Looking next to what was found, some more was mended, with tests at the end of the same file: a file that
another program changed isn't written over, flows that tell of something in a domain that's left out aren't named, drawings have
their owner too, and what was decided about a list survives closing it. The list also isn't worked out anew for each picture on the screen.

## Not shown, or not as asked

- **No real AI was asked, and no AI app was connected.** How good explanations, suggestions and readings of pictures are isn't known. The
  answers in the tests are made up, and so is what the agent of A06 finds: a list in `tests/data/architecture/code/proposal.json`, written by hand
  for the folder next to it. The test checks that all of its evidence is really in those files
- **A01:** saving a key was tried with gnome-keyring, by `keys_are_kept_apart_and_only_sent_safely`. Losing the keyring wasn't: instead a
  key that can't be read is in the settings. That no proxy is used for this computer isn't tested either
- **A03:** the app checks what a statement refers to, not whether it's true
- **A04, A05:** no tool for models can read or change a version or a proposal, not even one that's named by its id. Those for drawings are
  about the tab in front, so they can change a proposal that's shown there
- **A05:** tools for drawings can't move or rename objects on a diagram any more unless changes are allowed. That was possible before,
  and would have been a way around the switch. Domains, teams, tags and technologies can't be changed by apps
- **A06:** that code isn't run is a rule for the AI app. This app never runs any, but can't keep the AI app from it. Quotes given as
  evidence aren't compared with the files
- **A07:** context maps with relations between domains that have no system in them get a system for each, as only objects can be connected
- **A08:** C4Dynamic and C4Deployment aren't read, nor are sprites, tags, and all that's about looks. It was checked with code written by hand
  from the documentation. The real Mermaid 13.0.0 draws the three files in `tests/data/architecture/c4` too. A connection whose words change is another one the next time
- **Windows**, as in the other phases: nothing of this was tried there
