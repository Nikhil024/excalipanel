# A server for shared landscapes

Excalipanel works without one. With one, several people work on the same landscape at the same time.
[What it promises, and how it's built](../docs/architecture/sharing.md).

**On a NAS or at home:** there's a folder with all it needs, and [a guide](../docs/architecture/nas.md). It takes a few minutes, and nothing outside of your home.

To try it first, without setting up anything: `cargo run --release -p excalipanel-demo`, on your own computer only.

## What it needs

- A computer that's always on, with a folder for its data. One program does all of it; there's no other database to set up. It can also use [Postgres](../docs/architecture/postgres.md), if you have that anyway
- Your mail address in `EXCALIPANEL_OPERATORS`, for [accounts with a password](../docs/architecture/accounts.md) that the server keeps. Or an **identity provider that speaks OpenID Connect**. Google, Microsoft, GitLab, Auth0, Okta and Keycloak do. It has to
  confirm mail addresses, and say so in what it sends (`email_verified`)
- A name with a certificate, and a proxy that has it, such as Caddy or nginx. The server speaks plain HTTP to that

## Build and run it

    cargo build --release -p excalipanel-service

    EXCALIPANEL_ADDRESS=https://diagrams.example.com \
    EXCALIPANEL_ISSUER=https://accounts.google.com \
    EXCALIPANEL_CLIENT=<id> EXCALIPANEL_CLIENT_SECRET=<secret> \
    EXCALIPANEL_DATA=/var/lib/excalipanel \
    target/release/excalipanel-server

Besides this one, each organization can have a [single sign-on](../docs/architecture/single-sign-on.md) of its own, by SAML. This one is still needed: for whoever makes an organization, and for getting in if the other fails.
If that happens and nobody in the organization can help, `excalipanel-server without-sso <organization>` lets its people in without it again, and `excalipanel-server make-admin <organization> <address>` names an admin.

At the provider, add a client for a web application, with `https://diagrams.example.com/sign-in/back` as the address to come back to.

| Variable | |
|---|---|
| `EXCALIPANEL_ADDRESS` | How people reach it. Needed. Without `https` it only starts for `localhost` |
| `EXCALIPANEL_ISSUER`, `_CLIENT`, `_CLIENT_SECRET` | The identity provider, and what this server is called there. Without these people have accounts that are kept here |
| `EXCALIPANEL_ACCOUNTS` | `yes` for [accounts with a password](../docs/architecture/accounts.md) also next to an identity provider, `no` for none at all |
| `EXCALIPANEL_PROVIDER` | What the button says, such as `Google` |
| `EXCALIPANEL_DATA` | The folder with the data. `data` where it's started, if nothing is said |
| `EXCALIPANEL_DATABASE` | [Postgres instead of a file](../docs/architecture/postgres.md): `postgres://...`, or `file:/run/secrets/database` with that in it. Without it everything is in a file in the folder above, which is better for most |
| `EXCALIPANEL_LISTEN` | Where it listens, `127.0.0.1:8080` if nothing is said |
| `EXCALIPANEL_FOUNDERS` | Mail addresses of those who may make organizations, with commas. Anybody who can sign in, if it's empty |
| `EXCALIPANEL_OPERATORS` | Mail addresses of those who run it, with commas. They decide which technologies all organizations get. Without any, nothing can be proposed for all |
| `EXCALIPANEL_SMTP` | A mail server for invitations and the like, such as `mail.example.com:587`. Without one, whoever invites somebody gets an address to pass on |
| `EXCALIPANEL_SMTP_USER`, `_SMTP_PASSWORD` | If it wants to know who sends |
| `EXCALIPANEL_MAIL_FROM` | Who mail is from, such as `Excalipanel <diagrams@example.com>`. Needed along with `_SMTP` |
| `EXCALIPANEL_BACKUPS` | A folder for a backup each day. The last 14 are kept, and once a week the newest is [tried out](../docs/architecture/operating.md#backups-that-work) |
| `EXCALIPANEL_KEY`, `_KEY_TOKEN`, `_KEY_TOKEN_FILE`, `_KEY_GRACE` | What has the key that [everything is encrypted with](../docs/architecture/encryption.md). Without it nothing is encrypted |
| `EXCALIPANEL_CA` | A file with certificates of whom to trust for signing in, for the key and for Postgres, besides whom everybody trusts. For a server at home with a certificate of its own |
| `EXCALIPANEL_NAMES` | Other names that the server is reached by, with commas. Only needed once an organization has [a name of its own](../docs/architecture/access.md) |
| `EXCALIPANEL_PROXIES`, `_COUNTRIES` | Whose word counts for where somebody comes from, and [which address is in which country](../docs/architecture/access.md) |
| `EXCALIPANEL_PLACE`, `_DEDICATED`, `_NOTICE_HOURS` | Where it stands, whether it's for one organization only, and how early people hear of an update. See [running a server for others](../docs/architecture/operating.md) |
| `EXCALIPANEL_PLANS`, `_BILLING` | [Plans and bills](../docs/architecture/operating.md#being-paid-for-it), with play money only. Without these nothing has a limit |
| `EXCALIPANEL_API_LIMITS` | How many requests the keys of an organization have in a minute: `read=600,write=180,import=10,export=30`, if nothing is said |
| `EXCALIPANEL_AI`, `_AI_MODEL`, `_AI_KEY` | An AI that suggests descriptions, see [below](#ai). Without it there are no suggestions, and nothing goes out |
| `EXCALIPANEL_EDITOR` | A folder with the app for browsers, so that landscapes can be [edited without installing anything](../docs/architecture/browser.md). The image has it. Without it nobody is offered that |
| `EXCALIPANEL_WEBHOOKS_INSIDE` | Servers in your own network that [webhooks](../docs/architecture/api-events.md) and the [audit log](../docs/architecture/audit-log.md#sending-it-on) may be sent to, and the [metadata of identity providers](../docs/architecture/single-sign-on.md) loaded from, with commas: `https://hooks.internal,http://localhost:9000`. All others have to be on the internet |
| `EXCALIPANEL_ASKS_INSIDE` | The same for what the server may read from: [clusters](../docs/architecture/what-runs.md#a-cluster-that-the-server-asks) and [tiles of dashboards](../docs/architecture/dashboards.md#tiles-from-outside), such as `https://192.168.1.10:6443,http://prometheus:9090`. Admins of any organization on this server can have it ask there, so only name what all of them may read |
| `EXCALIPANEL_CHATS_ELSEWHERE` | Only to try things out: servers that messages for [Slack, Teams and Discord](../docs/architecture/api-events.md#slack-teams-and-discord) may be sent to besides their own |
| `EXCALIPANEL_INSECURE` | `yes` to start without `https`, which only makes sense where nobody else can listen in |

For Caddy, this is all:

    diagrams.example.com {
        reverse_proxy 127.0.0.1:8080
    }

nginx has to pass on by which name it was asked for, `proxy_set_header Host $host;`, if an organization is to have [a name of its own](../docs/architecture/access.md). It also has to pass on what the server sends at once: `proxy_buffering off;` and `proxy_read_timeout 1h;`. It also has to say where a request comes
from, so that wrong passwords of [links](../docs/architecture/links.md) are counted for each: `proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;`.

The address of a link lets anybody look at what it shows, and it's in the logs of most proxies. Keep these to yourself, or leave out the paths that begin
with `/view/` and `/embed/`.

### Mail

What's sent is encrypted: from the beginning at port 465, and with STARTTLS at any other. A mail server that can't do that is only used on
`localhost`. The certificate has to be one that this computer trusts. If the mail server is away, it's tried again for about a day. A mail is
sent once; only if the server is stopped while it's sending one, the same can go out twice. It's plain text, with nothing in it that tells
whether it was read, and nothing of a landscape but its name and what a comment is on. What was in it is deleted here once it's sent. Names of people and organizations are in it,
so if anybody can make organizations on your server, anybody can have it send an invitation: say who may with `EXCALIPANEL_FOUNDERS`.

### DNS

To find out whether a domain is an organization's, the server looks up a TXT record as this computer looks up everything else. Nothing has to
be set for that.

### AI

Programs with a key can [have descriptions of connections suggested](../docs/architecture/api-model.md#have-a-description-suggested). For that the server asks an AI service that you choose:

    EXCALIPANEL_AI=https://ai.example.com/v1 EXCALIPANEL_AI_MODEL=<model> EXCALIPANEL_AI_KEY=<key>

- The address is up to where `/chat/completions` begins, and has to begin with `https://`, unless it's of this computer. The services that the app has by name are asked in their own way, by
  the addresses that it has for them, and any other like one that's compatible with OpenAI. A key is only needed if the service wants one
- An organization has to allow it in its settings first, and can say for which models. It's off at first
- What's sent are [parts of a landscape](../docs/architecture/ai.md#whats-sent), so choose somebody whom you would give that to. Whoever has a key that writes can ask, as often as
  `write` in `EXCALIPANEL_API_LIMITS` allows. That's on your bill. Three are asked for at once at most
- If the service doesn't answer, why that is is only in the log, without the key

**One at a time:** two servers mustn't use the same folder, and with Postgres a second one doesn't start. Nothing breaks, but each would tell only its own people of a change.

## Backups

- `excalipanel-server backup <file>` writes one while the server runs, and looks at whether it's whole. So does what's made each day. **Keep
  some on another computer**
- `excalipanel-server check <file>` says whether one is whole
- Secrets of [webhooks](../docs/architecture/api-events.md#how-the-secret-is-kept), and of where the audit log is sent, and tokens for [clusters](../docs/architecture/what-runs.md) and [dashboards](../docs/architecture/dashboards.md), aren't in it in a way that's of use to anybody. They're made or encrypted with the file `webhooks.key` in the data folder. Keep a copy of that somewhere else,
  apart from the backups. Without it each webhook needs a new secret
- `excalipanel-server rehearse <file>` gets everything back from one, only to see whether that works
- To go back with everything: stop the server, `excalipanel-server go-back <file>`, and start it. What was there stays next to it

### Getting back one landscape

For when something went wrong that nobody has a version from. It can be any moment, not only one that there's a backup of, as each change is
kept:

1. `excalipanel-server list <file>` tells which landscapes there are. The file is a backup, or `server.db` itself, which is only read
2. `excalipanel-server recover <file> <landscape> 2026-12-29T15:00:00Z found.excalipanel` writes it as it was then
3. Open that in the app and look whether it's what you want. Nothing on the server has changed so far
4. Publish it as a new landscape, or copy what you need. Delete the other one once you're sure

## What it's been tried with

Linux, one process, a small identity provider that's part of the tests, and people made up by the tests. A real Keycloak, for the single sign-on of an organization. Dex, Caddy and OpenBao in containers, as in
[the guide for a NAS](../docs/architecture/nas.md). **No other real identity provider, and no load of many people.** Tests: `cargo test -p excalipanel-service`, and the
same with Postgres if `EXCALIPANEL_TEST_DATABASE` has the address of one that may be filled and emptied.
