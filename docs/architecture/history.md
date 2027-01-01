# History, versions, proposals and decisions

These are pages of a project, next to Objects and Flows. All of it is in the project's own file, and works without a network.

## History

![The history](screenshots/151-history.png)

**History** notes each change: who, when, at which revision, and what each field was before. A change of many things at once
is one line, with all that it touched when you click it. **History (n)** in the inspector, in a table and in the menu of a
diagram's name only shows what was done to that one thing.

- Who you are is what you type below **Your name** on this page. It's empty at first, and it's written into the project from
  then on, so others who get the file can read it
- Keys, passwords and links with one in it are left out of what's noted. Moving things is noted as such, without the numbers
- A change of more than 400 things notes the first 400, and how many there were

## Versions

**Keep a version…** keeps all of the landscape as it is: objects, diagrams with their layout, flows, tags and decisions. Its
name and notes can be changed later, and nothing else.

![Looking at a version](screenshots/153-looking-at-a-version.png)

- What's shown is chosen at the top of the project's panel: **As it is now**, a proposal or a version. All tabs of the project
  go along, and come back to where they were
- A version can only be looked at. That's so in the window, with the keyboard and for AI apps. **Duplicate as a new landscape** makes one from it that you can change
- **Mark what differs** marks what's different now: blue is changed, red is gone by now
- The page of a version lists all that changed since. **For what** lists only what has to do with one object, split into what's
  in it, connections that go out of it, and what others use as well
- **Time-lapse** shows all versions one after the other, [as a short film](motion.md#time-lapse) that can be exported

### Going back

![Going back](screenshots/155-going-back.png)

**Go back to this…** first shows what comes back, what changes and what goes away, and asks why. How it is now is kept as a
version first, so there's a way back. Decisions, proposals and the history stay. It's one step to undo, and the file changes
only once you save.

You can go back with the whole landscape, but **not with a part of it**. Objects, tags and connections are shared between
diagrams, so a part of an old state could lead to things that aren't there any more. Compare the part, and change it by hand.

### Versions by themselves

**Keep one once a week** on the History page is off at first. It's for Friday at 17:00 unless you choose otherwise, by the clock
and the time zone of the computer.

- If the app or the project was closed then, the version is made when you next open it, and has the day it was due in its name.
  There's one for the last week that's due, and none for the weeks before
- There's never a second one for the same day, whether you restart or change the clock
- A project with nothing unsaved is saved with it, unless something else changed the file since. Otherwise it waits for you to
  save
- The page shows when the last one was made and when the next is due

## Proposals

A proposal is a copy of the whole landscape to try something out on. Start one with **New proposal…** on the page **Proposals** or
in the menu of a diagram's name. There can be several at once.

![A proposal](screenshots/159-a-proposal.png)

- What you add in it is **Future** at first. The type of what was there before stays, and so does what it's in: these are
  decisions about how things are
- You go on in it over all diagrams, tables and flows until you choose **Back to now**
- **Before** and **Proposed** switch between how it was when you started and how it is. **Mark what differs** marks what's new
  in green and what's changed in blue
- Its page lists each change. A click leads to it, on the diagram it's on or to the step of a flow
- **Archive** puts it aside: it can still be read, but not found with the search. Deleting asks first, and leaves everything
  outside of the proposal as it is

### Merging

![Merging](screenshots/163-decided.png)

**Merge…** compares three states, field by field: how it was when the proposal was started, the proposal, and now.

- What only one side changed is taken over by itself. Lists such as tags have what either side added
- Where both changed the same, you choose. Nothing is chosen for you, and until all is, there's no merging
- That's also so if one side deleted what the other changed or used since. Keeping something keeps its connections and its
  places on diagrams too, and bringing something back brings back what it's in
- What can't be there, such as something new inside of what's gone, or a name that's taken by now, can only be left out. If you
  bring back what it needs, it fits again, and isn't asked about any more
- **All as proposed** and **All as now** decide everything at once. You can still change each after that
- A decision that was accepted meanwhile stays as it was accepted. If the proposal accepts one whose text was changed since, you
  choose which text counts. New ones get the next numbers if theirs are taken
- If something is changed while the window is open, by an AI app for example, you're asked to look again. What you chose about
  something that's another now is asked again
- It's one step to undo, and its outcome is a version. The file is saved right away; if that fails, or if something else changed
  the file since, nothing was merged

## Decisions

![A decision](screenshots/165-a-decision.png)

**Decisions** has what you decided about the architecture, and why: title, summary, context, decision and notes. The last three
can have Markdown.

- It starts as a draft. **Accept** and **Reject** note who did that and when. Something rejected can be taken up again and changed.
  Something accepted stays as it's written: only **Superseded** or **No longer applies** can follow, or a new decision
- Link web pages, objects, diagrams, proposals and earlier decisions. What isn't there any more is still listed, and says so. A
  proposal that was archived opens as it is, and never how things are now in its place
- An object lists the decisions about it in the inspector. The search finds them too
- Decisions are in versions, in proposals and in copies of a landscape. A copy leads to its own objects, and to no proposals

On a shared landscape proposals can be [reviewed](releases-and-reviews.md#reviews-of-proposals), and it can be so that [nothing is changed without one](releases-and-reviews.md#only-by-proposals).

What of all this goes into exports is in [import and export](exchange.md#versions-and-proposals).
