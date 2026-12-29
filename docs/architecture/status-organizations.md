# What's done of organizations

What each does is in [organizations](organizations.md), and what the server promises in [sharing](sharing.md). The tests are in `service/tests`, and
ask a real server over HTTP. The identity provider, the DNS and nearly all mail in them are made up by the tests. The pictures are of the real pages
in Chromium, with a server from `a_server_to_look_at` in `pages.rs`.

    cargo test -p excalipanel-service

| Ticket | Shown by | Pictures |
|---|---|---|
| C06 Invite and manage users | `people.rs`: `an_invitation_works_once_for_its_address`, `why_an_invitation_doesnt_work`, `nobody_gives_more_than_they_have`, `an_invitation_is_raced_for`, `people_are_found`, `without_mail_its_passed_on_by_hand`, `mail_is_sent_once`, `a_mail_server_gets_it` | [343](screenshots/343-invitations.png), [344](screenshots/344-people.png), [347](screenshots/347-an-invitation.png), [348](screenshots/348-for-another-address.png) |
| C07 Joining and first steps | `people.rs`: `colleagues_ask_to_join`, `only_the_very_same_domain_counts`, `a_domain_is_looked_at_again`, `first_steps_go_away` | [349](screenshots/349-first-steps.png), [350](screenshots/350-settings.png), [351](screenshots/351-requests.png) |
| C08 Teams | `teams.rs`: `viewers_find_owners_and_change_nothing`, `members_open_locks`, `a_team_has_one_name`, `removal_is_shown_first` | [345](screenshots/345-teams.png), [346](screenshots/346-delete-a-team.png) |
| C11 Copy between organizations | `copies.rs`: `only_admins_of_both_can`, `a_copy_is_on_its_own` | [352](screenshots/352-before-copying.png) |
| C17 Activity | `activity.rs`: `a_second_viewer_only_adds_views`, `days_are_as_in_the_app`, `restricted_things_are_in_no_ranking` | [342](screenshots/342-landscapes.png) |
| C18 AI and technologies | `library.rs`: `ai_is_as_the_organization_says`, `technologies_are_private_until_they_are_taken`, `deleting_takes_nothing_from_others`, `pictures_are_made_safe` | [353](screenshots/353-propose.png) to [355](screenshots/355-technologies.png) |
| Pages | `pages.rs`: `pages_are_only_from_here`, `a_page_knows_little_before_signing_in`, `signing_in_fails_with_a_page`, `changes_need_the_header` | [340](screenshots/340-not-signed-in.png), [341](screenshots/341-first-page.png), [356](screenshots/356-open-in-the-app.png), [357](screenshots/357-sessions.png), [358](screenshots/358-dark.png), [359](screenshots/359-phone-people.png), [360](screenshots/360-phone.png) |

## Not shown, or not as asked

- **No real mail server or identity provider was asked.** A small mail server within the tests takes a message without encryption. Encrypted
  sending, signing in there, and how mails look in mail programs weren't tried
- **The DNS was asked once by hand**, with the real program, for a record that isn't there. That one is found if it's there is only shown with
  the made-up DNS of the tests
- **The app's side isn't in here.** It has to ask whether AI is allowed, tell what's opened, offer the technologies and teams of the organization, and
  know links that begin with `excalipanel://`. Until it does, **Open in the app** does nothing, views aren't counted, and AI isn't held back
- **C06:** mail is sent once, but if the server is killed in the very moment that it's sending one, that one goes out again. Both have the same
  `Message-ID`
- **C07:** an address is confirmed when somebody signs in. A session lasts up to 30 days, so somebody who lost their address in between can still
  join with it until then. The first step, getting the app, counts as done once something was opened with it, as nothing else tells
- **C08:** teams that a landscape had before it was published are only of that landscape. Nothing maps them to those of the organization by itself. A
  removal shows at most 200 objects for each landscape. Proposals keep a deleted team until they're merged
- **C11:** names, texts and pictures are only looked through for what looks like an address, a key or a link that lets somebody in. Teams can't be
  mapped to those of the other organization: owners have to be chosen again there
- **C17:** views are only as good as what the app tells. Who looked is shown to admins only, others see how many. Changes are of diagrams and flows, as in
  the app: a new name of an object isn't a change of the diagrams that it's on. The page filters by landscape, and only the request also by domain
- **C18:** the server can only say whether AI is allowed. It can't see whether somebody uses it anyway. SVGs with filters or patterns are refused, though
  most of these would be harmless
- **Pages:** looked at in Chromium only, on Linux. The keyboard was tried, a screen reader wasn't. They're in English only
