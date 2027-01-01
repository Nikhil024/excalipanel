# Releases, reviews, tasks and digests

What was brought where, who agrees with a proposal, who does what until when, and what's told of all that. Releases are there in files of your own
too. All else needs a [shared landscape](working-together.md), as it's between people. How it's asked for by programs is in the
[description of the API](api/openapi.json).

- [Releases](#releases), [the four numbers](#the-four-numbers), [from a pipeline](#from-a-pipeline), [from GitHub and GitLab](#from-github-and-gitlab)
- [Reviews of proposals](#reviews-of-proposals), [only by proposals](#only-by-proposals)
- [Tasks](#tasks), [following](#following), [mail](#mail), [the digest](#the-digest)
- [Who may do what](#who-may-do-what), [limits](#limits), [what's kept, and where](#whats-kept-and-where)

## Releases

The page **Releases** has what was brought to which environment: the version, the systems, apps and stores in it, when, by whom, the commit, notes and an
address. A release is planned, under way, live, failed, or taken back. **New release…** writes one down, a double click changes it, and at its side one click
says what comes next: that it's live now, or was taken back.

![By month](screenshots/760-releases-by-month.png)
![A new one](screenshots/761-a-new-release.png)
![One that failed](screenshots/762-one-that-failed.png)

**What's live where** has a row for each thing and a column for each environment, with the version that's live and for how long. If a newer one is live
elsewhere, it says how many versions it's behind. **Only what differs between environments** leaves the others out. A click leads to the release.

![What's live where](screenshots/763-what-is-live-where.png)
![The same in the dark](screenshots/763-what-is-live-where-dark.png)

The same is at the side of an object, and of what runs it. On a deployment diagram, the button with the box in the bar shows the version at each instance.
That's a way to look at it: it isn't part of the diagram, and isn't in pictures of it.

![On a deployment diagram](screenshots/764-versions-on-a-diagram.png)
![The same in the dark](screenshots/764-versions-on-a-diagram-dark.png)

What counts as live is the last release that went live and wasn't taken back or failed. If an app has none of its own, it's that of the system it's in.
**Behind** counts the different versions that are live elsewhere now and first went live, wherever that was, after this one did. So names of versions needn't have an order.

In a file, releases are a step like any other, which can be undone. On a server they're seen by all at once, and what's deleted there is gone.

## The four numbers

**How it goes** has four numbers about how well things are brought to where people use them, for an environment, an object or a team, over 4, 13, 26 or 52
weeks. They're those that DORA, the research about delivering software, is known for. Below each is how it was over time. A bar says what it stands for when
it's pointed at, and **As a table** has all of them as text.

![How it goes](screenshots/765-how-it-goes.png)
![The same in the dark](screenshots/765-how-it-goes-dark.png)
![As a table](screenshots/766-as-a-table.png)

`from` is the beginning of the time that's looked at, and `until` its end, which is now. Only releases of the environment that were at `time` between the two count.
For an object, what brought it, what it's in, or something in it counts. For a team it's what it owns.

| Number | How it's counted | What counts, and what doesn't |
|---|---|---|
| **How often** (deployment frequency) | *went live* / days × 7 | *Went live* is live and taken back. What failed never was live. Planned ones and those under way are nothing yet. *Days* are those since `from`, or since the first release that's known if that's later, but at least 7 |
| **From commit to live** (lead time for changes) | the median of `time` − `committed` | Of what went live and says when its commit was made. Without that it isn't guessed. A commit that's younger than its release is a mistake, and is left out |
| **Failed or taken back** (change failure rate) | (failed + taken back) / (live + failed + taken back) | |
| **Until it's right again** (failed deployment recovery time) | the median of *right again* − `time` | Of what failed or was taken back. *Right again* is when it was taken back, or when all that it was to bring went live after it and stayed so, by itself or with what it's in, whichever is first. What was taken back itself put nothing right. What isn't right yet isn't in it |

The median is the one in the middle, or halfway between the two in the middle, so that one that took weeks doesn't hide all others.

Where something isn't known, it says so in place of a number: that nobody told of a release, that there was none in this time, that none says when its commit was
made, that nothing went wrong, or that what did isn't right yet. *Known of 35 of 39* says how many releases a number is from.

![Where something isn't known](screenshots/767-what-is-not-known.png)

What DORA asks people for is about whole services and how they see it. This only counts what it's told. A release that nobody tells of is missing in all four, and a fault that isn't
noted as failed or taken back makes them better than they are. There are no marks such as *good* or *poor*, and no comparison with others.

## From a pipeline

A key that **only tells of releases and what runs** can do nothing else: it reads nothing, not even which landscapes there are, adds releases, changes those that it told
of itself, and can say [what runs in a cluster](what-runs.md#a-cluster-that-tells-of-itself). An admin makes one on the page of the organization, under **Programs**. One request is enough:

```bash
curl --fail-with-body -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"version":"4.2.0","objects":["Storefront"],"environment":"Live","commit":"9f2c1e7","committed":"2027-01-29T16:20:00+01:00"}' \
  https://diagrams.example.com/api/v1/landscapes/<id>/releases
```

- Objects and environments are given by their ids, by what programs know them by, or by their names. If two things are called the same, say what it's in, as in
  `Store / Storefront`. If it isn't clear which one is meant, it's refused, with what there is
- Times are as in the example, or milliseconds since 1970. Without `time` it's now
- With an `id` of your own, a request that's sent twice makes one release. `PATCH …/releases/<id>` changes it, such as from `under-way` to `live`
- [Examples for GitHub Actions and GitLab CI](../../service/examples/ci/README.md#telling-of-releases) also tell of what failed. Their last steps are run by
  `the_examples_tell_of_a_release`. They weren't tried at GitHub or GitLab themselves

`GET …/releases`, `…/live-releases` and `…/delivery` have the lists and the four numbers for keys that read.

## From GitHub and GitLab

An admin can have them tell of releases and tags without anything in a pipeline: **From GitHub or GitLab…** on the page **Releases** makes an address with a secret,
which is shown once. Say which tags count (`v*`), which environment it's for, what it brings, and whether that's live then or only under way.

![An address for GitHub](screenshots/768-an-address-for-github.png)

| | Events | How it's known to be from there |
|---|---|---|
| GitHub | `release` when it's published, `push` of a tag. `ping` is answered | `X-Hub-Signature-256`: an HMAC-SHA256 of the raw body with the secret |
| GitLab | `Release Hook` when it's made or changed, `Tag Push Hook` | `X-Gitlab-Token`: the secret itself |

Both are compared in constant time, before anything in the body is read. What isn't signed right gets the same answer as an address that isn't there. The same release told again fills in what wasn't known yet and leaves the rest, also if it's told both as a tag and as
a release. A tag or a release that's deleted there stays here, as it was live all the same. If something can't be noted, such as when its environment
is gone, the list of addresses says why. The time of a commit is only known if it's told: GitHub has it with both, and GitLab too, unless a tag is pushed without a commit.
This was tried with bodies as the public documentation of both has them, and not with an account there.

Other programs have to be let in for that, in the settings of the organization. Nothing is asked for at GitHub or GitLab, and no token of theirs is needed.

## Reviews of proposals

On a shared landscape a [proposal](history.md) has a state besides that it's open, merged or closed:

| State | |
|---|---|
| Being worked on | What each one begins with |
| Ready for review | Whoever made it says so. Those who follow it, and who are asked, are told |
| Approved | As many approved it as there have to be, or at least one, and nobody wants changes |
| Changes asked for | Somebody's last word was that |
| Merged, closed | It can be opened again if it was closed, and is being worked on then |

**Only I see it for now** when it's made has nobody else know of it: not in the list, not in the history, not over the API, and not for admins. It's shown once it's ready for
review, or with **Show it to others**, and can't be hidden again. That somebody works on something can still be told: the revision of the landscape goes up, and the [audit log](audit-log.md) has who changed a proposal and when, but not
which. [In a backup](../../service/README.md) it's there as all else is.

![A proposal of one's own](screenshots/771-a-proposal-of-ones-own.png)

Editors approve, ask for changes, or only say something. What they say needs words, unless they approve.
**An approval counts for what was looked at**: once the proposal is changed, it doesn't count any more, and the proposal is ready for review anew. What others changed in the landscape itself meanwhile doesn't
matter for that. Nobody approves what they made or worked on, and what an assistant made for somebody, or a key that they made, is theirs. Whoever can't look at the landscape any more, or whose account is turned off, is only shown with what they said: neither an approval nor a wish for changes of theirs counts. Programs and assistants can say something,
but their approval is only shown, and doesn't count.

**Ask somebody** asks for a review. They find it on the overview, in **For you**, and by mail if they want that. Below a proposal is what's changed as it is now,
with the open comments that are at each of these, and a click leads there.

![A review](screenshots/772-a-review.png)
![Changes asked for, with a comment at what changes](screenshots/773-changes-asked-for.png)
![The same in the dark](screenshots/773-changes-asked-for-dark.png)
![Approved](screenshots/774-approved.png)

Proposals in files of your own stay as they were: there's nobody else to ask.

## Only by proposals

An admin of a landscape decides how it's changed, with **Change…** above the list of proposals:

- **Only by proposals**: how it is now can't be changed directly any more. The server refuses it for everybody: the app, the browser, keys, agents and assistants. An older app
  is told why as well, puts what it couldn't send aside, and goes on. The current state can still be looked at, and says how to begin a proposal
- **How many others have to approve one**, from none to 5
- **Also somebody of each team that owns what's changed**, as it was when the proposal was begun, as it's now, or after the change. If somebody of the team made it, that's enough. A team with nobody in it is left
  out, and that's said

![How it's changed](screenshots/769-how-it-is-changed.png)
![Only by proposals](screenshots/770-only-by-proposals.png)

An admin still can, with **Change it anyway…** or **Merge anyway…**, and has to say why. What's changed then is in the [audit log](audit-log.md) as `landscape.changed-around-rules`
with that reason. Keys can't, whatever their level, and can't change the rules. An import by a key needs a proposal then: `--draft`.

![Around the rules](screenshots/775-around-the-rules.png)

Comments, tasks, releases, pins and how it's shared aren't changes of the model, and stay as they are. So do other proposals, which anybody can work on.

## Tasks

**Make it a task** in the menu of a [comment](comments.md) says that somebody has something to do about it: whose it is, and until which day. Both can be left out. It's done once the
comment is resolved, and open again if that is. Editors and whoever wrote the comment can change that, and everybody who may answer it can do it.

![A task](screenshots/776-a-task.png)

The tab **Tasks** on the page **Comments** has those that are yours, nobody's, somebody's or everybody's, by day. Those that are late come first, and those without a day last.
The open ones about an object are at its side, and how many are yours is on the overview. Whoever is given one is told, also on the day that it's due, and whoever gave it is told once it's done.

![Tasks](screenshots/777-tasks.png)
![The same in the dark](screenshots/777-tasks-dark.png)

## Following

**Follow** is at the side of an object and of a proposal, in the menu of a diagram, at a decision, and in the menu of the landscape for all of it. People of a team follow what
their team owns by themselves, and can stop that for one thing at a time.

What others changed is then in **For you**, and says which fields:

- What only changed in its place, size, colour or line isn't told
- What the same person changes at the same thing within an hour is one, and says how often
- What you did yourself isn't told to you, nor to whoever may not see it
- What's in a proposal is told once it's merged
- If more than 20 things were changed at once, it says that the landscape was changed

![For you](screenshots/778-for-you.png)

What was told is gone after 90 days.

## Mail

Nothing of this comes by mail until you want it, one kind at a time: what you follow, proposals and reviews, tasks. That's above the list **For you**, and on your page on
the server. A mail is only sent if you didn't see it in the app within some minutes, and for changes once the hour is over in which more could come. It names up to 50 things. Mail about comments stays as it was.

## The digest

**Digest by mail…** has what happened in all landscapes of an organization in one mail: every week, every two weeks or every month, on a day and at an hour in a time zone. In it
are what changed, decisions, proposals that wait for a review, tasks that are due, releases, and [findings](insights.md) that are new. You choose which.

![A digest](screenshots/779-a-digest.png)

- One is yours, and one can be for each team. Editors in the team and admins look after that, and everybody in it gets their own
- It's about what the team owns, or what you follow and your teams own, or about all of it
- **Everybody only gets what they may see**, asked for each reader when it's sent
- What's empty is left out. If all of it is, nothing is sent
- **Show how it would look** has the text about the time before now. **Send it to me once** sends that to you alone, once a minute at most
- If clocks change and the hour is left out that day, it's an hour later. If it's there twice, it's the first. The 31st is the last day of shorter months
- If the server was off at that hour, it's sent when it's on again, once

Each mail has an address that ends it, which works without signing in. It leads to a page with a button, so that a program that opens all addresses in a mail ends nothing.
For a team it only ends it for whoever got it.

## Who may do what

Tested for each address by `each_address_with_each_asker` in `service/tests/beside.rs`. Others get the answer that there's no such landscape.

| | Looks | Edits | Admin | Guest by link | Key that reads | that writes | that's for admins | that tells of releases |
|---|---|---|---|---|---|---|---|---|
| See releases, what's live, the numbers | yes | yes | yes | no | yes | yes | yes | no |
| Tell of a release, change or delete one | no | yes | yes | no | no | yes | yes | tells, and changes its own |
| Addresses for GitHub and GitLab | no | no | yes | no | no | no | no | no |
| See reviews | yes | yes | yes | no | yes | yes | yes | no |
| Review, ask for one, say it's ready | no | yes | yes | no | no | yes, but it never counts as an approval | the same | no |
| See the rules | yes | yes | yes | no | yes | yes | yes | no |
| Change the rules, get around them | no | no | yes | no | no | no | no | no |
| See tasks | yes | yes | yes | no | yes | yes | yes | no |
| Make a task, give it to somebody, or change its day | of a comment of their own | yes | yes | no | no | yes | yes | no |
| Do a task, or open it again | yes | yes | yes | no | no | yes | yes | no |
| Follow, a digest of one's own | yes | yes | yes | no | no | no | no | no |
| The digest of a team | gets it | looks after it if in the team | looks after it | no | no | no | no | no |

Guests by link see the model as before, and nothing of what's on this page.

## Limits

| | |
|---|---|
| Releases in a file | 2000. The oldest have to be deleted then |
| Releases of a landscape on a server | 20,000. The oldest go by themselves. The app has the last 5000, and what's live of those before |
| Things in a release | 50 |
| Addresses for GitHub and GitLab | 50 for a landscape, and 5 MB for what's sent there |
| Reviews of a proposal | 500, with up to 10,000 letters each. 20 people can be asked |
| Things followed in a landscape | 1000 for each person |
| In a digest | 30 landscapes, and 10 lines for each part of one |

## What's kept, and where

**Releases aren't part of the model.** They're beside it: in a file as a list of its own, and on a server in a table. So a version, a proposal or a step of the history doesn't have
a copy of thousands of them, a change is as fast as before, and the history isn't full of what a pipeline does each day. With 2000 of them, a change to a file takes as long as without. It also means that releases can't be proposed, and that versions don't bring old ones back.

A file with releases is of [schema 3](contract.md#versions-of-the-format). One without stays as it was, and opens in older apps. A landscape on a server is still sent as before,
so an older app that's connected works on, and only doesn't show them.

| | Releases | Reviews, rules | Tasks | What's followed, digests |
|---|---|---|---|---|
| Undo in a file | yes | | | |
| Publishing a file, or getting a copy as a file | taken along, if its past is | no | no | no |
| Duplicating a landscape | no | no | no | no |
| A backup, and getting it back | yes | yes | yes | yes |
| Moving between SQLite and PostgreSQL | yes | yes | yes | yes |
| When somebody leaves, or their account is turned off | stay, with the name they had | stay, with their name | stay, with their name, for somebody else to take | nothing is told or sent any more |

A release keeps the names that things had, so it can still be read once an object or an environment is deleted.

[Webhooks](api-events.md) tell of `proposal`, `review` and `release` as well.
