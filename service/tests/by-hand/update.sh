#!/bin/bash
# An update of a real server and back again: update.sh <the server before> <the one after>
set -u
A=$(realpath "$1"); B=$(realpath "$2"); D=$(mktemp -d); W=18090; bad=0; server=
trap 'kill $server 2>/dev/null; rm -rf "$D"' EXIT
check() { if [ "$2" = "$3" ]; then echo "ok    $1"; else echo "WRONG $1: $2 instead of $3"; bad=1; fi; }
health() { curl -s --noproxy '*' -o /dev/null -w '%{http_code}' http://127.0.0.1:$W/health; }
start() { "$1" > "$D/log" 2>&1 & server=$!; for _ in $(seq 20); do [ "$(health)" = 200 ] && break; kill -0 $server 2>/dev/null || break; sleep 0.5; done; is=$(health); }
stop() { kill -INT $server 2>/dev/null; wait $server 2>/dev/null; }
people() { python3 -c 'import sqlite3,sys;print(sqlite3.connect(sys.argv[1]).execute("SELECT count(*) FROM users").fetchone()[0])' "$1"; }
add() { python3 -c 'import sqlite3,sys;d=sqlite3.connect(sys.argv[1]);d.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES (?1, ?1, ?1, ?1, ?1, 1)",(sys.argv[2],));d.commit()' "$D/server.db" "$1"; }
export EXCALIPANEL_ADDRESS=http://localhost:$W EXCALIPANEL_LISTEN=127.0.0.1:$W EXCALIPANEL_DATA="$D"
start "$A"; check "the one before runs" $is 200; stop; add before
start "$B"; check "so does the one after, with the same data" $is 200; stop; add after
copy=$(ls "$D"/before-*.db); check "it made a copy first" "$(people "$copy")" 1
start "$A"; check "the one before can't open what the one after has changed" "$(grep -c 'newer version' "$D/log")" 1; stop
check "it's gone back" "$("$B" go-back "$copy" | grep -c 'from now on')" 1
start "$A"; check "and the one before runs again" $is 200; stop
check "with what there was" "$(people "$D/server.db")" 1
check "and what came since isn't lost" "$(people "$(ls "$D"/replaced-*.db)")" 2
start "$B"; check "later it's updated once more" $is 200; stop
check "and the record knows all of it" "$("$B" evidence | python3 -c 'import json,sys;print([r["kind"] for r in json.load(sys.stdin)["record"]])')" "['version.started', 'version.went-back']"
exit $bad
