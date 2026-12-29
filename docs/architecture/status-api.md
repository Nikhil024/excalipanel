# What's done of the API for other programs

What each does is in [For other programs](api.md) and the pages from there. The tests are in `service/tests`, and ask a real server over HTTP. The pictures of the pages are made by
`service/tests/browser/programs.cjs` and `webhooks.cjs`, those of the app by the tests themselves, and the ones of a terminal show what these programs really print
(`service/tests/browser/terminal.cjs`).

    cargo test -p excalipanel-service
    cargo test -p excalipanel-service --test v1_clients --test v1_hooks --test assessment -- --ignored

The second line needs Node, a JDK with Maven, and Python, and downloads packages.

| Ticket | Shown by | Pictures |
|---|---|---|
| I01 Contract | `v1`: `the_description_is_whole`, `answers_are_as_described`, `lists_come_in_pages`, `asking_twice_does_it_once`, `nothing_that_was_looked_at_is_left_out` | [411](screenshots/411-all-operations.png), [412](screenshots/412-one-operation.png) |
| I02 Keys | `v1`: `a_key_does_what_it_is_for`, `a_key_can_end`, `what_is_asked_for_is_counted`, `what_is_locked_stays_so` | [400](screenshots/400-settings-for-programs.png), [401](screenshots/401-a-new-key.png), [402](screenshots/402-shown-once.png), [403](screenshots/403-keys-and-their-use.png) |
| I03 Organizations | `v1_people`: `a_key_lists_what_it_is_for`, `people_are_invited_and_let_go`, `a_duplicate_is_for_the_same_people`, `a_copy_takes_keys_of_both`, `admins_are_for_people` | [417](screenshots/417-people-by-a-program.png) |
| I04 Model | `v1_model`: `a_connection_is_seen_from_both_ends`, `what_cannot_be_is_refused`, `an_object_becomes_another_kind`, `an_ai_only_suggests`, `without_an_ai_it_says_so` | [413](screenshots/413-made-by-a-program.png), [418](screenshots/418-the-model-by-hand.png) |
| I05 Diagrams, flows | `v1_diagrams`: `a_nested_step_that_was_moved_is_so_in_the_app`, `a_stale_patch_loses_nothing`, `thumbnails_are_what_the_app_draws` | [416](screenshots/416-a-step-that-was-moved.png) |
| I06 Tags, technologies, teams | `v1_labels`: `what_is_private_stays_so`, `a_team_owns_what_the_key_may_see`, `pictures_are_only_pictures` | [413](screenshots/413-made-by-a-program.png) |
| I07 Decisions, proposals, versions | `v1_history`: `a_proposal_is_merged_once`, `a_stale_merge_is_refused`, `an_accepted_decision_is_locked`, `a_version_stays_as_it_was` | [415](screenshots/415-a-proposal-from-a-program.png) |
| I08 Comments, links | `v1_discussions`: `a_program_comments_and_is_answered`, `others_get_at_nothing`, `a_link_ends_when_it_is_revoked` | [414](screenshots/414-a-question-from-a-program.png) |
| I09 History, numbers, search | `v1_logs`: `counts_are_those_of_the_overview`, `nothing_is_told_of_elsewhere` | [419](screenshots/419-history-and-numbers.png) |
| I10 Imports, exports | `v1_jobs`: `the_same_import_changes_the_model_once`, `an_import_that_fails_leaves_nothing`, `rights_are_looked_at_before_a_result_is_given`, `jobs_go_on_after_a_restart` | [420](screenshots/420-a-picture-from-a-job.png) |
| I11 Pipelines | `v1_sync`: `the_second_time_there_is_nothing_to_do`, `what_is_wrong_is_said_plainly`, `the_examples_work` | [421](screenshots/421-in-a-pipeline.png) |
| I12, I13 Clients | `v1_clients`: `typescript_goes_on_the_tour`, `java_goes_on_the_tour`, `they_go_by_the_description` | [422](screenshots/422-both-clients.png) |
| I14 Webhooks | `v1_hooks`: `one_that_is_off_gets_nothing`, `an_admin_manages_them_by_page_and_by_key`, `it_never_leads_inside`, `a_name_that_changes_does_not_help` | [407](screenshots/407-a-new-webhook.png), [408](screenshots/408-webhooks.png), [410](screenshots/410-webhooks-on-a-phone.png) |
| I15 Signed events | `v1_hooks`: `each_change_is_told_and_signed`, `what_fails_is_not_told`, `it_is_tried_again_as_the_same_event`, `nothing_is_lost_and_nothing_is_made_up`, `libraries_can_tell` | [409](screenshots/409-what-was-sent.png) |
| I16 More events | `v1_hooks`: `there_is_an_example_of_each`, `service/tests/data/events`. [What each has](api-events.md) | |
| I17 Assistants | `assistants`: `reading_isnt_changing`, `changes_are_careful`, `a_proposal_changes_nothing_yet`, `a_code_does_once`; the official client by `programs.cjs` | [404](screenshots/404-letting-an-assistant-in.png), [405](screenshots/405-on-a-phone.png), [406](screenshots/406-what-somebody-let-in.png), [423](screenshots/423-assistants-connect.png) |
| I18 Security assessment | `assessment`. [The mapping](api-assessment.md) | [424](screenshots/424-for-an-assessment.png) |

## After two reviews

Two who hadn't written it tried to break it, and found 36 things. All are mended, and what shows that is in `reviewed_api` and `reviewed_programs`. The worst were:

- A key that only reads could stop the server for everybody, with a small file to import or a huge shape on a diagram
- A small picture of a diagram could show an image of another organization, if both had the same drawing and the same id for it
- What an assistant had shown for a proposal could be confirmed for how things are now
- Assistants that somebody had let in came back with them, long after they had been taken out
- An `Idempotency-Key` that was used again after a day did nothing, and said it had
- A stale change could take lines of others along without a word

## Not shown, or not as asked

- **Nothing ran outside of a test computer.** No webhook went over the internet, the examples for GitHub and GitLab were only run command by command, and the image wasn't built
- **I04:** suggestions were tried with a made-up service, and no real AI
- **I12, I13:** the clients are built from the repository. Publishing them takes an account of whoever owns their names
- **I16:** the index of the other vendor can't be reached from where this was written, so what its events are is provisional
- **I17:** of the products in the list only Claude Code was connected, with a key. Copilot Studio needs an account and a server on the web
- **I18:** no vendor was asked, so whether one accepts it is open
- **Not the same as that API:** addresses and contents are other ones. What there's no equivalent of is in [the list](api/operations.csv), with the reason
