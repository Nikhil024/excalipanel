# A server for shared landscapes

Excalipanel works without one. With one, several people work on the same landscape at the same time.
[What it promises, and how it's built](../docs/architecture/sharing.md).

## What it needs

- A computer that's always on, with a folder for its data. One program does all of it; there's no other database to set up
- An **identity provider that speaks OpenID Connect**, for signing in. Google, Microsoft, GitLab, Auth0, Okta and Keycloak do. It has to
  confirm mail addresses, and say so in what it sends (`email_verified`)
- A name with a certificate, and a proxy that has it, such as Caddy or nginx. The server speaks plain HTTP to that

## Build and run it

    cargo build --release -p excalipanel-service

    EXCALIPANEL_ADDRESS=https://diagrams.example.com \
    EXCALIPANEL_ISSUER=https://accounts.google.com \
    EXCALIPANEL_CLIENT=<id> EXCALIPANEL_CLIENT_SECRET=<secret> \
    EXCALIPANEL_DATA=/var/lib/excalipanel \
    target/release/excalipanel-server

At the provider, add a client for a web application, with `https://diagrams.example.com/sign-in/back` as the address to come back to.

| Variable | |
|---|---|
| `EXCALIPANEL_ADDRESS` | How people reach it. Needed. Without `https` it only starts for `localhost` |
| `EXCALIPANEL_ISSUER`, `_CLIENT`, `_CLIENT_SECRET` | The identity provider, and what this server is called there. Without these nobody can sign in |
| `EXCALIPANEL_PROVIDER` | What the button says, such as `Google` |
| `EXCALIPANEL_DATA` | The folder with the data. `data` where it's started, if nothing is said |
| `EXCALIPANEL_LISTEN` | Where it listens, `127.0.0.1:8080` if nothing is said |
| `EXCALIPANEL_FOUNDERS` | Mail addresses of those who may make organizations, with commas. Anybody who can sign in, if it's empty |
| `EXCALIPANEL_BACKUPS` | A folder for a backup each day. The last 14 are kept |
| `EXCALIPANEL_INSECURE` | `yes` to start without `https`, which only makes sense where nobody else can listen in |

For Caddy, this is all:

    diagrams.example.com {
        reverse_proxy 127.0.0.1:8080
    }

nginx has to pass on what the server sends at once: `proxy_buffering off;` and `proxy_read_timeout 1h;`. It also has to say where a request comes
from, so that wrong passwords of [links](../docs/architecture/links.md) are counted for each: `proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;`.

The address of a link lets anybody look at what it shows, and it's in the logs of most proxies. Keep these to yourself, or leave out the paths that begin
with `/view/` and `/embed/`.

**One at a time:** two servers mustn't use the same folder. Nothing breaks, but each would tell only its own people of a change.

## Backups

- `excalipanel-server backup <file>` writes one while the server runs, and looks at whether it's whole. So does what's made each day. **Keep
  some on another computer**
- `excalipanel-server check <file>` says whether one is whole
- To go back with everything: stop the server, put the file into the data folder as `server.db`, delete `server.db-wal` and `server.db-shm`, and
  start it

### Getting back one landscape

For when something went wrong that nobody has a version from. It can be any moment, not only one that there's a backup of, as each change is
kept:

1. `excalipanel-server list <file>` tells which landscapes there are. The file is a backup, or `server.db` itself, which is only read
2. `excalipanel-server recover <file> <landscape> 2026-12-29T15:00:00Z found.excalipanel` writes it as it was then
3. Open that in the app and look whether it's what you want. Nothing on the server has changed so far
4. Publish it as a new landscape, or copy what you need. Delete the other one once you're sure

## What it's been tried with

Linux, one process, a small identity provider that's part of the tests, and people made up by the tests. **No real identity provider, no
proxy, and no load of many people.** Tests: `cargo test -p excalipanel-service`.
