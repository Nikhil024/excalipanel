# AI in the app

The app can ask an AI service to explain parts of a model, to suggest texts for them, and to read a picture of a domain map. All of it is off
at first, and nothing works differently without it. For AI apps that connect to this one, see [agents](agents.md).

## Turn it on

![The preferences](screenshots/211-ai-preferences.png)

In **Preferences, AI**, below **Architecture projects**:

- **Let AI explain models and suggest texts for them**. As long as that's off, nothing is sent, whatever you click
- **Also let it read pictures** is a switch of its own
- **Ask the service above** uses the service and key that you chose for drawings. You can choose another model for architecture
- **Only ask a model on this computer** takes an address of this computer and nothing else, such as that of Ollama. It gets no key, and no
  proxy of the system is used for it. Whether the program there sends anything on is up to that program

Keys stay where they were: encrypted, with your other settings. They're never in a project.

## What's sent

![What goes out](screenshots/212-what-goes-out.png)

Each time, you see what's sent before it goes, word for word. The window is made of the very request.

- It has what you selected, what that's connected with, and decisions about it. Not the whole model
- Only decisions that were accepted go along, or once were. Drafts and rejected ones stay here, as in [exports](exchange.md#leaving-out-whats-private)
- Mail addresses, also those in links, paths on this computer and links with a key are taken out. That goes by how things are written, so
  look through it. Names in paths can have spaces, so sometimes a few words after a path go too
- Signs that nobody can see are taken out, so nothing is sent that the window doesn't show
- Leave out whole domains with the boxes at the top. Then nothing of them is in it, neither decisions and flows that have to do with them as
  well, and only that something was left out is said. It's remembered for the project on this computer. A text about something else can
  still name them: look for that
- Cancelling changes nothing, and an answer that comes later is thrown away

## Explain

![An explanation](screenshots/217-explained.png)

Select one or more things, or nothing for the diagram, and choose **Explain…**. Each statement has what it was told from below it, and a click
leads there.

- A statement can only lead to what was sent. If it refers to anything else, it says so in red instead of leading somewhere
- Each has 12 sources at most
- If it's about things that the model doesn't connect, that's said too. **Not known** has what the model itself lacks, such as an owner
- The app can't tell whether a statement is true, only what it leads to. Read it with that in mind

## Suggest texts

![Suggestions](screenshots/216-one-taken-over.png)

**Suggest texts…** has a caption and a description for objects, and descriptions for connections and diagrams. You see what's there now and what's
suggested, and can change it. Each is taken over by itself, and is one step to undo. Nothing but that field changes.

## Read a picture

![A picture and what was read](screenshots/221-read-from-a-picture.png)

**Read a picture of a domain map…** is in the menu of the landscape. It takes a photo or a drawing of domains, bounded contexts or systems. The
picture is made smaller first, and loses all that's noted in it, such as where it was taken.

- What isn't clear has a number, both on the picture and in the list. It stays out unless you type its name, or say that it's right
- Nothing is kept before **Take over**, which is one step to undo
- The places on the picture are what the service says, and can be off

## In the browser

[In a browser](browser.md) the same is there, but for reading pictures. What's sent is shown before it goes, as in the app, and Preferences, AI has what there is to choose.

![A service of your own, in a browser](screenshots/890-a-service-for-this-page.png)
![What's suggested](screenshots/892-suggested-in-a-browser.png)

- **The page asks the service by itself.** Neither the key nor what's sent goes through the server with the landscapes, and that never learns what was asked. It only has the address of the service, such as `https://api.example.com`
- **The key is forgotten** once the page is closed or loaded again, unless you choose **Have this browser remember the key**. Then it's in that browser, for you and for this service only, and
  nowhere else. It isn't encrypted there: whoever can use your browser can read it, so don't do that on a computer that others use. Signing out on the pages of the server has it forgotten, and so does taking the
  tick away
- **A key is for one address.** If you change the address of a service of your own to another server, the key is forgotten too
- **Let it ask this service** has to be clicked once, and the page loaded again. Until then the browser refuses to let the page ask anything but its own server
- **Some services don't let pages ask them.** That's for the service to decide (it's called CORS), and nothing here can change it. The page says so, and the key and the question don't get there. Use the
  app on a computer then. For a model on your own computer, its program has to be told to let this address ask it, such as with `OLLAMA_ORIGINS`
- Organizations that don't allow AI don't have any of this, and the page can't ask anybody then

![A service that lets no page ask it](screenshots/893-it-lets-no-page-ask.png)

**What had to be opened for it.** The page has a policy for what it may load and ask, and that was only its own server. Now one address more is in `connect-src`, and only for whoever chose it, for
what they chose, in organizations that allow AI. It's always one and never a pattern, without a path, with `https` unless it's this computer, and made of the name and the port alone, so nothing else
can get into the policy. Everything else in it is as before: no scripts, frames or pictures from elsewhere. A flaw in the page that lets somebody run a script could
reach this address as well from then on, and read a key that's in the page.

**Why not by the server?** The other way was a service that an admin sets up, which the server asks for everybody. Then there's one key that all can use up, the server sees every question, and whoever runs it has to
keep that key. A page can do without any of that, so it does.

It was tried with a service made for the test, with one that lets pages ask it and one that doesn't. Nobody has asked a real one from a page with a real key yet.
