# What's done of links and the web

What each does is in [links](links.md). The tests are in `service/tests/links.rs`, and in `service/tests/viewer.rs`, marked with V. All of them ask a real server
over HTTP. Those marked with B are done in Chromium, by `service/tests/browser/look.cjs`, which also makes the pictures:

    cargo test -p excalipanel-service
    EXCALIPANEL_SHOTS=docs/architecture/screenshots cargo test -p excalipanel-service --test browser -- --ignored

| Ticket | Shown by | Pictures |
|---|---|---|
| S01 Viewer | V `the_page_is_for_anybody`, `pictures_are_those_of_the_app`, `texts_stay_texts`, `being_signed_in_makes_no_difference`, `flows_are_told_as_in_the_app`, `filters_do_as_in_the_app`; B moving, looking into things, searching, filters, flows, keyboard, dark, phone, and the app's own picture laid over it | [300](screenshots/300-a-link.png), [301](screenshots/301-an-object.png), [302](screenshots/302-filters.png), [304](screenshots/304-a-choice.png), [305](screenshots/305-parallel-paths.png), [306](screenshots/306-with-the-keyboard.png), [307](screenshots/307-in-the-dark.png), [308](screenshots/308-on-a-phone.png), [309](screenshots/309-an-object-on-a-phone.png), [310](screenshots/310-the-tree-on-a-phone.png), [311](screenshots/311-a-flow-on-a-phone.png) |
| S02 Live links | `only_those_who_may_share_have_to_do_with_links`, `a_link_follows_what_changes`, `revoking_closes_everything`, `an_organization_turns_links_off`, `an_address_is_shown_once`, `a_link_can_end`, `links_outlast_a_restart`, `odd_links_arent_made`; B a rename that arrives, and revoking | [316](screenshots/316-revoked.png) |
| S03 The view | V `each_kind_of_link_has_its_part`, `a_diagram_by_itself_leads_nowhere`, `going_into_things_has_to_be_wanted`, `an_address_begins_where_its_meant_to`, `a_part_that_is_deleted_is_gone`; B a flow at its step, and a view passed on | [303](screenshots/303-a-flow-at-a-step.png), [312](screenshots/312-only-a-diagram.png), [313](screenshots/313-only-an-object.png) |
| S04 Versions, proposals | `a_version_stays_as_it_is`, `a_proposal_is_shown_while_its_open`; B the labels | [314](screenshots/314-a-version.png), [315](screenshots/315-a-proposal.png) |
| S05 Passwords | `a_password_comes_first`, `tries_are_limited`, `passwords_are_nowhere`; V `nothing_gets_out_before_a_password`; B entering one until it's changed | [317](screenshots/317-a-password.png) |
| S06 In other pages | `only_allowed_pages_have_it_in_a_frame`; B a flow and a password in a page of another address, one that isn't allowed, and the code to copy | [318](screenshots/318-in-a-page.png), [319](screenshots/319-a-flow-in-a-page.png), [320](screenshots/320-in-a-narrow-page.png), [321](screenshots/321-a-password-in-a-page.png), [322](screenshots/322-to-pass-on.png) |
| S07 EventCatalog | By hand with the real one, `service/tests/browser/eventcatalog.cjs`. [What was tried](../../service/examples/eventcatalog/README.md) | [323](screenshots/323-in-eventcatalog.png), [324](screenshots/324-played-in-eventcatalog.png), [325](screenshots/325-narrow-in-eventcatalog.png), [326](screenshots/326-revoked-in-eventcatalog.png) |
| S08 Isolation | V `secrets_make_no_difference`, `nothing_private_gets_out`, `nothing_gets_out_before_a_password`, `images_are_only_what_is_seen`, `ids_are_of_one_link_only` | |

## How S08 is shown

Pictures have their texts as lines, so looking for words in them proves nothing. That's why there are two ways:

- **The same with and without.** One landscape has a secret in every place that no link shows: unknown fields of every record, handles, external ids,
  private links, decisions, versions, proposals, the journal, notes in images, what's drawn but deleted or clear, custom data, closed frames, names of roots, and tags and
  teams that nothing has. Another has none of it. For 11 kinds of links, what's sent and every picture, light and dark, is the same for both to the last sign
- **Every address, searched.** 14 kinds of links to that landscape, each asked for the pages, the model, all pictures, addresses that aren't there, and ids of records,
  images, versions and another landscape. That's done fresh, signed in as an admin, and with made-up sessions. No answer and no header has any of the words, the real
  ids, or the names of people and of the organization. The same goes for the events while others change, comment and move about, and for all of it once the link is
  revoked

If a field is added to what's sent, `ids_are_of_one_link_only` fails until somebody has listed it.

The data is made up, and so are the people.

## After a review

Somebody who hadn't written it tried to get more out of a link than it shows, and to overload the server with one. That found 12 things, which are all mended. What shows
that is in `service/tests/reviewed_links.rs`. The worst were:

- With many visitors, each worked out all of the landscape again after every change, and members had to wait. Now it's done once for all, and visitors only
  get a part of the server
- A key or an address in a drawn text wasn't taken out if a line break went through it
- Images kept what a frame hides, what was rubbed out of them, and small copies that cameras put in

## Not shown, or not as asked

- **S06: Confluence, Notion, Miro and SharePoint weren't tried.** The notes on these are from what they're known to do
- S06: tried in Chromium only. Firefox and Safari weren't, and neither was a real browser that blocks cookies of others. None are used, so there's nothing to block. If a
  browser also refuses a frame its own storage, the password is asked for again after loading
- S07: EventCatalog 5.25.1 as static pages. Not its server mode, and no other program
- S02: links are made and revoked in the app ([388](screenshots/388-new-link.png), [389](screenshots/389-its-address.png), `links_for_others_are_made` in
  `service/tests/together.rs`), and not on the pages of the server. An address can't be copied later, as nobody has it any more. It takes a new one
- S02: turning links on again brings back those that weren't revoked. Whoever wants them gone has to revoke them, which can be done all at once for a landscape,
  but not for a whole organization
- S02: who made or revoked a link isn't in a history. The list has who made it, while it's there
- S03: a search is in the browser, in what was sent to it. There's nothing on the server to ask
- S05: the tries are counted in memory, so a restart forgets them. What a request says of where it comes from only counts if it came
  through this computer or a network of one's own, as from a proxy. If such a proxy doesn't say it, all count as one address
- S01: a link sends all that it shows at once, but for pictures. With 10,000 objects that's 8 MB before it's packed. Pictures have each letter as lines,
  so one with 1,000 objects is 58 MB before it's packed, which a phone can't show well. See below
- S01: texts on a diagram can't be selected or found with the browser, as they're lines. Screen readers get the names from the layer above it. That was checked by the names
  and the order of the focus, not with a screen reader
- S01: vector images are sent as dots of up to 2,048 in width. Fonts in them have to be on the server, or their texts are missing
- S01: names of connections can't be hidden while a flow is told, which the app can do. Filters that are kept over diagrams aren't there either: all of them are
- S08: hosted exports were in the ticket. A link has none, so there's nothing to leak
- What's a secret only by what it means can't be told. A name such as "Project Falcon" is shown, and an address within your own network is too

## How long it takes

With `how_long_it_takes` in `service/tests/viewer.rs`, optimised, on a computer with 4 slow cores that others used too:

| | 1,000 objects | 10,000 objects |
|---|---|---|
| Making all that a link shows | 0.05 s, 0.9 MB | 0.4 s, 8.4 MB |
| Drawing its largest diagram | 1 s, 439 objects, 25 MB | 2.3 s, 1,000 objects, 57 MB |

That's done once after each change for each link that somebody uses, and kept for the next. Both are packed on the way.
