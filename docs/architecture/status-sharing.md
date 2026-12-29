# What's done of shared landscapes

What it does is in [shared landscapes in the app](working-together.md) and [sharing](sharing.md). Tests of the server alone are in `service/tests`. The
tests in `service/tests/together.rs` and `service/tests/talk.rs`, marked with T, work the real app with mouse and keyboard, two at a time, against the
real server over a connection that they cut. S are the ones in `service/tests/landscapes.rs`. To make the pictures again:

    EXCALIPANEL_SHOTS=../docs/architecture/screenshots cargo test -p excalipanel-service --test together --test talk

| Ticket | Shown by | Pictures |
|---|---|---|
| C01 Contract | [sharing](sharing.md), checked by all tests below | |
| C02 Service | S `whatever_is_kept_is_there_after_a_restart`, `a_change_that_cant_be_kept_never_was` | |
| C03 Sign-in | `service/tests/identity.rs`; T `two_people_work_on_one_diagram`, `nothing_is_left_of_another_account` | [370](screenshots/370-sign-in.png), [371](screenshots/371-in-the-browser.png) |
| C04 Organizations | S `organizations_are_apart` | |
| C05 Rights | S `the_table_of_rights`, `rights_hold_for_every_way_in`, `rights_are_taken_away_at_once` | |
| C09 Only owners change it | S `only_owners_change_what_is_locked`; T `locked_things_are_shown_as_such` | [378](screenshots/378-locked.png) |
| C10 Edges of that | S `only_owners_change_what_is_locked`, with [what was decided](sharing.md#what-a-lock-is-about) | |
| C12 The same for all | S `two_people_change_one_landscape`, `what_was_missed_is_told`, `many_at_once`, `images_are_sent_first` | |
| C13 Changes of several people | T `two_people_work_on_one_diagram`, `pictures_go_along`; `copies_end_up_the_same`, `undo_leaves_others_alone`, `what_is_gone_stays_gone` in `tests/architecture_shared.rs` | [376](screenshots/376-put-aside.png) |
| C14 Who is where | T `cursors_of_others` | [373](screenshots/373-somebody-else.png) |
| C15 Without a connection | T `work_goes_on_without_a_connection`, `lost_answers_do_nothing_twice`, `rights_are_asked_for_again` | [374](screenshots/374-not-connected.png), [375](screenshots/375-only-to-look.png) |
| C16 Weekly versions | S `weekly_versions_are_made_once`, `going_back_is_all_or_nothing` | |
| C19 Backups | S `any_moment_can_be_made_again` | |
| C20 Publishing and copies | T `a_file_is_published` | [377](screenshots/377-publish.png) |
| C21 All of it | T `checkout_together`, `rights_are_asked_for_again`, `ai_only_where_the_organization_lets_it` | [379](screenshots/379-a-landscape-of-two.png) |
| N01 Comments | T `a_question_is_asked_and_settled`; `a_viewer_comments_but_changes_nothing`, `odd_comments_are_refused` in `service/tests/comments.rs` | [380](screenshots/380-where-a-comment-goes.png), [383](screenshots/383-a-thread.png) |
| N02 Settling them | The same, `threads_are_settled_and_deleted` | [384](screenshots/384-comments.png) |
| N03 Who hears of it | The same, `people_are_told_once`, `waiting_mail_is_taken_back` | [381](screenshots/381-mention-somebody.png), [382](screenshots/382-for-you.png) |
| N04 Health check | T `a_landscape_gets_better` | [385](screenshots/385-health-check.png) |
| N05 Apart from versions | T `proposals_are_talked_about_by_themselves`; `talk_is_apart_from_the_landscape` | [386](screenshots/386-what-it-was-on-is-gone.png) |

C06, C07, C08, C11, C17 and C18 are in [organizations](status-organizations.md), and S01 to S08 in [the web viewer](status-web.md). C22,
editing in a browser, is only for if you want that: nothing was made for it. The web viewer shows, and the app edits.

## After a review

Somebody who hadn't written it looked for mistakes in the server and the app, and found 22, most with a test that failed. All are mended. Those tests are in
`service/tests/reviewed.rs`, and `copies_end_up_the_same` now also has lost answers and reloads in between. The worst were:

- Undoing something that one made also deleted what others had put into it since
- If an answer got lost and then all of it was loaded again, nothing was sent any more
- After the server was put back from a backup, copies in the app could go on without what came next, and say that all is well
- Publishing cleaned the model but not the names and notes of versions and proposals, nor who made decisions
- An invitation by somebody who lost their own access could still be accepted
- One damaged landscape kept the server from making backups at all

## Not shown, or not as asked

- No real identity provider, mail server or proxy was used. The tests have an identity provider of their own that speaks OpenID Connect, and a mailbox
- The server wasn't put anywhere. How it does with many people at once wasn't measured
- C14: whether others see where one is is a setting of the app, for all landscapes
- C15: comments aren't queued without a connection. What was written stays in its box, and says that it isn't sent
- C20: which team becomes which goes by the name. Whoever published it is noted as its maker, and the names in its old history stay behind
