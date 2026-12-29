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
