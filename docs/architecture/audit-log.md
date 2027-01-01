# The audit log

What was done in an organization: who it was, when, from where, with what, and whether it worked. It's under **Audit log** on the page of the organization, for its admins only. There's nothing to
turn on.

![The log](screenshots/450-audit-log.png)

It can be searched by what was done, by whom, in which landscape, how it went and when, and downloaded as a table with the same filters.

## What's in it

| | |
|---|---|
| `session` | `started`, with which device and how; `ended`; `refused`, with why, for single sign-on |
| `landscape` | `opened`, `read` by a program or an assistant, `changed`, `created`, `deleted`, `copied`, `imported`, `exported`, `ai-asked`, `rules-changed`, `changed-around-rules` with the reason that an admin gave, and `access-changed` if a team may do more or less |
| `diagram` | `opened` |
| `board` | `created`, `opened`, `read`, `changed`, `exported`, `access-changed`, `deleted`, `restored`. Who draws is noted once in ten minutes, and not each stroke |
| `link` | `created`, `changed`, `revoked`, `address-changed`, `unlocked` with a password, `opened` |
| `member`, `invitation`, `request`, `people` | `joined`, `changed` with what it was before, `removed`; `sent`, `accepted`, `withdrawn`; `made`, `settled`, `withdrawn`; `read` |
| `organization`, `team`, `domain`, `technology` | What was made, changed and deleted, and `organization.searched` |
| `key`, `assistant`, `webhook` | `created`, `changed`, `revoked`, `allowed`, `secret-changed`, `resent`, `tested` |
| `runs`, `cluster` | `told`, `forgotten`; `connected`, `changed`, `disconnected`, without the token |
| `dashboard`, `technology.page-asked` | `changed`, `deleted`, `secret-changed`; that a page was asked for a technology |
| `sso` | `prepared`, `tried`, `used`, `changed`, `certificates-changed`, `requirement-lifted` and the like |
| `doors`, `bills` | Names and rules of [access](access.md), and what's done about [plans](operating.md#being-paid-for-it) |
| `comment` | `added`, `changed`, `deleted`, without what was said |
| `memory`, `work` | `added`, `changed` and `deleted`, also if one was only confirmed; `begun` and `ended` for [sessions of agents](memory-and-sessions.md). Which one it was is told and what's in them isn't, and neither is each sign that one is still at it |
| `release`, `release-hook` | `reported`, `changed`, `deleted`, by whom or by which address; `created`, `changed`, `deleted` for the addresses themselves |
| `proposal` | `reviewed`, with the verdict and without what was said; `review-asked` |
| `digest` | `set`, `deleted` |
| `audit` | Who read or exported this log, and where it's sent |

- **A change of a landscape** is written together with the change. Either both are kept or neither is, and it has the revision that the landscape got. What it was exactly is in the history of the landscape
- Everything else is written right after it was done, before whoever asked for it gets an answer, and also if they hang up. If the server ends just then, it can be missing
- **Looking** at the same again within ten minutes is noted once. So is trying the same in vain, so that nobody fills the log
- Of what somebody from outside sends, nothing is written down: they'd have words of their choice in your log
- It's told by whom as well as it's known: a person, a program with a key, an assistant with whose it is, a guest with a link, or the server. Somebody who isn't in the organization is only
  called that: who it is isn't told, but that they tried is
- **From where** is the address that the proxy says. Of IPv6 only the half that says whose line it is
- Not in it: that somebody tried to sign in with the provider of the whole server and failed, as it isn't known to which organization that belongs, and where people move their cursors

### Never in it

Passwords, keys, secrets of webhooks, addresses of links, and what's behind the name of the server in an address that something is sent to. Texts that people chose, such as names, are gone through for what looks like
a key or a password. The table that you download has nothing in it that a spreadsheet would take for a formula.

## How long it's kept

90 days, or 30 to 3650 if you set that. Shorter isn't possible, so that nobody gets rid of what they did, and that it was set is in the log. Nothing in it can be changed, not even by the server: the database refuses it.
Whoever has the database itself can still do anything with it, so [send it on](#sending-it-on) to somewhere else if that matters.

It has mail addresses of your people and what they looked at. **Tell them**, and keep it no longer than you need. Only people see it: no key can read it, or set how long it's kept. If the organization is
deleted, so is its log.

## Sending it on

The log can go to where your company collects such things, as soon as something is done: Splunk, Sentinel, a small program of your own, or whatever takes JSON over https.

    POST /your/path
    webhook-id: aud_5f0c…
    webhook-timestamp: 1798804800
    webhook-signature: v1,…

    { "type": "audit.entries", "organization": "…", "entries": [
      { "id": "aud_…", "number": 1204, "time": "2027-01-01T12:00:00.000Z", "organization": "…",
        "actor": { "kind": "person", "id": "…", "name": "Ann", "email": "ann@example.com", "address": "203.0.113.7", "by": "app" },
        "action": "landscape.changed", "outcome": "done", "landscape": { "id": "…", "name": "Checkout" },
        "details": { "revision": 88, "changed": { "object": 1 } } } ] }

- It has nothing to do with [webhooks](api-events.md): there's one place for each organization, only a person chooses it, and it's told of everything here and not of what's in a landscape. It's **signed the same
  way**, as [Standard Webhooks](https://www.standardwebhooks.com) has it, with a secret of its own that's shown once
- **In order, and nothing is left out.** Up to 100 come at once, or about half a megabyte, the oldest first. How far it got is only noted once you answered with a status from 200 to 299. If you don't, the same comes again: after 10 seconds, a minute,
  5 and 30 minutes, and then each hour, for as long as it takes. It's never turned off by itself. After 6 hours admins get a mail
- **Something can come twice**, with the same `id`. Leave out what you have. `number` goes up by one for each entry of the organization, so if you have all of it sent, a number that's missing is an entry that's missing
- What wasn't sent yet is kept for 30 days longer than the rest. If something is forgotten before that, the page says how many
- You can have only some of it sent, pause it, and go on where it was. **Try it** sends one with no entries and the type `audit.test`
- **Change the secret** as with a webhook: for up to a week it's signed with both. If you send it to another server, it gets a new secret at once, as whoever was there before knows the old one
- Where it goes has to be on the internet, unless whoever runs the server [allows more](../../service/README.md)
