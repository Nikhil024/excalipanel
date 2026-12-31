# Keeping the data in Postgres

A server keeps everything in one file, by SQLite. It can also keep it in Postgres, if you have that anyway and somebody looks after it. **For a server at home or for a
team stay with the file:** it's quicker, needs nothing else, and it's the only way that this server can encrypt [what it keeps](encryption.md).

| Take the file | Take Postgres |
|---|---|
| On a NAS, or for one computer that does all of it | Your databases are all in one place already, with their own backups, disks and people |
| You want what's kept to be encrypted by a key that somebody else can turn off | The computer that runs the server is to keep as little as possible |

It isn't quicker, and there can't be more servers: **only one server uses a database at a time**, with either.

## Setting it up

| Variable | |
|---|---|
| `EXCALIPANEL_DATABASE` | `postgres://excalipanel:password@db.example.com:5432/excalipanel?sslmode=verify-full`. Or `file:/run/secrets/database`, a file with that in it, so that the password isn't in the environment. Without it there's a file, as always |
| `EXCALIPANEL_CA` | A file with certificates to trust, if that of the database is of your own making |
| `EXCALIPANEL_DATA` | Still needed. It has what goes with the data: `webhooks.key`, the key of backups, and copies from before an update. **Keep a copy of `webhooks.key`**, as before |

The database has to be empty and in UTF8, and the user has to be allowed to make tables in it:

```sql
CREATE USER excalipanel PASSWORD '...';
CREATE DATABASE excalipanel OWNER excalipanel ENCODING 'UTF8' TEMPLATE template0;
```

Postgres 13 or newer. `sslmode` is what it is everywhere else:

| `sslmode` | |
|---|---|
| `verify-full` | Encrypted, and it's the computer with that name. **Take this one for a database that isn't on the same computer** |
| `verify-ca` | Encrypted, and the certificate is by somebody who's trusted, for whatever name |
| `require` | Encrypted, but it could be somebody else |
| `prefer` | Encrypted if the database can do that. It's this one if nothing is said, and only good enough within one computer |
| `disable` | Not encrypted |

With one of the last three and a database on another computer the server starts, and says what that means.

A pool between the two, such as PgBouncer, has to keep one connection for one session. Its own backups, such as with `pg_dump`, are fine and are another way to have some.

## Moving there, and back

With the server stopped:

```bash
excalipanel-server move --to file:/run/secrets/database
```

The address itself does as well, but others on the same computer can see it while that runs. It lists each table with how many rows it has, and a print of them. All of them arrive or none, what
arrived is read again and has to be the same, and the file stays as it is. Then set `EXCALIPANEL_DATABASE`, and start. Without that the server doesn't start any more, so that nobody goes on with
the old file by mistake: `moved.json` next to it says so. Delete `server.db` once you're sure.

Back, with `EXCALIPANEL_DATABASE` still set and into a file that isn't there yet:

```bash
excalipanel-server move --to /var/lib/excalipanel/server.db
```

What's in Postgres stays. [On a NAS](nas.md#postgres) it's `./excalipanel.sh postgres`.

## What's different

**Encryption.** This server encrypts nothing in Postgres. Whoever runs that has to see to its disks, and this server can't tell whether they did. It says so when it starts, on the page **Data**, on **This
server**, and in what there is to show. `EXCALIPANEL_KEY` still encrypts backups and what secrets of webhooks are made of, and if whoever has the key says no, the server still stops. **What's in the database can still be read then**, by whoever gets at that.

| Command | With Postgres |
|---|---|
| `encrypt` | Says no, and why. Backups are encrypted as soon as the server starts with `EXCALIPANEL_KEY` |
| `decrypt` | Backups are plain from then on |
| `new-data-key` | Backups have another key from then on |
| `wrap-again` | The same as ever |
| `go-back` | Puts a copy into Postgres, all or nothing. What was there is written into a file in the data folder first |

**Backups** are the same files as without it, so all that's said [about them](operating.md#backups-that-work) holds: each day, tried out once a week, gone back to with `go-back`. Each is of one moment, and
people go on working while it's written. `list` and `recover` need such a file. `excalipanel-server backup now.db` makes one.

**Updates** make a copy before they change the database, as with a file. To go back after one, run `go-back` with the **newer** version, which knows all of what's there, and start the older one after it.

**If the connection is lost** it's made again. Whatever was being done fails as a whole, whoever asked gets 503, and the app asks again by itself. Nothing that somebody was told is kept gets lost. If the database is away for longer, all of it waits.
If another server has used the database meanwhile, the first one stops working and has to be started again, as what it knows isn't right any more.

## How it's built

`service/src/sql.rs` has the same shape as `rusqlite`, with SQLite and Postgres behind it. All SQL is written once, for SQLite, and `sql/words.rs` turns it into what Postgres takes, by words and not by letters, so what's in quotes
is never touched. What it doesn't know is an error. The steps of the tables are the same ones too: numbers are `BIGINT`, texts are sorted by their bytes (`COLLATE "C"`), and each table has a column `rowid` for the order in which things came.

For a new statement:

- What's true or false is a number, so say `active <> 0`, and not only `active`
- `ON CONFLICT` says which columns it's about, and `count = activity.count + 1` which `count`. `INSERT OR IGNORE` is fine, and `INSERT OR REPLACE` isn't
- With `GROUP BY` all else in the list is a `max`, a `count` or the like
- Say `NULLS FIRST` where something without a value is sorted: each of them has its own idea of that. And don't rely on an order that you didn't ask for
- `COLLATE NOCASE` can follow a column or a value, and `->>` a column with JSON. A flag in JSON is `-> 'recap' = 'true'`
- If something in a transaction goes wrong, all of it has to. With Postgres nothing goes on after that

**Only one writes at a time.** Each transaction begins with a lock of the database that's held until its end (`pg_advisory_xact_lock`), and so does each single statement that changes something. After that every statement sees all that was kept before
(`READ COMMITTED`). So a transaction sees what's there last, and nobody changes it until it's over, which is what `BEGIN IMMEDIATE` promises with a file. A server has two more locks for as long as it's connected, so that a second one can't start.

A zero within a text, which Postgres can't keep, is written as two other characters, and comes back as it was.

## What it's been tried with

PostgreSQL 16 on Linux, on the same computer, with a database that sorts by the rules of English.

- **All tests of the server**, with each folder having a schema of its own: `EXCALIPANEL_TEST_DATABASE=postgres://... cargo test -p excalipanel-service`. Those of encrypting the file itself go on with files
- `service/tests/postgres.rs`: moving there and back with something in every table, letter by letter. Cutting the connection some 300 times while 150 changes are made: whatever was said to be kept is there, once and in order. Two servers at once, wrong passwords, how texts are sorted, odd texts, backups, going back, an
  older database, and keys
- `service/tests/by-hand/postgres.sh`: the program as it's built, with certificates of one's own, every `sslmode`, and Postgres being started again and stopped while the server runs
- `service/tests/by-hand/nas.sh`: moving to Postgres and back on a NAS, with the real containers

How long it takes, on the same computer, with a program that isn't optimized: only to compare the two.

| | File | Postgres |
|---|---|---|
| Opening a landscape with 5,014 objects | 33 ms | 35 ms |
| 200 changes, one after the other | 0.25 s | 0.45 s |
| Opening one with 200 changes since its last checkpoint | 1.6 ms | 2.0 ms |
| Reading one row | 3 µs | 60 to 90 µs |

**Not tried:** any other version, a Postgres that somebody else runs as a service, a pool such as PgBouncer, a database on another computer with a slow line between, and very many people. If the connection is lost
just as an entry of the audit log is written, that's tried once more, so it can be there twice. If the database stays away right then, the entry is missing, and the server says so where it says everything else. Changes of a landscape are always kept along with their entry.
