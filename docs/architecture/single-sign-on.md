# Single sign-on

An organization can have its people sign in with the identity provider of their company, by SAML 2.0. That's under **Single sign-on** on the page of an
organization, for its admins. Everybody else signs in with the provider that the whole server has, by OpenID Connect.

![Single sign-on, before it's set up](screenshots/430-single-sign-on.png)

## What it's good for

- People who leave the company don't get in any more once it's **needed**
- Nobody has to be invited, if you want that, and groups at the provider can decide who may do what
- [Links](links.md#only-for-people-who-sign-in) can be only for people who say who they are

What a provider says counts in **your organization and nowhere else**. Its admins could have it say anything, so somebody who comes in by it is themselves here, and
nobody in other organizations, also if they're in these too: they don't see them, can't change their name or end their other sessions, and don't count as somebody who
runs the server.

## Setting it up

1. **Show that your domain is yours**, in the settings, with a [record in the DNS](organizations.md#by-the-address-at-work). Only people with an address at one of your domains get
   in, whatever the provider says of others
2. **At your provider**, make an application with the two addresses that the page shows, or with the metadata of this server
3. **On the page**, give the address of the provider's metadata, a file with it, or its parts one by one
4. **Try it.** You sign in at your provider, and the page tells what came: the address, the name, the groups, and everything else there was. If it went wrong, it tells
   why. Nobody else notices any of this
5. **Use it from now on.** That's only possible once a trial went well

![It works](screenshots/431-it-works.png)

What's changed later is prepared and tried the same way, while the one before goes on. If it's another provider, what the one before said isn't worth anything any more, so everybody signs in again. If people are called something else
from then on, the trial says so, and they're found by their address once more.

| | |
|---|---|
| **Microsoft Entra ID** | Enterprise applications → New application → Create your own → Single sign-on → SAML. *Identifier* is the entity ID, *Reply URL* the address for answers, *Sign on URL* the start. Take the *App Federation Metadata Url*. Its usual claims fit as they are. For groups, add a group claim: Entra sends their object ids, so use these as names |
| **Okta** | Applications → Create App Integration → SAML 2.0. *Single sign-on URL* is the address for answers, *Audience URI* the entity ID. Name ID format *Persistent*. Add the attribute `email` with `user.email`, and `displayName` with `user.displayName`. For groups, add a group attribute called `groups`. The *Metadata URL* is under *Sign On* |
| **Google Workspace** | Apps → Web and mobile apps → Add app → Add custom SAML app. Download the metadata, and give it here as a file: Google has no address for it. *ACS URL* is the address for answers, *Entity ID* the entity ID, *Start URL* the start. Tick *Signed response*. Map *Primary email* to `email`, *First name* to `firstName` and *Last name* to `lastName`, and groups to `groups` |

These are written from what the three say about themselves. **It was tried with a real Keycloak, and not with these three**, as that takes an account at each.

### What has to come

- An answer by HTTP POST, to a question from here. Clicking on a tile at the provider works too: it isn't used itself, as anybody could have sent it, but has the server ask
- A signature on the response, the assertion or both, by RSA (2048 bits or more) or ECDSA, with SHA-256 or longer. **SHA-1 is refused**
- A name for somebody that stays the same (`NameID`). A transient one is refused
- The mail address, as `email` or by one of the names that Entra, Okta, Google, Keycloak and Shibboleth have for it. The name and the groups are optional

What's encrypted can't be read, so turn encryption of assertions off. It's sent by https, and signed.

## Who somebody is

The first time, whoever comes in is taken for the member with the same address. After that it goes by what the provider calls them, and never by the address alone, as that can be somebody
else's one day. So if somebody's account at the provider was made anew, they're refused until an admin chooses **Forget** next to their name.

Whoever isn't a member yet gets in if they were invited, or if you allow it for everybody the provider lets through. Somebody who was taken out needs an invitation.

**Groups** decide anew each time that somebody signs in: the one that gives most counts. Whoever is in none of those that you named gets the same as somebody new. The last admin stays
one whatever their groups say, and so does whoever gets in if the provider fails.

After some days, a week if nothing is set, somebody has to sign in again. If the provider says that it's earlier, it's earlier.

## Needing it

![Who still gets in if it fails](screenshots/433-need-it.png)

As long as people can also sign in the other way, somebody who left could still do that. **Need single sign-on** ends it:

- Every session that didn't come this way is worth nothing here from that moment, also in the app. Whoever has the app open is asked to sign in again. What they did and couldn't send yet is
  kept, and sent after it
- [Assistants](assistants.md) of somebody stop as soon as that person hasn't signed in for as long as a sign-in counts
- [Keys](api.md) belong to the organization and not to a person, so they go on. Revoke those of people who left

### So that nobody is locked out

- It can only be needed once you came in by it yourself, in this session
- You choose **an admin who still gets in the other way**. They stay an admin until you've chosen somebody else. That they came in without it is in the [log](audit-log.md)
- A certificate that ran out still counts. Many providers go on with it, and nobody would get in from one moment to the next
- The certificate that the provider signed with last can't be removed, nor the last proven domain
- An organization that has single sign-on always has an admin who can also sign in without it. The last one can't leave, or be made something else
- If all of that fails, whoever runs the server can let everybody in without it: `excalipanel-server without-sso <organization>`, and name an admin: `excalipanel-server make-admin <organization> <address>`. The id is in the address of the page. The server can run meanwhile

### A new certificate

With the address of the metadata there's nothing to do: it's looked up each day, a new certificate is taken along with the old one, and the old one goes once it isn't used any more. If it can't
be looked up, all stays as it is, and the page says so.

By hand: **add the new one first**, then have the provider use it, then remove the old one. Admins get a mail 30 days, 7 days and a day before the last one ends.

## Turning it off

People sign in the other way again. Whoever only ever came in by single sign-on is known again by the same confirmed address, if it's at a domain of yours, also if they've had an account of their own here.

## How it's checked

An answer comes by way of the browser of whoever wants in, so all of it can be made up.

- Only the very text that was signed is read, as it was signed, and not the document that it came in. So nothing that somebody wraps around a real answer is ever looked at
- It has to be from this provider, for this organization, sent to its address, an answer to a question that this server asked in the last ten minutes, and within its time. Clocks can be three minutes apart
- Each question is answered once, and only in the browser that it began in
- A text with a DTD is refused, and so is one that's too long, or made so that reading it takes all memory. Nothing is read at all that isn't an answer to a question from here. Whoever asks again and again only pushes out
  their own questions. Where browsers and the server are sent is checked like a [webhook](api-events.md): nothing inside of the network is asked for metadata, unless whoever runs the server allows it

The signature is checked by [samael-crypto](https://crates.io/crates/samael-crypto). The answers in the tests are signed by another implementation, so that a mistake would have to be in both.
To try it with a Keycloak on your own computer at port 8181: `cargo run --release -p excalipanel-demo`, where `example.com` is proven already.

## Not there

Ending the session at the provider along with the one here, signed questions, encrypted answers, several providers for one organization, and SCIM, which would take people out by itself. Without that,
somebody who left stays in the list of people until an admin removes them, but doesn't get in.
