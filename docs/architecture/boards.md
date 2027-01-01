# Boards

A board is a free drawing on a [server](sharing.md): all that the app has for drawings, and nothing that has to be right. Several people draw on
one at the same time. It's for what comes before a model, such as a workshop, and what's on it can become objects and connections later.
Drawings in files stay what they were, and need no server.

![A board with two people on it](screenshots/870-two-on-a-board.png)

## Finding one

On a computer, **Boards on a server…** is in the menu **File**, and the window with the shared landscapes has **Boards** beside them. In a
browser, each organization has a page **Boards**. Both show a picture of each, what it's called, who changed it last and when, and the landscape that it's in.

![The list in the app](screenshots/872-the-list.png)
![The page of the organization](screenshots/880-boards-of-an-organization.png)

- **New board…** makes an empty one. On a computer it can have the drawing that's in front, and in a browser **Upload a drawing…** takes a
  file of Excalidraw. What's in the file or the drawing stays as it is, and has nothing to do with the board after that
- **Folders** have names such as `Workshops / Spring`. There's nothing to make first: a folder is there as long as a board is in it
- A board is **in a landscape**, or **beside them**. That decides [whom it's for](#whom-its-for)
- **Make a copy** makes another board with all that's on this one now
- **Deleted** boards can be had back for 30 days, by whoever could delete them. Links to one show nothing meanwhile, and work again after that
- **Download it**, or **Save a copy as a file…** in the app, gives an `.excalidraw` file with its images. Nothing in it leads back to the server

## Drawing together

Everything is there that [drawings](../../README.md) have. There's nothing to save: what you do is seen at once, and sent behind that. Others see it
within a second, and you see where their pointers are. A click on somebody at the top goes to where they are.

- **Different things never get in each other's way.** Also of the same thing what only one of you changed is as that one has it: if one
  moves a shape and the other colours it, it's moved and coloured
- **If both changed the same**, one of them counts, and it's the same one for everybody: who changed it more often, and then by chance
- **What's written is never thrown away.** If two write in the same text at once, the words of both are in it, each once. What somebody wrote in stays, although
  somebody else deleted it meanwhile. Without the shape that it was in it's a text by itself. If two begin to write in the same empty shape at once, one text is in it
  and the other one below it
- While you hold something, what others do waits until you let go. While you write, it goes on, and what others write in the same text goes in between yours.
  They see your text once you're done with it
- **Undo** takes back what you did and nothing else. What others did to the same things since stays, and what they deleted stays away

### Without a connection

Go on. On a computer it's kept over a restart too, and a board that was open opens without a connection. Once there's one, it's put together by the same rules. In a
browser it's only in the tab until it's sent, and the browser asks before that's closed.

If you may only look at the board by then, or it's full, the board is as the others have it, and what you did is in a drawing of your own beside it.

![Without a connection](screenshots/874-not-connected.png)

## Objects of landscapes

**Put an object of a landscape on it…** looks for one by name in all landscapes that you may see. On the board it's a box that can be moved, coloured and connected like others.
It shows the name and the kind as they are now, and if you select it, there's **Go to it**.

![Objects on a board](screenshots/873-objects.png)

All that the board knows is which object it is, and never what it's called. Each time somebody looks, the server tells what they may know:

| | It says |
|---|---|
| Whoever may look at the landscape | The name, the kind, and the landscape |
| The same, and the object was deleted | That it isn't there any more, and where it was |
| Whoever may not, guests, and pictures in lists | That there's an object of a landscape, and nothing else. That's also said of one that never was there |

## From a board to a model

**Make objects of what's drawn…** on a board asks for a landscape. What's on the board is put onto the diagram that opens there, and then you're asked what each shape stands for, as
with any [drawing that's brought in](guide.md): a new object, one that's there already, or only a sketch. Arrows between them can become connections. Objects of that landscape are known to be
those. Of objects of other landscapes only the box comes along, without a name, as not everybody here may know it. In a landscape, **Bring in a board…** does the same from the other side. The board stays as it is.

![What do these stand for?](screenshots/876-what-they-stand-for.png)

## Whom it's for

| | In no landscape | In a landscape |
|---|---|---|
| Look at it, save a copy | Whoever may look at all landscapes | Whoever may look at that one |
| Draw on it, rename it, move it to another folder | Whoever may edit all landscapes, and whoever made it | Whoever may edit that one |
| Say whom it's for, delete it, have it back | Whoever made it, as long as they may draw on it, and admins | The same |
| Make [links](#links) to it | As for landscapes: admins, and editors if the organization lets them | The same |

**Who it's for, and links…** leads to the page of the board on the server. There, people and [teams](organizations.md#what-a-team-may-do) can be named who may look or draw as well. With
**Only for those who are named here** it's for nobody else but admins, and nobody else is told that it's there. The most that somebody has by any of these counts, and viewers only ever look.

![The page of a board](screenshots/881-the-page-of-a-board.png)

- Editors and admins make boards. In a landscape it's whoever may edit that
- Whoever made a board in a landscape has no more of it than others there: if they may not see the landscape any more, the board is gone for them too
- It counts at once, also for whoever has the board open
- If somebody leaves the organization, what they were given is gone, and what they made stays, under their name
- It can't be commented on. Write a note onto it

### Links

Whoever has a link sees the board in a browser, without an account, and sees when it's changed. They can do nothing else. A link can have a password and an end, and can be
taken back. If [links need a sign-in](single-sign-on.md), so do these.

![A board by link](screenshots/883-by-link.png)

What they get is one picture that the server drew. There's no name of an object in it, nor an id, nor who drew what, and pictures in it have lost what was hidden in them.
What lies below something else, or is white on white, is in the picture all the same.

## For programs

`/api/v1/boards` [lists, gives, makes and deletes](api.md) boards, and `/boards/{board}/drawing` has the drawing. A key for some landscapes only gets to boards in these. One
that's only for some people is for keys with `admin` for all landscapes, and only these make such a board. What an assistant makes is as if whoever let it in had made it.

## Limits

| | |
|---|---|
| Elements on a board | 10,000 |
| Size of one element, and of all of them | 512 KB and 32 MB |
| Images on a board | 300, each up to 20 MB and together 200 MB |
| Boards of an organization | 2,000 |
| Links to a board | 50 |
| A board has a picture in lists with | up to 4,000 elements |
| What a link shows | boards with up to 60,000 letters, or as much as that in hatched areas and lines |
| Images that nothing shows any more are kept for | an hour after they were sent, and until the server tidies up |
| Deleted boards are kept for | 30 days |

### How long it takes

Measured by `how_long_it_takes` in `service/tests/boards.rs` and `tests/board.rs`, all on one computer with four cores that had other things to do, and with programs built for tests, which are slower than
those that people have:

| Elements on the board | It's all there after | Somebody else is told of a change after | The app needs to take one in | Its picture for lists |
|---|---|---|---|---|
| 1,000 | 0.13 s | 4 ms | 3 ms | 0.3 s |
| 4,000 | 0.3 s | 6 ms | | 1.3 s |
| 10,000 | 0.7 s | 20 ms | 45 ms | None |

## How it's built

```mermaid
flowchart LR
  subgraph app[The app, on a computer or in a page]
    ed[Editor] --- mirror[board/mirror.rs\nwhat the server has,\nand what's different here]
    mirror --- line[shared/board.rs]
  end
  subgraph server[The server]
    draw[boards/keeping.rs\ntakes it, or says\nthat it's too late] --> db[(Each element with the\nnumber of its last change)]
    rights[boards/rights.rs] --> policy[policy.rs]
    draw --> rights
  end
  line -->|these elements, as they are now.\nI had seen change 41| draw
  draw -->|change 42, in order| line
```

- **A board isn't a model**, so it has nothing of `Session`. It's an ordinary drawing in an ordinary tab, with an `OpenBoard` beside it
- **Kept by element.** Each has the number of the change that it's from. Whoever was away for a while is told only what's new since the last number that they know. Of
  what was deleted only the id is kept
- **Nothing is written over what nobody had seen.** A change says up to which number whoever sends it had seen all. If somebody changed one of these elements since, all of it is refused. The app takes
  in what it had missed, puts it together, and asks again. So the server never has to guess, and two servers' worth of rules can't come apart: how things are put together is
  in `src/board/join.rs` alone
- **The same once.** Each request has an id. If an answer is lost, the app asks with its number of what became of it, and doesn't count its own work as that of somebody else
- **What's above what** is a word at each element, its `index`, which sorts between those of its neighbours. Moving one to the front changes only that one. Files don't have these
- **Undo** keeps what each step changed and not how all of it was (`src/board/steps.rs`), and is put together with what's there now like something that somebody did

It's tried with two and three people at random, who draw, write, delete, undo, and lose their connection at any moment, with what they sent and with its answer: in the end everybody has the
same, and each word is there once. Without a network in `tests/board.rs`, over HTTP in `service/tests/boards.rs`, and with the app in `service/tests/boards_in_the_app.rs`.
