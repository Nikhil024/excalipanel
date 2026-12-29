# What's done of single sign-on and the audit log

What each does is in [single sign-on](single-sign-on.md) and [the audit log](audit-log.md). The tests are in `service/tests/sso.rs` and `service/tests/audit.rs`, and ask a real server over HTTP:

    cargo test -p excalipanel-service --test sso --test audit

| Ticket | Shown by | Pictures |
|---|---|---|
| E01 SAML | `sso`: `people_come_in_by_the_provider_of_their_company`, `answers_that_arent_for_this_are_refused`, `a_provider_only_counts_in_its_organization`, `it_can_be_needed_and_nobody_is_locked_out`, `certificates_are_renewed`, `metadata_is_looked_up_each_day`, `groups_decide_who_may_do_what`, `assistants_go_with_their_person`, `the_app_signs_in_the_same_way`, `turning_it_off_leaves_nobody_behind`, `metadata_goes_both_ways` | [430](screenshots/430-single-sign-on.png), [431](screenshots/431-it-works.png), [432](screenshots/432-in-use.png), [433](screenshots/433-need-it.png), [434](screenshots/434-how-to-sign-in.png), [435](screenshots/435-in-by-it.png), [436](screenshots/436-another-domain.png), [437](screenshots/437-once-more.png) |
| E02 Links | `sso`: `links_can_need_a_sign_in` | [440](screenshots/440-links-need-it.png), [441](screenshots/441-a-link-asks.png), [442](screenshots/442-a-guest.png) |
| E03 The log | `audit`: `the_log_says_what_somebody_did`, `all_kinds_of_things_are_noted`, `others_dont_see_it`, `secrets_are_never_in_it`, `it_can_be_searched_and_is_forgotten_in_time`, `nothing_that_can_be_asked_for_is_forgotten` | [450](screenshots/450-audit-log.png), [451](screenshots/451-who-signed-in.png), [452](screenshots/452-on-a-phone.png) |
| E10 Sending it on | `audit`: `the_log_gets_to_where_its_collected`, `streams_are_apart_and_looked_after` | [453](screenshots/453-sent-on.png) |

The pictures are the real pages against the real server, with a **real Keycloak 26.8** as the identity provider: it was set up by its metadata, and people signed in at its own page.
It was tried by hand and isn't among the tests, as it needs a JDK and 170 MB.

## How the four were tried

- **E01, "sign in, reject an unrelated domain, renew a certificate, recover without locking out administrators":** with the provider of the tests and with Keycloak. The tests also send 15 kinds of answers that are wrong in one thing each, and 9 where something
  is wrapped around a real one or changed in it
- **E02, "an approved guest sees only the shared scope and gains no membership":** the numbers of accounts, members and sessions are the same before and after. Every address of a link refuses somebody who isn't approved, and a session from before
- **E03, "reconcile a scripted session with the log":** a sign-in, looking, two changes, an export, something that's refused, and signing out are in it, in this order and with nothing else. Each revision of a landscape has one entry. No secret that the
  test uses is in the page, the table or the database. `nothing_that_can_be_asked_for_is_forgotten` reads all addresses out of the source and the description of the API, and fails if one is added that the log doesn't know
- **E10, "no missing ids after a failure":** the other side fails, the server ends while it's sending, and in the end the numbers have no hole. What two organizations send never has a word of the other

## Not shown, or not as asked

- **Entra ID, Okta and Google weren't tried.** Each needs an account there. What's written on how to set them up is from what they say themselves
- **Splunk, Sentinel and the like weren't tried** either. What's sent is plain JSON with a signature
- **No SCIM**, and no signing out at the provider. Both are in [what isn't there](single-sign-on.md#not-there)
- The address that somebody comes from is what the proxy says. Without a proxy that says it, it's `unknown`
