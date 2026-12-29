# What's done of shared landscapes

What it does is in [shared landscapes in the app](working-together.md) and [sharing](sharing.md). Tests of the server alone are in `service/tests`. The
tests in `service/tests/together.rs`, marked with T, work the real app with mouse and keyboard, two at a time, against the real server over a
connection that they cut. To make the pictures again:

    EXCALIPANEL_SHOTS=../docs/architecture/screenshots cargo test -p excalipanel-service --test together

| Ticket | Shown by | Pictures |
|---|---|---|
| C01 Contract | [sharing](sharing.md), checked by all tests below | |
| C02 Service | `it_starts_again_as_it_was` and `backups_are_whole` in `service/tests/landscapes.rs`, `service/Dockerfile` | |
| C03 Sign-in | `service/tests/identity.rs`; T `two_people_work_on_one_diagram`, `nothing_is_left_of_another_account` | [370](screenshots/370-sign-in.png), [371](screenshots/371-in-the-browser.png) |
| C13 Changes of several people | T `two_people_work_on_one_diagram`, `pictures_go_along`; `copies_end_up_the_same`, `undo_leaves_others_alone`, `what_is_gone_stays_gone` in `tests/architecture_shared.rs` | [376](screenshots/376-put-aside.png) |
| C14 Who is where | T `cursors_of_others` | [373](screenshots/373-somebody-else.png) |
| C15 Without a connection | T `work_goes_on_without_a_connection`, `lost_answers_do_nothing_twice`, `rights_are_asked_for_again` | [374](screenshots/374-not-connected.png), [375](screenshots/375-only-to-look.png) |
| C20 Publishing and copies | T `a_file_is_published` | [377](screenshots/377-publish.png) |
| C21 All of it | T `checkout_together`, `rights_are_asked_for_again`, `ai_only_where_the_organization_lets_it` | [379](screenshots/379-a-landscape-of-two.png) |
