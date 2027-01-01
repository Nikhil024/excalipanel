# Webhooks

With a webhook another program is told of a change right after it happened. The server sends it a request, signed so that it can tell who it's from. It's a part of
[the API](api.md), and works the same for people on the web page and for programs with a key.

## Begin

An admin turns on *Other programs can get at landscapes* in the settings, and makes a webhook under *Programs*. The secret is shown once. A key for admins of all
landscapes can do the same:

```bash
curl -X POST -H "Authorization: Bearer $EXCALIPANEL_KEY" -H "Content-Type: application/json" \
  -d '{ "name": "Service catalog", "url": "https://catalog.example.com/changes", "events": ["object", "connection.deleted"] }' https://diagrams.example.com/api/v1/webhooks
```

| Operation | |
|---|---|
| `GET /webhooks`, `GET /webhooks/{webhook}` | What there is, and how it's doing. Never a secret |
| `POST /webhooks` | A new one, with its secret this once |
| `PATCH /webhooks/{webhook}` | Another name, address, events or landscapes, or on and off with `active` |
| `POST /webhooks/{webhook}/secret` | Another secret. With `hours` it's signed with the one before too, for up to a week |
| `DELETE /webhooks/{webhook}` | Gone, with its history |
| `GET /webhook-events` | What was sent in the last 30 days, the last first |
| `POST /webhooks/{webhook}/events/{event}/resend` | Once more, with the same id |
| `POST /webhooks/{webhook}/test` | A test, at once. It gives whether that arrived, and what was answered. Once in 5 seconds, and in no list |
| `GET /webhook-events/types` | What there can be events of |

- `events` has to be said. There's none that somebody gets without choosing it
- Without `landscapes` it's all of them, also those that come later
- **Whoever gets events learns what's in these landscapes.** So only admins make webhooks, and a key for some landscapes can't
- It belongs to the organization. If whoever made it leaves, it goes on, so look through the list then
- `form` says who it's for: `signed` events for a program, or [messages for people](#slack-teams-and-discord)
- **Send a test** is at each webhook on the page. For a program it's `{"type": "webhook.test", …}`, signed like all others

## What there are events of

| | `.created` | `.changed` | `.deleted` | In the API this was compared with |
|---|---|---|---|---|
| `object` | Yes | Yes | Yes | There, as far as its list of names tells |
| `connection` | Yes | Yes | Yes | There, as far as its list of names tells |
| `diagram`, `diagram-group`, `flow` | Yes | Yes | Yes | *Provisional* |
| `tag`, `tag-group` | Yes | Yes | Yes | *Provisional* |
| `domain`, `technology`, `version` | Yes | Yes | Yes | Not in its list |
| `proposal` | Yes | Yes | Yes | Not in its list. `.changed` is told when how it stands with one is another: ready for review, approved, changes asked for, merged, closed. The model in it isn't in there, and one that only its maker sees isn't told of until it's shown |
| `review` | Yes | | | Not in its list. What somebody said about a proposal, which stays as it was said |
| `release` | Yes | Yes | Yes | Not in its list. [What was brought where](releases-and-reviews.md) |
| `decision` | Yes | Yes | Yes | Not in its list. Nothing is told while it's a draft: `.created` is when it was decided |
| `comment` | Yes | Yes | Yes | Not in its list. Where it is, and in `what` whether it was answered, changed, resolved or opened again. What people wrote is only in it with `texts` |
| `task` | Yes | Yes | Yes | Not in its list. Whose it is and until when. It has the id of its comment. `what` is `done` once it is |
| `violation` | Yes | | Yes | Not in its list. A [rule](code.md#rules) about the model is newly broken, or that isn't told any more. Then `what` says why: `kept`, `left` as somebody said why it may be so, or `unchecked` as the rule is gone or off. It's looked at within half a minute after a change. What was broken before anybody asked for it is no news |
| Teams | No | No | No | They belong to the organization, and are in landscapes as copies |
| Landscapes themselves | No | No | No | Ask for the list |

**Provisional** means that the names of these events are known, but not what's in them, when they're sent, how often, or in which order: the pages that say so
couldn't be looked at. What's here is what Excalipanel does, and isn't meant to be the same. The first two rows have the same limit for anything beyond their names.

An example of each is in [`service/tests/data/events`](../../service/tests/data/events), and the test `there_is_an_example_of_each` makes them. The exact fields are under
`webhooks` in the [description of the API](api/openapi.json).

## What's sent

```
POST /changes HTTP/1.1
content-type: application/json
webhook-id: evt_5f0c61dd0c1e4d3f9a6c7b8e2d4a1f03
webhook-timestamp: 1798804800
webhook-signature: v1,K5oZfzN95Z9UVu1EsfQmfVNQhnkZ2pj9o9NDN/H/pI4=
```

```json
{
  "type": "object.changed",
  "timestamp": "2027-01-01T12:00:00.000Z",
  "data": {
    "organization": "…", "landscape": "…", "revision": 12, "by": "…", "id": "shop",
    "record": { "id": "shop", "name": "Online shop", "kind": "system", "domain": "commerce", "parent": "r-commerce" },
    "before": { "name": "Shop" }
  }
}
```

- `record` is the whole record, as `GET` gives it. If it was deleted, it's as it was before
- `before` only has the fields that are different, as they were
- `revision` is the one that the landscape got, as in the header `Revision`. All that was changed at once has the same, and each record has an event of its own.
  What's new or changed comes first, with tags before objects, objects before connections, and these before diagrams. What's deleted comes last, the other way around
- `by` is the id of the person or key that did it, so a program can leave out what it did itself. Names of people aren't in it, but for `author` of a new version
- With a record of more than 64 KB, `tooLarge` is there instead of `record` and `before`. Ask for it with its `id`
- What a new landscape comes with isn't told, and neither is anything that happens in a proposal

## Slack, Teams and Discord

With `form` as `slack`, `teams` or `discord` a webhook sends messages for people, in the form that these take, in place of our signed one. On the page it's **Who it's for**. Each says what happened, where, who did it, and has a link to the landscape.

![A webhook for a channel](screenshots/925-a-webhook-for-a-channel.png)

| | Where the address is from | What's sent |
|---|---|---|
| Slack | An app with *Incoming Webhooks* turned on: `https://hooks.slack.com/services/…` | `text` for where there's no room, and `blocks`: a header, a section, a line below |
| Teams | A workflow *When a Teams webhook request is received*: `https://….logic.azure.com/…` or `https://….environment.api.powerplatform.com/…`. Connectors of before (`….webhook.office.com`) take the same | An Adaptive Card in a message |
| Discord | *Integrations*, *Webhooks* in the settings of a channel: `https://discord.com/api/webhooks/…` | One embed |

- **Only the addresses of these services are taken.** To try it out with a server of your own, whoever runs the server names it in `EXCALIPANEL_CHATS_ELSEWHERE`
- **The address is a secret**, as whoever has it can write there. It's encrypted, and only the name of the server is ever shown. To change it, give it anew
- All that was changed at once is one message, with up to 10 lines
- **Nobody is called by what somebody wrote.** `@channel`, `<!here>`, `@everyone` and names are made harmless, links in texts are only text, and signs that turn a text around or that nobody sees are taken out. Discord is also told to call nobody
- **Not more than one in a second**, one after the other. If a service answers 429, nothing is sent there for as long as it says in `Retry-After`, up to an hour, or else for a minute. That isn't counted as a try
- What people wrote in comments, tasks and reviews, and what a proposal is about, is only in there if that's ticked (`texts`). What things are called is always there. What a proposal is about that only its maker sees is never told, and neither are comments in it
- There's no signature, as nobody there would look at it. All else is as below: what's promised, when it's given up, and the history

### What was compared with their descriptions

**Nothing was ever sent to these services.** Their pages couldn't be opened from where this was made, and a search of them could be read. So this was held against what the search gave of each one's own pages on 2027-01-01, field by field:

| | What they say | Here |
|---|---|---|
| Slack | A [header](https://docs.slack.dev/reference/block-kit/blocks/header-block/) has up to 150 letters, a [section](https://docs.slack.dev/reference/block-kit/blocks/section-block/) 1 to 3000, a [context](https://docs.slack.dev/reference/block-kit/blocks/context-block/) up to 10 parts. `text` is best with up to 4000. In it `&`, `<` and `>` are written as entities | The same |
| | [One message in a second](https://docs.slack.dev/apis/web-api/rate-limits/), and 429 with `Retry-After` in seconds if it's too much. 404 if an address is gone, and [410](https://api.slack.com/changelog/2016-05-17-changes-to-errors-for-incoming-webhooks) if the channel is archived | It waits. With 410 it's turned off |
| Discord | A [title](https://docs.discord.com/developers/resources/message) has up to 256 letters, a description 4096, a footer 2048, all together 6000. One that's longer is refused as a whole | The same, with the signs in front of others counted |
| | Without `allowed_mentions` everybody can be called. `{"parse": []}` calls nobody | Always there |
| | Without `wait=true` [it isn't said](https://docs.discord.com/developers/resources/webhook) that a message wasn't kept | It's put behind the address, next to what's there already, such as the `thread_id` that a forum needs |
| Teams | `type` is `message`, with the card in `attachments` and `contentUrl` as null. [About 28 KB](https://learn.microsoft.com/en-us/microsoftteams/platform/webhooks-and-connectors/how-to/connectors-using) in all | The same |
| | Texts in a [`TextRun`](https://learn.microsoft.com/en-us/adaptive-cards/schema-explorer/text-run) aren't read as Markdown. It came with version 1.2 of cards | The card says 1.2, as more isn't needed |
| | [Addresses of Power Automate at `logic.azure.com`](https://learn.microsoft.com/en-us/troubleshoot/power-platform/power-automate/flow-run-issues/triggers-troubleshoot) don't work any more since 2025-11-30. New ones are at `environment.api.powerplatform.com` and can be long. Azure Logic Apps still have the others | Both are taken, up to 2000 letters |

Not found there, so only as far as it's known: whether webhooks of Slack take `unfurl_links`, how long a part of a context can be, and where workflows of clouds for governments are. Their addresses aren't taken.

- **A workflow of Teams answers before it writes anything**, with 202. Whether a message is in the channel is in its run history, and not in ours. It also writes only [so many in five minutes](https://learn.microsoft.com/en-us/connectors/teams/), 25 by its table
- A message that a service can't read (400, 413 or 422) isn't tried again, so those behind it don't wait for it. If nothing else gets through either for about 18 hours, the webhook is turned off like others
- A text that's too long is cut, and ends with `…`

## Checking it

The headers and the signature are those of [Standard Webhooks](https://www.standardwebhooks.com), so its libraries can check them: HMAC-SHA-256 over
`{webhook-id}.{webhook-timestamp}.{body}`, with what's behind `whsec_` as the key, in Base64. In the time of a change of the secret there are two signatures, with a space
between. One that fits is enough.

There are complete receivers in [Python, Node and Java](../../service/examples/webhooks). Each does these four things, and yours should too:

1. Check the body as it came, before reading it as JSON
2. Refuse what's older than five minutes. The libraries do
3. Remember each `webhook-id` that's done, and do nothing if it comes again
4. Answer with 2xx once it's safe with you, within 15 seconds. What takes longer is done after that

## What's promised

- **Only what was kept is told, and all of it.** Events are made from the changes that the server keeps anyway, and how far that got is kept in the same step as the events. A
  change that's refused or taken back halfway is nowhere in there. If the server goes down in between, it goes on from there
- **At least once.** If an answer gets lost, the same event comes again, with the same id and the same body. Only the time of sending and the signature are new
- **In order for each landscape.** The next event of a landscape is sent once the one before it arrived or was given up. That way a copy of a landscape is never put together
  in the wrong order, and somebody who's away isn't asked thousands of times. The price: one event that fails again and again holds up the others of its landscape.
  Between landscapes there's no order, and what's sent by hand is out of order. To be sure, compare `revision`
- **Eight times.** Anything but 2xx within 15 seconds is tried again, after 10 seconds, 1, 5 and 30 minutes, and 2, 5 and 10 hours. That's about 18 hours. `410` means that nothing more is
  wanted, and turns the webhook off at once
- **Then it's turned off.** If an event was given up and nothing got through since its first try, the webhook is turned off. The page says why, and admins get a mail
- **What happens while it's off isn't told, also not later.** The same goes for what was waiting then, but that's in the history and can be sent by hand. After a longer break, load the
  landscape again. It's the same if the organization doesn't let other programs in for a while
- **Nobody waits for others.** At once there are 8 requests of an organization at most, of these 4 to the same server, and 64 in all. If there's more to tell than 1,000 events, the rest waits as
  changes until there's room
- The history is kept for 30 days, with what was sent, and has the last 5,000 events of each webhook. Of an answer only the status is kept, and nothing else is ever looked at or shown

## Where it can be sent

Only to `https`, and only to computers on the internet. That's looked at when a webhook is made, and again each time that something is sent:

- The name is looked up, and if any of its addresses is one of this computer, a private network, link-local (where clouds tell their secrets), unique local, shared, multicast, reserved or
  for documentation, nothing is sent. That's also so for IPv4 in IPv6, however it's written. For IPv6, only what's given out as public counts
- The connection goes to the very addresses that were looked at. The name isn't looked up a second time, so it's of no use to have it stand for something else by then
- Nothing that an answer leads to is followed, and no name or password can be in the address
- Whether a name is unknown or inside isn't told, or somebody could find out what there is inside

For a program in your own network, whoever runs the server names it in `EXCALIPANEL_WEBHOOKS_INSIDE`, such as `https://hooks.internal,http://localhost:9000`. It's the whole server with its port, and only that
one. With `http` nothing is encrypted. The certificate always has to be one that browsers know, so one of your own authority doesn't work yet. Neither does a proxy for what
goes out: the server has to reach the internet by itself.

## How the secret is kept

To sign, the server needs the secret itself, so a fingerprint as with keys isn't enough. It isn't written down either:

- In the database there's a random word for each webhook, and a fingerprint of the secret. The secret is made from this word and a key each time it's needed
- That key is in the file `webhooks.key` in the data folder, made with the first webhook, and only readable for the account that the server runs under
- **Backups don't have it.** Whoever finds one can't sign anything. Keep the file somewhere else, apart from the backups
- If it's missing or another one after a move, the server can tell by the fingerprint. It turns the webhooks off instead of sending what nobody can check. Give each a new secret then, or bring the
  file back, and turn them on
- Whoever can read the whole data folder can sign. They can also read all landscapes there

If a request is repeated with the same `Idempotency-Key`, the answer comes without the secret, as it would have to be kept for that. Change the secret if the first answer got lost.

## What was tried

`cargo test -p excalipanel-service --test v1_hooks` has it all, with receivers on this computer, and `--test world` what's for Slack, Teams and Discord. With `-- --ignored` the three examples take real events and check them with `standardwebhooks` 1.4.2 for
Python, Node and Java. **Nothing was sent over the internet**, and no program of somebody else got any of it.
