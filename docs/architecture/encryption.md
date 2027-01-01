# Encrypting what a server keeps

Everything that the server writes can be encrypted: the database with all that's in it, what SQLite writes next to it, and each backup. It's off unless you turn it on. Then nobody can
read a disk, a copy or a backup without the key, **and nobody can ever do that again if the key is lost**.

**That's so for the file that a server has by itself.** With [the data in Postgres](postgres.md#whats-different) only backups and what secrets of webhooks are made of are encrypted by this. Addresses of channels, and tokens for clusters and dashboards, are encrypted in there as well, with a key of their own in `webhooks.key`. Who can read the rest is up to whoever runs that.

It protects what's written. Whoever is at the running server as its administrator can read what it has in memory, and what's sent is protected by HTTPS, not by this.

## How it works

- The database is encrypted by [SQLCipher](https://www.zetetic.net/sqlcipher/), with a key that's made by the server: 256 bits, by chance
- That key is only written down encrypted, by another key that somebody else has. It's next to the database and next to each backup, such as `server.db.key`
- That other key never comes to the server if a **key service** has it. Each minute the server asks the service to open its own key again. If it says no, everything stops

| `EXCALIPANEL_KEY` | Who has the key |
|---|---|
| `vault:https://bao.example.com:8200/transit/excalipanel` | The transit engine of **OpenBao** or HashiCorp Vault. The last part is what the key is called there. It needs `EXCALIPANEL_KEY_TOKEN`, or `EXCALIPANEL_KEY_TOKEN_FILE` with a file that's read anew each time |
| `file:/run/secrets/excalipanel.key` | A file, on a stick or in a secret of Docker. `excalipanel-server new-key <file>` makes one |

`EXCALIPANEL_CA` is a file with the certificates to trust for the service, if it has one of your own making. `http` is only allowed on the same computer, or to a container by its plain name.

### Turning it on

A new server is encrypted from its first byte if the variable is set. For one that's there already, stop it and run `excalipanel-server encrypt`. It writes everything anew, looks at whether all of it is
there, and only then puts it in the place of what was. Copies that the server made before updates are encrypted along with it. Backups from before stay readable by anybody, and it tells which these are: delete them once there are newer ones. A disk may still have what was deleted, SSDs
above all. `excalipanel-server decrypt` is the way back. As long as the two don't fit together the server doesn't start, and never goes on in plain text.

### OpenBao

```bash
bao secrets enable transit
```

```bash
bao write -f transit/keys/excalipanel
```

The server needs no more than this policy:

    path "transit/encrypt/excalipanel" { capabilities = ["update"] }
    path "transit/decrypt/excalipanel" { capabilities = ["update"] }
    path "transit/rewrap/excalipanel"  { capabilities = ["update"] }

Give it a token that can be renewed for good: `bao token create -policy=excalipanel -period=768h -orphan`. The server asks for that each hour. Have the service on another computer: next to the data it protects from little.

## Changing keys

| | |
|---|---|
| **The key of the service has a new version** | `excalipanel-server wrap-again`, while the server runs. It has the key of the data, and those of all copies and backups in the two folders, be encrypted by the newest version. The data itself isn't touched. After that the older versions can be retired (`min_decryption_version`), and copies that somebody took before can't be opened any more |
| **Another service** | `EXCALIPANEL_NEW_KEY_TOKEN=<token> excalipanel-server wrap-again vault:https://...`, then set `EXCALIPANEL_KEY` to that and start again |
| **The key of the data itself may have got out** | Stop the server, `excalipanel-server new-data-key`. All of it is encrypted anew. If that's cut off, the server finds out by itself which key is the right one when it starts. Backups from before keep the key they had |

## If the key can't be had

| | |
|---|---|
| **The service says no**: the key was disabled or deleted, or the token isn't good any more | Everything stops, within about a minute, whatever else is being done. Whoever is there is cut off, every request gets 503 and says that the data is locked, and nothing is written. What the app has unsent stays in the app |
| **The service can't be reached, or is sealed** | It goes on for 15 minutes, or as many as `EXCALIPANEL_KEY_GRACE` says, and then stops the same way |
| **It's there again** | Everything goes on by itself, without a restart |
| **The server is started without it** | It runs, says that it waits, and goes on by itself |

The server forgets the key of the data when it stops. What a computer wrote to its swap before isn't up to the program, so encrypt that too.

## Who's responsible for what

| Whoever has the key | Whoever runs the server |
|---|---|
| That the key isn't lost: backups of the key service, and how it's unsealed after a restart | Backups of the data along with their `.key` files, in another place |
| Who may use it, and for how long. Turning it off turns off the server, and that's the point | That the token is only for this server |
| New versions, and when old ones are retired | `wrap-again` **before** old ones are retired. Else backups can't be opened any more |
| Knowing that deleting the key deletes all data for good, in every backup | Telling others when that happened |

For an organization that wants to have the key itself, give it a server of its own: see `EXCALIPANEL_DEDICATED` in [running a server](operating.md). There's no key for each organization on a server that several share.

## What it's been tried with

`service/tests/by-hand/openbao.sh` does this with OpenBao 2.7.4 in a container and the program as it's built: encrypting a server that was there, a new version of the key, retiring the old one, sealing and unsealing, taking the token away and giving another, getting a
backup back elsewhere, a new key for the data, and decrypting. The other tests have a small key service of their own.

**Not tried:** HashiCorp Vault, which has the same interface, and a service that's reached by HTTPS. AWS, Google and Azure have key services that work in another way, and aren't supported.
