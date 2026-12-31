#!/bin/bash
# The data in a real Postgres, with the server as it's built: certificates, moving there and back, a restart of the database while people work, and going back.
#   cargo build -p excalipanel-service --bins && service/tests/by-hand/postgres.sh target/debug/excalipanel-server [folder with the programs of Postgres]
# It makes a database of its own, and needs openssl, curl and python3. Postgres doesn't run as root, so as that it's started as the user postgres.
set -u
S=$(realpath "$1"); B=${2:-/usr/lib/postgresql/16/bin}; D=$(mktemp -d /var/tmp/excalipanel-postgres-XXXXXX); P=15432; W=18081; bad=0; server=; word="s3cret-$RANDOM"
as() { if [ "$(id -u)" = 0 ]; then runuser -u postgres -- "$@"; else "$@"; fi; }
pg() { as "$B/pg_ctl" -D "$D/pg/data" -l "$D/pg/log" -w "$@" > /dev/null; }
trap 'kill $server 2>/dev/null; pg -m immediate stop; rm -rf "$D"' EXIT
check() { if [ "$2" = "$3" ]; then echo "ok    $1"; else echo "WRONG $1: $2 instead of $3"; bad=1; fi; }
health() { curl -s --noproxy '*' -o /dev/null -w '%{http_code}' http://127.0.0.1:$W/health; }
within() { for _ in $(seq $((10 * $1))); do [ "$(health)" = "$2" ] && break; sleep 0.1; done; health; }
stop() { kill $server; wait $server 2>/dev/null; server=; }
start() { "$S" >> "$D/log" 2>&1 & server=$!; within 20 200 > /dev/null; }
people() { python3 -c 'import sqlite3,sys;print(sqlite3.connect(sys.argv[1]).execute("SELECT count(*) FROM users").fetchone()[0])' "$1"; }

chmod 755 "$D"; mkdir -p "$D"/{data,backups,pg}
openssl req -x509 -newkey rsa:2048 -nodes -days 2 -subj /CN=Own -keyout "$D/ca.key" -out "$D/ca.crt" 2> /dev/null
openssl req -newkey rsa:2048 -nodes -subj /CN=localhost -keyout "$D/pg/server.key" -out "$D/pg/server.csr" 2> /dev/null
openssl x509 -req -in "$D/pg/server.csr" -CA "$D/ca.crt" -CAkey "$D/ca.key" -CAcreateserial -days 2 -extfile <(echo "subjectAltName=DNS:localhost") -out "$D/pg/server.crt" 2> /dev/null
echo "$word" > "$D/pg/word"; chmod 600 "$D/pg/server.key"; [ "$(id -u)" != 0 ] || chown -R postgres "$D/pg"
as "$B/initdb" -D "$D/pg/data" -U excalipanel -A scram-sha-256 --pwfile="$D/pg/word" -E UTF8 > /dev/null || exit 2
as tee -a "$D/pg/data/postgresql.conf" > /dev/null <<C
port = $P
listen_addresses = '127.0.0.1'
unix_socket_directories = '$D/pg'
ssl = on
ssl_cert_file = '$D/pg/server.crt'
ssl_key_file = '$D/pg/server.key'
C
as tee "$D/pg/data/pg_hba.conf" > /dev/null <<C
hostssl all all 127.0.0.1/32 scram-sha-256
C
pg start || { cat "$D/pg/log"; exit 2; }
"$B/postgres" --version

export EXCALIPANEL_ADDRESS=http://localhost:$W EXCALIPANEL_LISTEN=127.0.0.1:$W EXCALIPANEL_DATA="$D/data" EXCALIPANEL_BACKUPS="$D/backups" no_proxy='*'
at() { echo "postgres://excalipanel:$word@$1:$P/postgres?sslmode=$2"; }
start; stop
python3 - "$D/data/server.db" <<'P'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1]); db.executemany("INSERT INTO users (id, issuer, subject, email, name, created) VALUES (?1, 'x', ?1, ?1, ?2, 1)", [(f"u{i}@example.com", f"Zoë's ? $1 {i}") for i in range(5000)]); db.commit()
P
rm -f "$D"/backups/*; print=$(sha256sum < "$D/data/server.db")

move() { "$S" move --to "$1" 2>&1; }
check "without knowing whom to trust it isn't used" "$(move "$(at localhost verify-full)" | grep -c 'certificate')" 1
export EXCALIPANEL_CA="$D/ca.crt"
check "nor by another name" "$(move "$(at 127.0.0.1 verify-full)" | grep -c 'certificate')" 1
check "nor without being encrypted, as this database wants that" "$(move "$(at 127.0.0.1 disable)" | grep -c 'no pg_hba.conf entry')" 1
check "a wrong password is told of, and not what it was" "$(move "postgres://excalipanel:wr0ng@localhost:$P/postgres?sslmode=verify-full" | tee "$D/said" | grep -c 'password authentication failed')$(grep -c 'wr0ng' "$D/said")" 10
at localhost verify-full > "$D/address"; chmod 600 "$D/address"
check "it moves there" "$(move "file:$D/address" | tee "$D/said" | grep -c 'arrived, and were compared')$(grep -c "$word" "$D/said")" 10
check "the file is as it was" "$(sha256sum < "$D/data/server.db")" "$print"
check "and nobody goes on with it by mistake" "$("$S" 2>&1 | grep -c 'was moved to Postgres')" 1
export EXCALIPANEL_DATABASE="file:$D/address"
for m in verify-ca require prefer; do check "$m will do as well" "$(EXCALIPANEL_DATABASE=$(at 127.0.0.1 $m) "$S" evidence | grep -c '"checks"')" 1; done
start; check "it runs" "$(health)" 200
check "and says that it isn't encrypted by it, without the password" "$(grep -c "only encrypted there if" "$D/log")$(cat "$D/log" | grep -c "$word")" 10
check "all of it's encrypted on the way" "$(PGPASSWORD=$word PGSSLMODE=require "$B/psql" -h 127.0.0.1 -p $P -U excalipanel postgres -Atc "SELECT count(*) FROM pg_stat_ssl s JOIN pg_stat_activity a USING (pid) WHERE a.application_name = 'excalipanel' AND NOT s.ssl")" 0
check "a second one doesn't start" "$(EXCALIPANEL_LISTEN=127.0.0.1:18082 "$S" 2>&1 | grep -c 'Another server uses')" 1
for _ in $(seq 20); do ls "$D"/backups/*.db > /dev/null 2>&1 && break; sleep 1; done
backup=$(ls "$D"/backups/*.db | head -1); check "there's a backup, which is a file" "$(people "$backup")" 5000
check "everything can be got back from it" "$("$S" rehearse "$backup" | grep -c '5000 people')" 1
pg -m fast restart; check "the database is started again, and it goes on" "$(within 20 200)" 200
pg -m immediate stop; check "without the database it says that it can't just now" "$(health)" 503
pg start; check "and goes on once it's back" "$(within 20 200)" 200
check "encrypting it is left to others" "$("$S" new-key "$D/key" > /dev/null; EXCALIPANEL_KEY=file:$D/key "$S" encrypt 2>&1 | grep -c "can't encrypt what's there")" 1
check "a backup isn't gone back to while it runs" "$("$S" go-back "$backup" 2>&1 | grep -c 'Stop it first')" 1
PGPASSWORD=$word PGSSLMODE=require "$B/psql" -q -h 127.0.0.1 -p $P -U excalipanel postgres -c "DELETE FROM users WHERE id < 'u3'"
stop; aside=$("$S" go-back "$backup" | grep -o 'replaced-[0-9-]*.db')
check "stopped, it is, and what was there is in a file" "$([ "$(people "$D/data/$aside")" -lt 5000 ] && echo fewer)" fewer
mv "$D/data/server.db" "$D/data/old.db"
check "it moves back" "$("$S" move --to "$D/data/server.db" | grep -c 'arrived, and were compared')$(people "$D/data/server.db")" 15000
unset EXCALIPANEL_DATABASE; start; check "and runs with the file again" "$(health)" 200
dump() { python3 -c 'import sqlite3,sys;print("\n".join(sqlite3.connect(sys.argv[1]).iterdump()))' "$1" | grep 'INTO "users"' | sha256sum; }
check "with everybody in it, letter by letter" "$(dump "$D/data/server.db")" "$(dump "$D/data/old.db")"
exit $bad
