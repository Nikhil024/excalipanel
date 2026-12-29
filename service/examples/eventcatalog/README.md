# A link in event documentation

[`events/OrderPlaced/index.mdx`](events/OrderPlaced/index.mdx) is a page of [EventCatalog](https://www.eventcatalog.dev) about an event, with a
flow from a landscape in it. It's an example of our own, and nothing of EventCatalog is in here.

![A flow in EventCatalog](../../../docs/architecture/screenshots/324-played-in-eventcatalog.png)

## How to do it

1. Make a [link](../../../docs/architecture/links.md) to the flow or diagram, and allow the address of your catalog for it (`hosts`), such as
   `https://catalog.example.com`. While you write, that's `http://localhost:3000`
2. Open the link, choose **Share**, and copy the code
3. Paste it into the `.mdx` file of the event, service or domain, on a line of its own. It has to begin with `<iframe` and end with `</iframe>`

No component is needed: a plain `<iframe>` in the page is enough. With a width of `100%` it's as wide as the text.

The address is in the source of the page, and in all that's built of it. So whoever can read your catalog or its repository has the link. If that's
more people than should see the diagram, give the link a password.

## What was tried

With `@eventcatalog/core` 5.25.1, made by `@eventcatalog/create-eventcatalog` 4.6.5, built as static pages and shown in Chromium 159 on Linux:

- The code that's copied goes through the build as it is
- It's refused as long as the page isn't allowed for the link, and shown after that
- The flow is played, the frame gets narrow along with the page, and once the link is revoked nothing is left of it
- With a window as narrow as a phone, this catalog left its lists at the side, and only 112 dots for the text. That's too narrow for any diagram. **Open in
  a tab** helps then

`service/tests/browser/eventcatalog.cjs` does this. It isn't part of the tests, as it takes a catalog:

    EXCALIPANEL_KEEP=/tmp/keep.json cargo test -p excalipanel-service --test browser -- --ignored
    # put links.flow.embed of that file into the page, then `npx eventcatalog build` and serve `dist`
    node service/tests/browser/eventcatalog.cjs /tmp/keep.json http://localhost:4300/docs/events/order-placed/1.0.0

**Not tried**: its server mode, its own sign-in, its components for other programs (a link isn't one of those), other versions, and other
programs with MDX. In Docusaurus, which reads MDX as React does, `style` has to be written as `style={{ border: 0 }}`. That's from how React works, and wasn't tried.
