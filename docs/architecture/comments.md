# Comments, and how good a landscape is

People talk about a shared landscape where it is: on the diagram. Comments are only there for landscapes on [a server](working-together.md),
as nobody else would read them in a file.

## On a diagram

**Comment on something**, at the end of the bar at the top, waits for a click. On an object the marker goes along with it. In an empty place it stays there.
On a proposal it's about the proposal, and isn't seen on the diagram as it is now.

![Where a comment goes](screenshots/380-where-a-comment-goes.png)

It's a comment, an idea, a question, an inaccuracy or a to-do, which can be changed later. After an `@` the names of those who may look at the landscape are
offered, and Tab takes the first. Ctrl+Enter sends.

![Mentioning somebody](screenshots/381-mention-somebody.png)

A click on a marker opens it, to answer, resolve or keep it at the top of the list. A marker can be dragged to another place.

One that's kept at the top also shows the beginning of its text above what it.s on, so that nobody has to click to read it.

![A pinned comment](screenshots/687-a-pinned-comment.png)

At the end of the bar is how many are open on this diagram. A click lists them, and each leads to its marker.

![What's open on a diagram](screenshots/688-open-on-this-diagram.png)

![What was said](screenshots/383-a-thread.png)

| | Who |
|---|---|
| Comment, answer, resolve, open again | Whoever may look |
| Move a marker, change the category, keep it at the top | Whoever began it, and editors |
| Change what was said | Only who said it. It says that it was changed |
| Delete an answer | Who gave it, and admins |
| Delete all of it | Who began it, as long as nobody else answered, and admins |

## All of them

The page **Comments** has what's open, where you're mentioned, what's resolved, and what's new for you in all landscapes of the server. A double click goes to
the marker, and **All comments** in its menu leads back.

![The page with comments](screenshots/384-comments.png)
![What's new for you](screenshots/382-for-you.png)

If what a comment was on is gone, it's still in the list and says what that was. Going back to an older version changes nothing about comments.

![What it was on is gone](screenshots/386-what-it-was-on-is-gone.png)

A comment can become a [task](releases-and-reviews.md#tasks) for somebody, until a day. These have a list of their own, next to the others.

## Who hears of it

- Whoever is mentioned
- When somebody answers or resolves: who began it, and those who were mentioned before

Each hears of something once, and nobody of what they did themselves. If the server can send mail, it does so after a minute, unless you saw it by then or don't want mail
(turn that off on your account page at the server). Just before that it looks once more whether you may still look at the landscape. The mail says who it was and what it's about, but not what was said.

The same list has what's new about [what you follow](releases-and-reviews.md#following), proposals and tasks. By mail you only get that if you [want it](releases-and-reviews.md#mail).

## Health check

This page has what isn't known about objects and connections yet, and what people say isn't right, all or for one domain. Each line leads to
where it can be mended, and goes away once it is.

![Health check](screenshots/674-how-complete-and-how-right.png)

### Two numbers

They're at the top of this page, on the overview, and in the menu at the name of each diagram, which leads to the page for that one.

**How complete it is** = what's known / what could be. Each object is asked for a caption, a description, a technology, a team, a diagram that it's on, and a diagram of what's in it if it's of a kind
that has one. Each connection is asked for a name, a description, a technology and a diagram. That's what **Missing** counts [in the tables](inventory.md#whats-missing). Groups and nodes aren't asked for anything.
For one diagram it's only what's on it, and nobody asks whether that's on a diagram.

**How right it's thought to be** = what nobody has a reason to doubt / everything. That's all objects, connections and diagrams. The reasons are:

| Reason | |
|---|---|
| An open comment that's an **inaccuracy** or a **question** | For the object it's on, or the diagram if it's on none. Other kinds of comments say nothing about whether it's right, and those on proposals are about these |
| Nobody opened or changed it for **182 days** | An object or a connection counts as opened with any diagram it's on. Half a year, so that what a team goes through every quarter isn't there. If it isn't known when something was made, that's no reason |
| It's **removed**, and still in use | A connection that isn't removed goes to it, from it or through it, a flow tells of it, or it still runs somewhere |

- **Nothing is weighed.** Each thing to know counts as one, as nobody can say for others which of them they'd miss most. And something with three reasons counts once, so the number says how much there is to look at
- Both are rounded down, so 100 % is only there if nothing is left. If there's nothing to tell by, there's no number
- On a server, what was opened is what everybody did. In a file it's only what you did on this computer, and there are no comments
- They're for finding out what to do next, and not for comparing teams. Whoever writes "x" in each description gets a complete landscape

![Of one diagram](screenshots/680-of-one-diagram.png)
![In the dark](screenshots/694-how-complete-in-the-dark.png)

## Where it's kept

Beside the landscape on the server, and nowhere else. There's none of it in versions, copies, files, exports or links.
