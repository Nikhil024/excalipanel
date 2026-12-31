# Running a server for others

What whoever runs a server can show, and has to tell. For setting one up see [its README](../../service/README.md), or [on a NAS](nas.md).

You're somebody who runs it if your mail address is in `EXCALIPANEL_OPERATORS`. Then there's a page **This server**.

![This server](screenshots/473-this-server.png)

## Where everything is

Admins of an organization have a page **Data**. It lists what's kept, where and for how long, whether it's encrypted, and **everybody else who gets something**. That's worked out from what's set: the identity provider, the mail server, the AI, the key service, and what the organization itself has set up, such as webhooks.

![What an organization is told](screenshots/471-data.png)

| Variable | |
|---|---|
| `EXCALIPANEL_PLACE` | Where it stands, in words, such as `Falkenstein, Germany`. It's told as what you say. The program can't know, so **don't promise a place that you haven't looked at**, for the backups as well |
| `EXCALIPANEL_DEDICATED` | `yes` for a server with one organization only. Nobody can make another one |

**One place for everything:** a server keeps all it has in two folders, `EXCALIPANEL_DATA` and `EXCALIPANEL_BACKUPS`, and in what it says while it runs. Have all three where they should be. Who gets something else is in the list
on that page. For data that has to stay in different places, run a server in each.

With `EXCALIPANEL_DATABASE` it's in [Postgres](postgres.md) instead, and then whoever runs that is on the list of who gets something, with all of it.

**You can read everything**, as anybody who runs a server can. With [encryption](encryption.md) whoever has the key can take that from you.

## Backups that work

Each day's backup is in `EXCALIPANEL_BACKUPS`. Once a week the newest one is tried out: it's put into a folder of its own, opened as a server does, every landscape is put together again, and each picture is compared. What came of it is in the
record. If it didn't work, you get a mail. `excalipanel-server rehearse <file>` does the same at any time, also with one that you fetched back from elsewhere, which is worth doing now and then.

## Updates

1. **Announce it** on the page **This server**, 48 hours before (`EXCALIPANEL_NOTICE_HOURS`). Admins of all organizations get a mail, and one more a day before. Everybody sees it on the pages. If it can't wait, say why, and that's told as well
2. **Update.** Before a newer version changes the database, it makes a copy next to it, `before-<number>.db`. Without that it doesn't start, so there has to be room for it. Only the last such copy is kept
3. The record says by itself which version runs since when, and that the update was done
4. **If it's no good:** stop it, `excalipanel-server go-back <data>/before-<number>.db`, and start the version before. What was changed since the update is only in the file that's put aside, so be quick. With [Postgres](postgres.md#whats-different) the newer version does the `go-back`

![Everybody is told](screenshots/474-an-update-is-planned.png)

## Showing it to others

**Download what there is to show** gives a file with how things are, what was done, and what isn't so. `excalipanel-server evidence` prints the same. It has:

- Whether it's only reached with encryption, and whether what's kept is encrypted
- When the last backup was made, and when everything was got back from one
- Every version that ran, every update that was announced and how many hours before, and whether the version before was ever gone back to
- Who else gets something
- **What isn't claimed:** a certification such as ISO 27001 or SOC 2, a test by an independent company, how often it can be reached, how soon somebody helps, and where it stands

What's in the record can't be changed or deleted by the server. Whoever has the file can still do that, so it's no proof against you.

What you promise to whom, such as how soon you answer, is between you and them. The program promises nothing.

## Being paid for it

**Off, unless you turn it on.** Without it no organization has a limit, and nothing tells of plans. The app has nothing to do with it either way.

| Variable | |
|---|---|
| `EXCALIPANEL_PLANS` | A file with what there is |
| `EXCALIPANEL_BILLING` | `sandbox`: play money. **There's nothing yet that takes real money.** For that somebody has to write a `Till` for a payment provider, in `service/src/plans.rs`, and it takes an account there |

    { "currency": "EUR", "trialDays": 14, "plans": [
        { "key": "small", "name": "Small", "editor": 900, "admin": 900, "landscapes": 5 },
        { "key": "large", "name": "Large", "editor": 1500, "admin": 2000 } ] }

Prices are for each person and 30 days, in cents. Whoever only looks costs nothing. A plan that somebody has can't be taken out of the file: the server doesn't start then. Say with `EXCALIPANEL_FOUNDERS` who can make organizations, or somebody could begin with one trial after the other.

- Organizations begin with a trial in which everybody can do everything, also those that are there when you turn it on
- **After it nothing is lost.** Everything can be looked at and exported, only not changed, until there's a plan
- More seats or a dearer plan begin at once, and what's left of the 30 days is paid. Fewer begin with the next 30 days
- If a payment fails it's tried again each day for two weeks. Until then everything goes on
- Admins choose. They can name others who also see invoices, or who look after all of it in their place. That changes nothing about what these may do with landscapes

![Bills](screenshots/475-bills.png)

Taxes, addresses and all else that an invoice has to have where you are isn't in there.
