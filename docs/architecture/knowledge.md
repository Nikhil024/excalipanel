# What's known about things

All of this is at the side when you select an object or a connection, and in the [tables](inventory.md), for one or for
several at once.

## Documentation

The **caption** is the short text on the diagrams. The **description** can be as long as you like, and isn't shown there.
**Write in a window** opens it large, with the page beside the text. Diagrams have a description too: the sheet after the
name of the diagram opens it.

![A long description](screenshots/93-documentation.png)

It's written in Markdown: headings, bold and italic, lists, quotes, code, links and rules. Tables are shown as they're
typed. The text is kept exactly as you type it.

| Keys | |
|---|---|
| `Ctrl+B`, `Ctrl+I` | Bold, italic |
| `Ctrl+E`, `Ctrl+K` | Code, link |
| `Ctrl+M` | Text and page, only the page, only the text |
| `Ctrl+Enter`, `Esc` | Done. Both keep what you wrote, as one step to undo |

Nothing in it is ever run or loaded. HTML is only text, and an image is a link to it. **Copy** has all that's written about
something as Markdown, without links to files on this computer.

## Links

Objects and connections can have any number of links with a name: to the code, a runbook, a ticket. So a component leads to
its code without a diagram of its own. The menu after a link changes it and its place in the list.

- They lead to web pages (`http`, `https`), mail addresses, or files on this computer. Nothing else is opened, and nothing
  of another computer in the network
- You always see first where one leads
- Files are marked as `local`. A path such as `docs/runbook.md` starts at the project's file. Others who get the project
  can't open them, and they're left out of what's shared
- A file that isn't there is said to be missing. Programs aren't started

![Before a link is opened](screenshots/97-open-link.png)

## Tags

A tag is in a group, such as High in Risk. The **Tags** page makes and orders them, and gives groups an icon and tags a
colour. You can also type a new name where you add a tag: `Enter` puts it in the first group, and **in another group…** asks for one, which can be
new. The numbers tell what has a tag, and lead to it.

![Tags](screenshots/100-tags.png)
![A tag in a new group](screenshots/684-a-tag-in-a-new-group.png)

If you delete a group, its tags go with it, and are taken off everything. You see first what that is.

## Technologies

Add any number of technologies to an object or a connection. The first one gives an object its icon on the diagrams. If it
has several, click another to have its icon instead. It's the same on all diagrams.

![An object with three technologies](screenshots/104-technologies.png)

The **Technologies** page has those of the project, the most used first, and a catalog of about 200 with what each is and
its address. AWS, Azure, Google Cloud and Kubernetes are in it. It comes with the app and needs no network.

Each can have three addresses: its page, its documentation, and where it says what's new. The catalog only has the first, so the others are yours to fill in.

![Addresses of a technology](screenshots/686-addresses-of-a-technology.png)

It asks before something gets a technology that's unusual there, and adds it if you say so. That's a language, a framework or a client library on a system or an actor, something that
others run on (operations, network, platforms) on a component or code, and on a connection what isn't about how two things talk. It only knows that of the catalog.

![Odd at that level](screenshots/685-odd-at-that-level.png)

**About the icons:** they're the app's own, letters on a colour that stands for the category. They aren't the logos of the
products, as these have licences and trademark rules of their own. If you may use a logo, give the technology a picture:

- **Choose a picture** takes a PNG, JPEG, GIF, WebP, BMP or SVG of up to 4 MB and 4096 dots
- It's kept in the project as a small PNG, so it needs neither the file nor a network. Nothing else of the file is kept
- If the picture is ever missing, objects have the sign of their kind

### From its web page

At a technology with an address, **Fill in from kafka.apache.org…** asks that host for its page, and shows what it says about itself: a title, a description and a picture. Nothing is taken over that isn't ticked. What somebody wrote already isn't ticked by itself.

![What a page says](screenshots/921-what-a-page-says.png)

- **The button says who's asked**, and nobody else is. If the page leads to another host, that's told and not followed. A picture that's at another host is only asked for with a button of its own, which says which one
- Only the page's own tags are read: `title`, `description`, `og:…` and `twitter:…`, and the icons that it names. They're text here, whatever is in them
- A picture is treated like one from a file: up to 4 MB and 4096 dots, made into a small PNG with nothing else in it, and kept in the project
- Only computers on the internet are asked, and not those of your own network. A page can have 1 MB. What's packed inside of a drawing isn't unpacked
- On a shared landscape the server asks, up to 20 pages a minute for each person and 8 at once for all, for those who may change it, and only addresses that begin with `https://`. A browser without a server can't ask

**Replace everywhere with** has all that use one technology use another, in one step. Deleting one tells first what has it.
How much one is used is counted in objects and connections, however many diagrams they're on.

## Teams

The **Teams** page has the teams and what each owns. An object can have several. What's inside it isn't theirs because of that.

Teams are only names. They give nobody access to anything. Those of an organization on a server [have people in them](working-together.md#people-of-a-team).
