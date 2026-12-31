# Accounts with a password

A server can keep accounts of its own, so that it needs no Google, Keycloak or the like. That's how it is without an identity provider, and also next to
one if `EXCALIPANEL_ACCOUNTS` is `yes`.

![Signing in](screenshots/483-sign-in-with-a-password.png)

## The first one

Set `EXCALIPANEL_OPERATORS` to your mail address. When the server starts and nobody has been here yet, it says an address where you choose a password.
It works once, and within three days. Another start gives another one.

![The first account](screenshots/481-the-first-account.png)

On a NAS you're asked for the password while you [set it up](nas.md).

## Others

Nobody can make an account by themselves. Invitations, domains and who runs the server all go by mail addresses here, so **there's only an account for an address
that's known to be somebody's**. There are two ways to one:

- **Whoever runs the server makes it**, under **This server > Accounts**. The other person gets a mail, or you get an address to pass on
- **An invitation that this server mailed.** Whoever opens it has that address, so they choose a password right there

![An account is made](screenshots/482-an-account-is-made.png)
![Invited, and new here](screenshots/485-invited-and-new.png)

If an admin passes an invitation on by hand, it makes no account, as the admin has seen it too. Only if they also run the server it does.

## Passwords

- At least 10 letters or signs. What's guessed first, and what's close to your name or your address, isn't taken. There are no other rules
- To change it, go to your own page. Everything else that's signed in with your account is signed out then, and assistants that you let in have to ask again
- If you forgot it, **Forgot it?** sends you a mail. Without mail, ask whoever runs the server for an address to choose another one with

![Another password](screenshots/484-another-password.png)

What's kept is worked out from the password with Argon2id, and nobody gets back from that to the password. After 8 wrong ones for an account from the same place it's closed for that
place for 15 minutes, and after 40 for any account. For all places together it's 200 for one account, but a browser that somebody signed in with before still lets them in then, so that others can't keep them out. A cookie remembers
that for half a year. The answer is always the same, whether there's such an account or not.

If a proxy is before the server, say which one in `EXCALIPANEL_PROXIES`. Otherwise somebody on the same network can say they're somewhere else each time. On a NAS that's set already.

The address in an invitation is a page of its own, so a proxy that writes a log has it in there. It's good for one account, and only until it's used. Addresses for choosing a password are in no log.

There's **no second factor**. If the server can be reached from the internet, and that worries you, use an identity provider that has one.

## Looking after them

![The accounts](screenshots/486-accounts.png)

**Turn off** signs somebody out everywhere, and they can't come in again: not by the single sign-on of an organization either, and assistants that they let in stop. What they made stays, and so does their place in organizations. All of this is in the record of the server.

| At the server | |
|---|---|
| `excalipanel-server accounts` | Lists them |
| `excalipanel-server person <address> <name>` | Makes one, and gives an address to choose a password at |
| `excalipanel-server new-password <address>` | Gives such an address again |
| `excalipanel-server set-password <address>` | Takes the password from the standard input |
| `excalipanel-server without <address>`, `with <address>` | Turns one off, and on again |

## From an identity provider to these

`excalipanel-server accounts-from-provider` gives everybody who came in by the provider an account. They stay the same people, with all they had. If two have the same address, it's for the one who was here last. It prints an address for each of them to choose a password at. Do this with the
provider taken out of what's set. On a NAS that was set up with Dex it's `./excalipanel.sh accounts`, which makes a backup first.

Next to a provider, somebody with an account here signs in with that only. By the provider they'd be somebody else with the same address, so that isn't let in.

## What shows it

`service/tests/accounts.rs` and `reviewed_accounts.rs` have what works and what mustn't: an address that somebody only says is theirs, an invitation that's used by whoever sent it, guessing, pages of others, links that are used twice or late, and
accounts that are turned off while they're in use. `accounts_in_a_browser` in `service/tests/browser.rs` does it all in Chromium.
