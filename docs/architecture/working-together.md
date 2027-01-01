# Shared landscapes in the app

How to work on a landscape with others. How it's built is in [sharing](sharing.md), and [how to run a server](../../service/README.md)
is next to its code. Files of your own need none of this, and nothing is sent anywhere unless you publish it.
If your server has it, all of this can also be done [in a browser](browser.md), without the app.

## Signing in

**Shared landscapes** is on the page that the app starts with, in the menu next to the name of a landscape, and among the commands
(Ctrl+/). Give the address of your server, and go on in your browser. The app never sees your password.

![The address of a server](screenshots/370-sign-in.png)

The address has to begin with `https://`, unless the server is on this computer. The app keeps your session locked with the keyring of your
desktop. Where there's none, you sign in again each time you start the app, and it says so.

Then you see the landscapes that you may open. Whoever is an admin can make a new one.

![The list of landscapes](screenshots/372-shared-landscapes.png)

**Boards** beside them are [free drawings](boards.md) that several people draw on at once.

## Working

It's like a file, only that there's nothing to save. What you do is seen at once and sent behind that. Below the name of the landscape
it says how that goes, and who else is there. A click on somebody goes to where they are.

![Somebody else on the same diagram](screenshots/373-somebody-else.png)

- **Undo** takes back your own changes, and leaves what others did. If somebody changed the same since, or built on it, it says that it can't
- While you drag or write something, what others do waits until you let go
- To not be seen, turn off **Others see where I am** in the menu next to the name of the landscape
- Two people can change different fields of the same thing. If it's the same field, the first one stays, and the other's is
  put aside

![Something that couldn't be joined](screenshots/376-put-aside.png)

## Without a connection

You can go on. What you do waits on this computer, also if you close the app, and is sent once there's a connection. If you may
only look by then, none of it is sent, and you can still see what it was.

![Not connected](screenshots/374-not-connected.png)

## What you may do

If you may only look, there's nothing to change things with. What's locked by its owners can be read, and it says whose it is. Owners
and admins turn that on and off below what's known about an object, with **Only its owners change it**.

![Only to look at](screenshots/375-only-to-look.png)
![Locked by its owners](screenshots/378-locked.png)

AI is only used on a shared landscape if its organization lets it be, and only the models it names, if it does. Without a connection it isn't. That goes for AI apps that work
in Excalipanel as well. What they do there has the same rights as you, and is sent under your name.

Teams and technologies of [your organization](organizations.md) are offered along with those that the landscape has already.

![From the organization](screenshots/387-from-the-organization.png)

**Open in the app** on the pages of the server is a link that begins with `excalipanel://`. If you aren't signed in at that server, the app shows you its address and
asks first. Any page can have such a link, so look at the address.

An admin can have it be so that a landscape is [only changed by proposals](releases-and-reviews.md#only-by-proposals), which others approve.

### People of a team

A click on a team at an object shows who's in it, with what they may do. Admins also see the mail addresses, to copy one. On the page **Teams**, admins put people in and take them out.
A team that's only a name in this landscape has nobody in it.

![Who's in a team](screenshots/699-who-is-in-a-team.png)

### Inviting somebody

**Invite somebody…**, in the menu next to the name of the landscape, asks for a mail address and what they may do. They only get this landscape. If the server sends no mail, there's an address
to pass on. It's there for admins, and for editors if the organization lets them.

## What everybody does

- **Pins** are for everybody. Whoever may change the landscape says what's pinned and in which order, and others see it at once. It's kept beside the landscape: it's no change of it, isn't in its history, and
  needs a connection. A file has the pins of whoever uses this computer. What you had pinned yourself on a shared landscape before stays on your computer, and is only used with a server that's older
- **Used most** on the overview is what everybody opened and changed in the time that's chosen, and by how many people. Diagrams and flows can be sorted by it

![Pinned for everybody](screenshots/697-pinned-for-everybody.png)
![What everybody did](screenshots/698-what-everybody-did.png)

## Getting a file there, and back

**Publish to a server…** in the menu next to the name shows what goes where before anything is sent. Your file stays as it is, and goes on by itself.

![Before publishing](screenshots/377-publish.png)

- Paths on your computer, mail addresses and keys are taken out of all texts, and links to files become empty
- Its history stays with you. Versions and open proposals go along if you want them to
- Teams that the server has already are taken for the same if they have the same name
- If the connection breaks, publish again: there's still only one

**Make a copy as a file…** gives you a file of your own with how it is on the server. The server is asked first, so without a connection there's none.
What you do in the copy goes nowhere else.

## What stays on this computer

A copy of each shared landscape that you had open, so that it's there at once the next time. Signing out deletes these, and asks first if something in
them isn't sent yet. So does somebody
else signing in at the same server. If you lose access to a landscape, its copy is deleted as soon as the app hears about it.
