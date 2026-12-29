# What's done of history, versions, proposals and decisions

What each does is in [history](history.md). The tests are in `tests/architecture_versions.rs`, which works the real app, and in
`tests/architecture_history.rs`, marked with M. To make the pictures again:

    EXCALIPANEL_SHOTS=docs/architecture/screenshots cargo test --test architecture_versions

| Ticket | Shown by | Pictures |
|---|---|---|
| V01 Journal | `versions_can_only_be_looked_at`; M `changes_are_noted_with_what_they_touched` | [151](screenshots/151-history.png), [154](screenshots/154-history-of-an-object.png) |
| V02 Versions | The same; M `versions_stay_as_they_were` | [150](screenshots/150-keep-a-version.png), [152](screenshots/152-a-version.png), [153](screenshots/153-looking-at-a-version.png) |
| V03 Going back | `it_goes_back_with_a_reason`; M `going_back_loses_nothing` | [155](screenshots/155-going-back.png) |
| V04 Once a week | `versions_by_themselves_and_of_a_part`; M `versions_are_kept_by_themselves_once_a_week` | [156](screenshots/156-once-a-week.png) |
| V05 A part | The same; M `a_part_can_be_compared` | [157](screenshots/157-only-a-part.png) |
| V06 Proposals | `a_proposal_is_drawn_up`; M `drafts_keep_to_themselves` | [158](screenshots/158-new-proposal.png), [159](screenshots/159-a-proposal.png) |
| V07 What a proposal changes | `a_proposal_is_drawn_up` | [160](screenshots/160-before-it.png), [161](screenshots/161-what-it-changes.png) |
| V08 The list of proposals | `proposals_are_put_aside`; M `drafts_are_archived_and_deleted` | [164](screenshots/164-merged.png) |
| V09 Three-way merge | `a_proposal_is_merged`; M `only_what_both_changed_is_asked_about`, `what_was_deleted_is_asked_about_too`, `decisions_meet_in_a_merge` | [162](screenshots/162-merging.png) |
| V10 Merging once | `a_proposal_is_merged`; M `a_draft_is_merged_once` | [163](screenshots/163-decided.png) |
| V11 Exports of these | `versions_and_proposals_are_given_to_others` | [168](screenshots/168-export-a-version.png), [169](screenshots/169-a-proposal-as-png.png) |
| R01 Decisions | `decisions_are_written_and_kept`; M `what_was_decided_stays` | [165](screenshots/165-a-decision.png), [166](screenshots/166-decided-for-good.png) |
| R02 What they're about | `decisions_are_written_and_kept` | [165](screenshots/165-a-decision.png), [167](screenshots/167-decisions.png) |
| R03 Decisions elsewhere | `decisions_go_along`; `landscapes_are_copied` in `tests/architecture_landscapes.rs` | |

## After a review

Somebody who hadn't written it looked for mistakes, and found 23. All are mended, with a test for each in
`tests/architecture_history_reviewed.rs`. The worst were:

- Many merges couldn't be finished, as a conflict had no choice that settled it. `any_two_changes_can_be_merged` now does random
  things to both sides, and decides each merge in five ways. 18,000 of these were tried, and 2,000 are part of the test
- Context, decision and notes of a decision lost their lines
- The weekly version was written over what somebody else had saved to the same file
- A merge could accept a text that nobody had accepted, and secrets could get into the history by some ways

Meant as it is: taking back all changes since the last save counts as saved, though the history has two entries more.

## Not shown, or not as asked

- V03: going back with only a part isn't there. The ticket V05 allows to leave it out if that's said, which it is in the window
- V04 goes by the time zone of the computer. There's none to choose, and nothing happens while the app is closed
- V01: the name of who changed something is what they typed. Nobody checks it without a service with accounts
- V04: if the clock was once years ahead, no version is made until that day. Switching it off and on again mends that
- V02 and V10 are about one file on one computer. Two people with a copy of it each have a history of their own
