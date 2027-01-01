# On a NAS, at home

A Synology, a QNAP or any other computer that's always on can be the server for your landscapes. All of it stays there: nothing in this needs
a cloud, a domain, or a port that's open to the internet.

There are two small programs, each in a container: the server, and one that keeps the connection encrypted (Caddy). The server has [accounts of its own](accounts.md), so you don't need
Google or the like. A folder has all of what's kept.

## What it needs

- **Docker with compose.** On Synology that's **Container Manager** (DSM 7.2 or newer), on QNAP **Container Station**
- A processor with 64 bits, by Intel, AMD or ARM, about 1 GB of memory, and SSH to the NAS for setting it up
- **A folder on the NAS's own disks**, not one that it gets over the network from somewhere else. A database on such a folder gets damaged
- A name by which all your computers reach the NAS, such as `diskstation.local`

## Get the program

It's fetched by itself, for both kinds of processors. **Actions > Server image** in this repository on GitHub makes a new image of what's there now. If you'd rather build it yourself, do that on
your computer, as it takes a NAS very long:

```bash
docker build --platform linux/amd64 -f service/Dockerfile -t excalipanel-server .
```

```bash
docker save excalipanel-server | gzip > excalipanel-server.tar.gz
```

For an ARM processor it's `linux/arm64`. Copy the file to the NAS, have it read there with `docker load -i excalipanel-server.tar.gz`, and set
`IMAGE=excalipanel-server` when you set it up.

## Set it up

1. Go to the NAS by SSH, and make a folder for it, for example `/volume1/docker/excalipanel`. In there, get the files that it needs, or copy the folder `service/deploy/nas` to it:
   `curl -fsSL https://github.com/Nikhil024/excalipanel/archive/refs/heads/main.tar.gz | tar xz --strip-components=4 excalipanel-main/service/deploy/nas`
2. Run `./excalipanel.sh setup`. It asks for the name, a port, and who you are. If it isn't allowed to use Docker, put `sudo` before it, along with who's to
   own the files: `sudo PUID=1026 PGID=100 ./excalipanel.sh setup`. `id` tells these two numbers
3. `./excalipanel.sh start`
4. **Have your computers trust it.** `excalipanel-certificate.crt` is in the folder then. Copy it to each computer that's to use it:
   - Windows: double-click it, **Install Certificate**, **Local Machine**, and put it into **Trusted Root Certification Authorities**
   - Debian and Ubuntu: `sudo cp excalipanel-certificate.crt /usr/local/share/ca-certificates/ && sudo update-ca-certificates`
   - Firefox has a list of its own, in **Settings > Privacy & Security > View Certificates**
   - It's yours alone, made on your NAS. Whoever gets the folder `caddy` could make certificates that your computers trust, so keep that to yourself
5. Open the address in a browser, sign in, and make an organization. In the app it's **Shared landscapes**, with the same address

![The first page](screenshots/470-at-home.png)

The page of a landscape also has **Edit in the browser**, for a computer that doesn't have the app. See [what's different there](browser.md).

![Edited from a browser at home](screenshots/480-edited-from-home.png)

### Others at home

Make them an account on the page **This server**, or with `./excalipanel.sh person`, which asks for a mail address, a name and a password. Then invite them on the page of your
organization, with the same address. No mail is sent unless you set `SMTP` and `MAIL_FROM` in `.env`: you get an address to pass on.

The same command gives somebody a new password. `./excalipanel.sh remove <address>` takes somebody out.

If you set it up before the server had accounts, it goes on with Dex as it did. `./excalipanel.sh accounts` does without that from then on: it makes a backup, gives everybody an account with all they had, and says an address for each of them
to choose a password at.

## Backups

Each night there's one in `backups`, and the last 14 stay. Once a week the server gets everything back from the newest one by itself, only to see whether
that works, and says on the page **This server** what came of it.

**A NAS that breaks, burns or is stolen takes these along.** So have it copy `backups` somewhere else, with Hyper Backup or the like, to another place or at least
to a disk that isn't always connected. Not `data`: a database that's copied while it's used can be damaged.

To get everything back, also on another NAS: set it up there, copy the file into `backups`, and `./excalipanel.sh restore backups/<file>`.

## Encryption

`./excalipanel.sh encrypt` has everything be encrypted that the server writes, backups as well. The key is in `key/excalipanel.key` then. As long as it's on the same NAS, that only
helps for backups that are somewhere else. To be safe if the NAS itself is stolen:

- Put the key onto a stick, and set `KEY_FOLDER` in `.env` to where the NAS has that. The server needs it when it starts: put the stick in first, or run `./excalipanel.sh restart` after that. To lock everything, run `./excalipanel.sh stop` and take it out
- Or have a key service on another computer. See [encryption](encryption.md)

**Keep a copy of the key somewhere else.** Without it nobody can ever read the data again, and nobody can help you with that.

## Postgres

**You don't need it.** The file that the data is in is faster, is one program less to look after, and is the only one that can be encrypted. If you want it anyway, such as to look into the data with your own tools: `./excalipanel.sh postgres` makes a backup, starts a Postgres
that only the server can reach, moves everything there, and compares it. `data/server.db` stays as it was, and you can delete it once you're sure. `./excalipanel.sh file` goes back.

- Its data is in `postgres/data`, and its password in `postgres/password`. Have `backups` copied somewhere else as before, and not `postgres`
- Everything else stays as it is: `backup`, `rehearse`, `restore`, `update` and `encrypt`, which only encrypts backups then
- `update` stays with version 16 of Postgres. For a newer one go back to the file, set `POSTGRES_IMAGE=postgres:17` in `.env`, put the folder `postgres` somewhere else, and move again
- To go back to an older version of the server after an update, run `./excalipanel.sh server go-back` **before** you set `IMAGE` to it. [More about it](postgres.md)

## Updates

`./excalipanel.sh update`. Before a newer version changes the database it makes a copy, `data/before-<number>.db`. If the new version is no good, go back: set `IMAGE` in
`.env` to the version before, then `./excalipanel.sh stop`, `./excalipanel.sh server go-back /data/before-<number>.db`, and `./excalipanel.sh start`.
What was changed since the update is only in the file that it says it put aside.

## From elsewhere

- **With a VPN**, such as WireGuard, Tailscale or that of your router, nothing changes. It's the way to go for most, as nobody else gets near the server
- **With a domain and an open port:** set `NAME` to the domain and `PORT` to 443, take the line `tls internal` out of the `Caddyfile`, set `CA=/etc/ssl/certs/ca-certificates.crt` and `PUBLIC=yes` in `.env`, which has the server not wait for a certificate that's only for your home,
  and have your router pass ports 80 and 443 on. Caddy gets a certificate by itself then. Everybody can reach the sign-in after that, so choose good passwords, and update soon when there's something new
- An organization can say [from which addresses and countries](access.md) it can be opened

## Other programs at home

The server asks and sends to nothing in your own network unless you name it in `.env`, and run `./excalipanel.sh restart` after that:

- `ASKS_INSIDE=https://192.168.1.10:6443,http://192.168.1.20:9090` for a [Kubernetes cluster](what-runs.md#a-cluster-that-the-server-asks) and for [Prometheus or JSON on dashboards](dashboards.md#tiles-from-outside)
- `WEBHOOKS_INSIDE=http://192.168.1.20:9000` for [webhooks](api-events.md#where-it-can-be-sent)

If you set this up with an older version, put the newer `compose.yaml` in its place first.

## If something isn't right

- `docker compose logs excalipanel` tells what the server says
- **“Signing in didn't work out”**: the name in `.env` has to be the one in the address that you open
- **The address isn't found:** names that end with `.local` need Bonjour on the NAS. Synology has it under **Control Panel > File Services > Advanced**. Or give the NAS a name in your router
- **The audit log has the same address for everybody**, such as `172.31.250.1`: some NAS don't tell containers who's asking. Rules about addresses can't work there then
- **All out?** `./excalipanel.sh server make-admin <organization> <address>` and the others in the [list of commands](../../service/README.md)

## What it's been tried with

`service/tests/by-hand/nas.sh` does this with the real containers and a real browser: setting it up, starting, the certificate, signing in, editing in a browser, a second person, a new password, taking somebody out, backups, encrypting, a restart, `update` with an image of one's own, getting
backups back from before and after it was encrypted, and moving to Postgres and back. That was on Linux with Docker 29 and an Intel processor.

**Not tried:** a real Synology or QNAP, ARM, another Postgres than 16, `update` with an image from GitHub, going back to a version before, a key on a stick, and all ways from elsewhere. The service on GitHub that builds the image has never run yet.
