# Organizations on a server

For landscapes that several people work on, a [server](sharing.md) has organizations: who's in them, what they may see, their teams, and
what's allowed. You look after them in a browser, at the address of the server. The landscapes themselves open in the app.

![The first page](screenshots/341-first-page.png)

**Open in the app** begins the app with that landscape. Browsers don't tell whether there's an app for it, so once you've clicked, the page
says what to do if nothing happened. On a phone, open the page of the landscape on your computer later: it has an address of its own.

## Getting people in

### Inviting

**Invitations** takes several mail addresses at once, a role, and what they may do: with all landscapes, also later ones, and something
else for some of them. For only two landscapes, choose *Nothing* for all, and *View* or *Edit* for these two.

- An invitation is for one address. Only whoever is signed in with it can accept, so it doesn't matter who else sees the mail
- It works once, for 14 days. Sending it again gives it 14 more. You can withdraw it at any time
- If it doesn't work, the page says why: it ran out, was used or withdrawn, or is for another address than the one they're signed in with
- If the server sends no mail, you get the address of the invitation to pass on yourself. **Get its address** does the same if a mail got lost
- 50 at once, 300 in a day, and 5 to the same address in a day

Admins invite. Whether editors do too is in the settings; they can't give more than they have, and see only the invitations they made. If
somebody is taken out, or may do less from then on, the invitations they made and that nobody accepted yet are withdrawn.

### By the address at work

In the **settings** you can say which domain is your company's. To show it, whoever runs your DNS adds a TXT record that the page tells, at
`_excalipanel.` and your domain. Once it's found, people with a confirmed address there see your organization when they sign in, and can

- **ask to join**, and an admin lets them in or turns them down, with a reason that they read, or
- **join by themselves**, if you choose that. You also choose as what, but nobody becomes an admin this way

Only exactly this domain counts: not `mail.example.com` for `example.com`, and nothing that only looks like it. Domains where anybody can have an
address, such as `gmail.com`, can't be used. Whoever you took out has to ask, also if others join by themselves. Somebody who was turned
down can ask again after 30 days.

Admins get a mail when somebody asks, after three days, and after ten. That's all, however many ask, never more than one a day, and none once
it's decided. It's looked at each week whether the record is still there. If it's gone for three days, the domain doesn't count any more, as it
could be somebody else's by now.

### By single sign-on

With an identity provider of your company people come in by that, with what their groups there say, and nobody else does if you want that: see [single sign-on](single-sign-on.md).

## People and what they may do

| Role | |
|---|---|
| Viewer | Looks at landscapes and comments |
| Editor | Also changes those they're given to edit |
| Admin | Everything, in all landscapes. An organization always has one |

What each one may see is [in a table](sharing.md#who-may-do-what). It counts at once, also for what's open. Admins see mail addresses and when
somebody was there last; others see names, roles and teams. When you take somebody out, you're told first which locked objects that
concerns. What they did stays under their name.

## Teams

A team owns objects. What's locked is changed by its members and by admins only, see [what a lock is about](sharing.md#what-a-lock-is-about).
Admins make teams and say who's in them. Owners are chosen in the app, at the side of an object. A team lets nobody in anywhere, unless an admin [gives it something](#what-a-team-may-do).

- A team has one name. A new one is brought to all landscapes that know the team, and their history says who gave it. In a landscape nobody
  but an admin can call it something else, but an editor can have it own something there
- Everybody in the organization can look up **who owns something**, and who's in that team. They don't see mail addresses. How to reach a team can be
  in its description
- Before a team is deleted, or somebody leaves one, you see which locks that changes: only admins can change it, others who own it still
  can, or everybody who edits can. A deleted team can leave what it owns to another one, with its locks. Without that, its locks fall away

### What a team may do

**Access…** at a team gives it *View* or *Edit* for some landscapes. Everybody in it has that for as long as they're in it.

![What a team may do](screenshots/888-what-a-team-may-do.png)

- It only ever adds. Whoever has more by themselves keeps that, and if somebody is in several teams, the most of all counts. To keep a landscape from somebody, take
  them out of the teams that have it
- Viewers only look and comment, also if their team may edit
- **People** says at each who has more by a team, and by which. The page of a landscape has all who may do something with it, and why

![More by teams](screenshots/889-more-by-teams.png)
![Who may do what, and why](screenshots/894-who-may-do-what.png)

- It counts at once. Whoever is taken out of a team has what they only had by it closed, wherever it's open. So it is if the team is deleted, also if another team
  gets what it owned
- Groups of an identity provider can [put people into teams](single-sign-on.md). Then they also decide what these may do
- There's none for all landscapes at once. New ones are given to a team by themselves. A duplicate of a landscape is for the same teams, and a copy in another organization for none
- [Boards](boards.md#whom-its-for) can be given to teams too, on the page of the board
- It's in the [audit log](audit-log.md), as `team.changed` and `landscape.access-changed`

## Boards

Free drawings that several people draw on at once are under **Boards**. They have [a page of their own](boards.md).

## Copying to another organization

An admin of both can copy a landscape. First you see what's copied, what stays behind, and the new id of each thing. If somebody changes the
landscape meanwhile, you look at it again. The copy has nothing to do with the first one after that.

**What stays behind:** names of people, also in decisions; the history, versions and proposals; teams, owners and locks; comments; [boards](boards.md) in it; who may see
it; links to it; what apps and imports call things; links in it that have a key in them, lead to this server or to a file on a computer; and mail
addresses, keys and such links in texts, which say `(link left out)` instead. Pictures of technologies and drawings go along. **Look at names,
texts and pictures yourself:** nobody can tell that a project's name is a secret.

## What's used

The page of landscapes shows which diagrams and flows were opened and changed most, today, yesterday, in 7 or 30 days, or in all, for one landscape
or all of them. It's the same as the app has for your own projects, but of everybody.

- Opening something is one view. Having it open for a day is no more than that, and neither is a second tab, or coming back within half an
  hour
- Days are those of the server
- Everybody sees who changed something, and how many looked. **Who looked is only shown to admins**
- It's kept for 90 days who it was and on which day. After that only how often. What you opened last is only shown to you
- What you may not see is in no list, and you aren't told that it's there

## AI

At first AI may not be used on landscapes of an organization. An admin can allow it, for all models or only for those they write down. The app asks
the server each time before it sends something of a shared landscape to an AI, and no answer is a no. For AI apps that work in Excalipanel it goes by what the
server told last, which is at once when it changes, and by nothing without a connection. What you've set on your computer can make it stricter, but
never the other way round.

**This is a rule for the app.** Somebody who may read a landscape can also copy what's in it to another program, and no server can keep them
from that.

## Technologies of your own

Admins can add technologies that the app doesn't know, with a picture. Only the organization sees them. A picture is a PNG, JPEG, GIF, WebP, BMP or
SVG with up to 4 MB, and is made a PNG of 256 dots. An SVG is drawn once on the server, and nobody gets the SVG itself. Those with scripts,
filters, patterns or other pictures in them, or with more than 256 KB, aren't taken.

Admins can also say what the organization [decided about a technology](insights.md#the-radar-of-technologies), with a reason. All its
landscapes show that on their radar, unless something else was decided there. It isn't told to other organizations.

You can **propose one for all** organizations of the server. You have to say yes to that each time, and it's sent as it is then. Whoever runs the
server looks at it, sees which organization it's from, and takes it or says why not.

- If it's rejected, you keep it as it was, and read why
- If it's taken, all have a copy. Others aren't told whom it's from. If you change or delete yours, theirs stays
- If you change it while it's being looked at, the proposal is taken back

Landscapes have their own copy of each technology they use, so nothing in a diagram ever disappears because somebody tidied up a list.

## A look back at a year

If an admin allows it in the settings, everybody can have a page **Your year**, by turning it on under their own name. It tells how much was changed and looked at in the landscapes that they may see, and how much of it was theirs.
Nobody else is named on it, and nobody else sees it. Where they may not look isn't counted.

![A year](screenshots/477-a-year.png)

Who opened what is only kept for 90 days, see above. Of whoever turned this on, it's kept for each year how often they changed and looked at something in a landscape, and nothing more. Turn it off, and your name is gone from that.
What was more than 90 days ago when the server got this isn't in it.

## Who did what

Admins see who signed in, looked at something, changed or exported it, and what was done to people, links and keys, in the [audit log](audit-log.md). It can be sent on to where your company collects such things.
