# The second backlog

What's asked for after the [first one](status.md): accounts and PostgreSQL for the server, all of C4, motion, what IcePanel has and this hasn't, and what Archyl has.
Both products were compared with the code of this one in December 2026, by what they say in public. Nothing of theirs was opened, taken apart or copied: their terms don't allow that, and
it isn't needed. The behaviour is described here in other words, and is built and drawn anew.

**State:** done, being made, next, later, or not. Each one that's done has its tests and pictures named in the document that it links to.

## Phase 6

| | What | State |
|---|---|---|
| P01 | [Accounts with a password](accounts.md), without an identity provider | done |
| P02 | [PostgreSQL](postgres.md) in place of the file, if that's wanted. Moving there and back | done |
| P03 | [C4](c4.md): system landscape, code, deployment with environments, dynamic and sequence diagrams, kinds of apps and stores, a key | done |
| P04 | [Motion](motion.md): connections that drift, soft focus, gliding, flows that play by themselves, a time-lapse of versions | done |

### What IcePanel has and this hadn't

About 450 things that its documentation says were looked for. About 400 were here. These weren't, or only partly. The tests are in `tests/architecture_gaps.rs`, and those with a server
in `service/tests/gaps.rs`:

| | What | State |
|---|---|---|
| G01 | The shape of new lines that an admin sets is what new lines get. It was kept, and nothing used it | done |
| G02 | An object of another domain says on the diagram which one that is | done: [how](guide.md#objects), `others_say_which_domain_they_are_of` |
| G03 | Round buttons at the edges of an object, to draw a connection from there | done: [how](guide.md#connections), `a_line_begins_beside_an_object` |
| G04 | Pointing at the mark for going in lists the diagrams in there | done: [how](guide.md#going-into-things), `the_diagrams_inside_are_listed_at_the_mark` |
| G05 | The connections of an object at its side: direct, lower, in and out | done: [how](guide.md#the-side), `the_connections_of_an_object_are_at_its_side` |
| G06 | Sender and receiver can be changed at the side, also of a connection that's on no diagram | done: [how](guide.md#the-side), `the_ends_of_a_connection_are_chosen_at_its_side` |
| G07 | The dependencies of a queue or topic have what goes through it | done: [how](guide.md#finding-things), `a_queue_has_what_goes_through_it` |
| G08 | What's known of a dependency can be changed where it's shown | done: [how](guide.md#finding-things), `a_queue_has_what_goes_through_it` |
| G09 | The list for adding objects can be narrowed: on this diagram, inside of this, other domains | done: [how](guide.md#objects), `others_say_which_domain_they_are_of` |
| G10 | Diagrams that were seen or changed last, in the menu on a diagram | done: [how](guide.md#going-into-things), `the_menu_on_a_diagram_leads_on` |
| G11 | A diagram's own menu makes a copy of it, moves it, and says when it was changed | done: [how](guide.md#going-into-things), `the_menu_on_a_diagram_leads_on` |
| G12 | Another click on the name of what's selected renames it | done: [how](guide.md#the-side), `another_click_on_the_name_renames` |
| G13 | The short text says when it gets too long for a diagram | done: [how](guide.md#the-side), `a_caption_says_when_it_is_too_long` |
| G14 | Objects in order of their tags | done: [how](inventory.md#finding-things), `the_table_of_objects_goes_by_tags_and_keys` |
| G15, G16 | Diagrams and flows in order of who worked on them, and of how often they were seen and changed in a time | done: [how](guide.md#by-use-and-people), `diagrams_and_flows_go_by_use_and_people` |
| G17 | A flow is copied as text, PlantUML or Mermaid from the list | done: [how](flows.md#all-flows), `diagrams_and_flows_go_by_use_and_people` |
| G18 | What's pinned is so for everybody on a shared landscape | done: [how](working-together.md#what-everybody-does), `pins_are_for_everybody` |
| G19 | What everybody saw and changed most is on the overview in the app | done: [how](working-together.md#what-everybody-does), `the_overview_has_what_everybody_did` |
| G20, G21, D05 | A number for how complete and how right a landscape is | done: [how](comments.md#two-numbers), `it_is_said_how_complete_and_how_right_it_is` |
| G22 | [Links to code are checked](code.md#links-that-lead-nowhere), and it's said when what they lead to is gone. Those on the web only if somebody asks for it | done |
| G23 | `Esc` and `Shift` in tables | done: [how](inventory.md#finding-things), `the_table_of_objects_goes_by_tags_and_keys` |
| G24 | What's selected in the model viewer can be changed there | done: [how](guide.md#finding-things), `the_model_viewer_changes_what_is_selected` |
| G25 | What a domain is about is in the list of domains | done: [how](guide.md#finding-things), `domains_say_what_they_are_about` |
| G26 | Tags and groups are made where they're used | done: [how](knowledge.md#tags), `tags_and_groups_are_made_where_they_are_used` |
| G28 | A technology has addresses for its documentation and its news as well | done: [how](knowledge.md#technologies), `technologies_have_addresses_and_a_place` |
| G29 | It asks when a technology is odd at that level | done: [how](knowledge.md#technologies), `technologies_have_addresses_and_a_place` |
| G30 | A technology is filled in [from its web page](knowledge.md#from-its-web-page) | done: `what_a_page_says_is_taken_over`, `a_technology_is_told_what_its_page_says` |
| G31 | The titles of all steps are on the diagram, if that's wanted | done: [how](flows.md#playing), `a_flow_has_titles_on_the_diagram_and_a_key` |
| G32 | A key goes from changing a flow to playing it and back | done: [how](flows.md#playing), `a_flow_has_titles_on_the_diagram_and_a_key` |
| G33, G34 | An import is offered where there's little yet, and at the tables | done: [how](exchange.md#where-theres-little-yet), `an_import_is_offered_and_has_its_technologies` |
| G35 | Files made with IcePanel's own instructions have their technologies and icons | done: [how](exchange.md#icepanel), `an_import_is_offered_and_has_its_technologies` |
| G36 | The server hands out the schema, for editors of YAML: [where](exchange.md) | done |
| G37, G38 | More columns in CSV: links, and more of both ends of a connection | done: [how](exchange.md#tables), `tables_say_more_at_their_end`, `links_to_objects_lead_there` |
| G39 | How many comments are open on a diagram, in its bar | done: [how](comments.md#on-a-diagram), `open_comments_are_counted_and_pinned_ones_are_read` |
| G40 | A pinned comment shows its text on the diagram | done: [how](comments.md#on-a-diagram), `open_comments_are_counted_and_pinned_ones_are_read` |
| G41 | A new link opens where whoever made it was looking | done: [how](links.md#making-and-revoking-them), `a_new_link_opens_where_its_maker_is` |
| G42, G43 | The people of a team at an object, and inviting somebody from a landscape | done: [how](working-together.md#people-of-a-team), `teams_have_people_and_others_are_invited` |
| G44 | Somebody who isn't an admin can look after bills | done |
| G45 | People are filtered by more than their name | done |
| G46 | A shared landscape is copied within its organization with one button | done |
| G47 | Suggested texts also work in the browser | done: [how](ai.md#in-the-browser), `a_page_may_ask_one_service_at_most`, and `texts by a service of ones own` in a browser |
| G48 | [A skill and a hook](../../service/examples/agents/README.md) to install for coding agents | done, and not tried in Claude Code itself |
| G27 | Logos of products | not: they're others' marks. Own pictures can be used |
| G49 | SDKs in the registries of npm and Maven | needs an account there |

## Phase 7: what Archyl has and this hasn't

| | What | State |
|---|---|---|
| A01 | [Kinds of relationships](insights.md#kinds-of-connections), such as calls, reads from, publishes to | done |
| A02 | [API contracts](contracts-and-documents.md#contracts): OpenAPI, gRPC, GraphQL, AsyncAPI and MCP, with something to read them with, at the objects they're of, and [what breaks others](contracts-and-documents.md#what-breaks-others). The app doesn't ask a running MCP server for its tools: their list is taken in as a file | done |
| A03 | [Event channels](contracts-and-documents.md#channels) with who produces and who consumes, also those that the model has already | done |
| A04 | [Releases](releases-and-reviews.md#releases), what's live where, and [the four numbers of DORA](releases-and-reviews.md#the-four-numbers) | done: `service/tests/delivery.rs`, `tests/architecture_delivery.rs` |
| A05 | [A technology radar](insights.md#the-radar-of-technologies), by use and by decision, and a check of what a project depends on | done |
| A06 | [A map of who owns what](insights.md#who-owns-what), how much is owned, and what lies between teams | done |
| A07 | [Findings](insights.md#findings): rings, single points of failure, too many connections, outsiders at a database, with limits that can be set and reasons to leave one | done |
| A08 | [Documents of their own](contracts-and-documents.md#documents) with attachments, at objects. [Names in texts](contracts-and-documents.md#names-in-a-text) that link all of these, and a folder of Markdown taken in | done |
| A09 | [Proposals are reviewed](releases-and-reviews.md#reviews-of-proposals): approved, or changes asked for, and [nothing goes in without](releases-and-reviews.md#only-by-proposals), if that's wanted | done: `service/tests/reviews.rs`, `tests/architecture_standing.rs` |
| A10 | [Tasks from comments](releases-and-reviews.md#tasks), [following](releases-and-reviews.md#following), and [a digest by mail](releases-and-reviews.md#the-digest) | done: `service/tests/following.rs`, `service/tests/digests.rs` |
| D01 | [What the model says against what's in the code](code.md#the-model-against-the-code): a number, what's gone, what's new, over time | done |
| D02 | [Rules](code.md#rules) for the model and for code, with collections of these, checked by a program that CI can run | done |
| D03 | [The whole model as YAML](by-hand.md) to write by hand, in several files, with what's gone taken out | done |
| D04 | [Import from Structurizr, LikeC4 and Backstage](by-hand.md#from-other-tools), and export to Structurizr | done |
| D06 | [A program for the command line](code.md#at-the-command-line): search, what needs what, why a file is there, who to ask, `CODEOWNERS` | done |
| D07 | [What runs in Kubernetes](what-runs.md) against what the model says | done |
| D08 | [Memory](memory-and-sessions.md#whats-remembered): what one has to know about a part, confirmed, replaced and looked at again, with a map and questions | done: `tests/architecture_memory.rs`, `tests/architecture_memory_model.rs`, `service/tests/memories.rs` |
| D09 | [Sessions of coding agents](memory-and-sessions.md#sessions-of-agents): who works on what, what they have to know, what they left, and a look before each change of a file | done: the same, and `cli/tests/commands.rs` |
| D10 | [Boards](boards.md) that several people draw on, on the server | done |
| D11 | [Messages for Slack, Teams and Discord](api-events.md#slack-teams-and-discord), more events, and a test for each webhook | done. They weren't tried at these services. Bots of their own need accounts there |
| D12 | [Dashboards](dashboards.md) with the landscape's own numbers, and what Prometheus and others say | done |
| D13 | [Landscapes and boards are given to teams](organizations.md#what-a-team-may-do), and not only to people | done |
| M01 | [A click while looking](motion.md#what-goes-through-something) lights up what goes through an object or a line, and a light runs along it, in the app and in links | done |

**What's left of those that are done:** pins and the two numbers aren't in the API yet. The technologies of an organization have one address each, and only those of a landscape have three. Whether files from IcePanel's own
instructions are read as they are wasn't tried, as [their schema isn't known](exchange.md#icepanel).

**Not made here:** agents that are run by the server and pay-as-you-go for AI, which are the business of whoever hosts it for others. Datadog, New Relic, PagerDuty and the like can only be tried with accounts there.
