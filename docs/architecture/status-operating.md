# What's done of running a server, and of the whole

For E04 to E09 and Z01. What each does is in [running a server](operating.md), [on a NAS](nas.md), [encryption](encryption.md) and [names and access](access.md).

    cargo test -p excalipanel-service --test operations --test encryption --test doors --test plans --test recap --test qualified --test reviewed_operating

| Ticket | Shown by | Pictures |
|---|---|---|
| E04 One server for one organization, and where it is | `operations`: `all_of_it_is_got_back_from_a_backup`, `a_backup_that_cant_be_used_is_told_of`, `who_gets_something_is_listed`, `a_server_for_one_organization`. By hand, with real containers: `service/tests/by-hand/nas.sh` | [470](screenshots/470-at-home.png), [471](screenshots/471-data.png), [478](screenshots/478-who-are-you.png), [479](screenshots/479-first-landscape.png), [480](screenshots/480-edited-from-home.png) |
| E05 Encryption | `encryption`: `nothing_is_written_in_plain_text`, `a_new_version_of_the_key_still_reads_and_restores`, `a_key_that_was_turned_off_stops_everything`, `it_goes_on_for_a_while_if_nobody_answers`, `what_is_there_gets_encrypted_and_back`, `a_new_data_key_can_be_cut_off`, `a_key_in_a_file`. By hand, with a real OpenBao: `service/tests/by-hand/openbao.sh` | |
| E06 Names and access | `doors`: `an_organization_is_at_its_own_name`, `links_and_keys_at_a_name`, `strangers_stay_strangers_at_a_name`, `a_name_goes_with_the_domain`, `from_elsewhere_there_is_nothing`, `only_named_proxies_are_believed`, `countries_are_kept_out`, `single_sign_on_at_a_name` | [472](screenshots/472-access.png), [476](screenshots/476-at-a-name.png) |
| E07 Announced updates and what there is to show | `operations`: `people_are_told_48_hours_before`, `an_update_can_be_gone_back_from`, `evidence_says_what_is_missing`. By hand, with the server as it was before this and as it is now: `service/tests/by-hand/update.sh` | [473](screenshots/473-this-server.png), [474](screenshots/474-an-update-is-planned.png) |
| E08 Plans | `plans`: `without_plans_there_is_nothing_of_them`, `whoever_sees_bills_sees_nothing_else_by_that`, `seats_are_counted`, `a_trial_ends_without_a_loss`, `paying_can_fail`, `nobody_is_kept_from_signing_in` | [475](screenshots/475-bills.png) |
| E09 A year | `recap`: `totals_are_those_of_the_year`, `only_for_whoever_wants_it` | [477](screenshots/477-a-year.png) |
| Z01 The whole | `qualified`: `every_way_in_gives_the_same_answer`, `what_there_is_is_written_down` | |
| The data in Postgres | `postgres`: `all_of_it_moves_there_and_back`, `a_connection_that_goes_takes_nothing_along`, `what_was_said_to_be_kept_is_there`, `only_one_server_at_a_time`, `texts_are_the_same_in_both`, `a_backup_is_a_file_that_can_be_gone_back_to`, and all other tests of the server as well, with `EXCALIPANEL_TEST_DATABASE`. By hand, with certificates and a restart of the database: `service/tests/by-hand/postgres.sh` | |

The pages are gone through in a real browser by `cargo test -p excalipanel-service --test browser -- --ignored pages_of_the_server`, which also made the pictures but for those of the NAS.

## The whole (Z01)

Two organizations that are made up, with links, programs, assistants, a name of its own, webhooks and the log sent on. The same seven things are asked for in fifteen ways:

| | look | change | take along | comments | who's here | decide | another organization's |
|---|---|---|---|---|---|---|---|
| Admin: app, own name | yes | yes | yes | yes | yes | yes | no |
| Editor: app, pages, own name | yes | yes | yes | yes | yes | no | no |
| Viewer: app, pages | yes | no | yes | yes | yes | no | no |
| Key: manages, writes, reads | yes | as an admin, an editor, a viewer | yes | yes | yes | only one that manages | no |
| An editor's assistant, a viewer's | yes | the editor's only | | | | | no |
| Whoever has a link | yes | | | no | | | |
| Somebody else's admin, nobody's member | no | no | no | no | no | no | |

Then an editor may only look, and it counts at once in all four ways that they have. They're taken out, links are turned off, and none of these gives anything. The server gets back from the backup of before, and the first table is right again, with every revision
as it was. In between two people work at once while the connection is cut, and a webhook and the log fail at first and miss nothing. [`capabilities.json`](capabilities.json) has what there is in this version and what isn't, and a test fails if somebody forgets it with the next one.

## After a review

Somebody who hadn't written it tried to break it, and found 28 things. All are mended, and what shows that is in `service/tests/reviewed_operating.rs` and `service/tests/by-hand/nas.sh`. No way was found from one organization to another. The worst were:

- A power cut at the wrong moment, while keys were changed or a backup was got back, could leave a database that nobody could open, or an empty one in its place. Now each is brought to an end by the next start. A test kills the program at eight moments while it encrypts everything anew
- Backups made after such a cut couldn't be opened, and nobody was told until they were tried out
- At home, somebody new whose address was the end of somebody else's, such as `ann@` after `joann@`, got the account of the other
- The server at home could read what makes the certificates that all computers there trust
- After encrypting, a plain copy from before the last update stayed
- A key that was turned off was only noticed once whatever else was being done was over
- A server that was reached by another name than its own stopped answering after the update, without anybody having set anything
- Seats, and up to 13 days, could be had without paying

## Not shown, or not as asked

- **E04, "restore inside the chosen test region":** the restore is within the folder of the server, and in another folder that stands for another computer. Where on earth that is, no program can show
- **E05:** no key for each organization on a server that several share. Whoever wants the key itself gets a server
- **E06, "managed certificates":** the server tells a proxy for which names to get them. That Caddy does was tried with its own certificate at home, and not with a real domain
- **E08:** play money only. There's nothing that takes real one
- Not tried: a real NAS, ARM, many people at once, HashiCorp Vault, and a real file of countries
