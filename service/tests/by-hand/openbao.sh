#!/bin/bash
# Encryption with a real OpenBao in a container, and the server as it's built. It isn't among the tests, as it needs Docker and takes some minutes.
#   cargo build -p excalipanel-service --bins && service/tests/by-hand/openbao.sh target/debug/excalipanel-server
set -u
S=$(realpath "$1"); D=$(mktemp -d); B=excalipanel-bao-$$; P=18200; W=18080; bad=0
mkdir -p "$D"/{data,backups,bao}; chmod 777 "$D/bao"
trap 'kill $server 2>/dev/null; docker rm -f $B > /dev/null 2>&1; docker run --rm -v "$D/bao:/x" --entrypoint sh openbao/openbao:latest -c "rm -rf /x/*" > /dev/null 2>&1; rm -rf "$D"' EXIT
server=
check() { if [ "$2" = "$3" ]; then echo "ok    $1"; else echo "WRONG $1: $2 instead of $3"; bad=1; fi; }
bao() { docker exec -e BAO_ADDR=http://127.0.0.1:8200 -e BAO_TOKEN="${ROOT:-}" $B bao "$@"; }
health() { curl -s --noproxy '*' -o /dev/null -w '%{http_code}' http://127.0.0.1:$W/health; }
within() { for _ in $(seq "$1"); do [ "$(health)" = "$2" ] && break; sleep 1; done; health; }

printf 'storage "raft" {\n path = "/bao"\n node_id = "one"\n}\nlistener "tcp" {\n address = "0.0.0.0:8200"\n tls_disable = true\n}\ncluster_addr = "http://127.0.0.1:8201"\napi_addr = "http://127.0.0.1:8200"\n' > "$D/bao.hcl"
chmod 755 "$D"
docker run -d --name $B -p 127.0.0.1:$P:8200 -v "$D/bao:/bao" -v "$D/bao.hcl:/bao.hcl:ro" --entrypoint bao openbao/openbao:latest server -config=/bao.hcl > /dev/null
for _ in $(seq 30); do sleep 1; docker logs $B 2>&1 | grep -q "server started" && break; done
init=$(bao operator init -key-shares=1 -key-threshold=1 -format=json) || { echo "OpenBao doesn't run:"; docker logs $B 2>&1 | tail -5; exit 2; }
UNSEAL=$(echo "$init" | python3 -c 'import json,sys;print(json.load(sys.stdin)["unseal_keys_b64"][0])'); ROOT=$(echo "$init" | python3 -c 'import json,sys;print(json.load(sys.stdin)["root_token"])')
bao operator unseal "$UNSEAL" > /dev/null
for _ in $(seq 20); do bao status -format=json 2> /dev/null | grep -q '"is_self": true\|"ha_mode": "active"' && break; sleep 1; done
bao secrets enable transit > /dev/null || exit 2
bao write -f transit/keys/excalipanel > /dev/null
printf 'path "transit/encrypt/excalipanel" { capabilities = ["update"] }\npath "transit/decrypt/excalipanel" { capabilities = ["update"] }\npath "transit/rewrap/excalipanel" { capabilities = ["update"] }\n' | docker exec -i -e BAO_ADDR=http://127.0.0.1:8200 -e BAO_TOKEN="$ROOT" $B bao policy write excalipanel - > /dev/null
token() { bao token create -policy=excalipanel -period=768h -orphan -field=token > "$D/token"; }
token
echo "$(bao version)"

export EXCALIPANEL_ADDRESS=http://localhost:$W EXCALIPANEL_LISTEN=127.0.0.1:$W EXCALIPANEL_DATA="$D/data" EXCALIPANEL_BACKUPS="$D/backups" EXCALIPANEL_KEY_GRACE=1 no_proxy='*'
# a server that was there before, with somebody in it
"$S" & server=$!; within 20 200 > /dev/null; kill $server; wait $server 2>/dev/null
python3 - "$D/data/server.db" <<'P'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1]); db.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES ('u', 'x', 'y', 'somebody@example.com', 'Somebody', 1)"); db.commit()
P
rm -f "$D"/backups/*
check "it's plain at first" "$(grep -c somebody@example.com "$D"/data/server.db*  | grep -vc ':0')" 1
export EXCALIPANEL_KEY=vault:http://127.0.0.1:$P/transit/excalipanel EXCALIPANEL_KEY_TOKEN_FILE="$D/token"
"$S" > "$D/out" 2>&1; check "it doesn't start with plain data and a key" "$(grep -c 'excalipanel-server encrypt' "$D/out")" 1
"$S" encrypt > /dev/null; check "it's encrypted" "$(cat "$D"/data/* | grep -c 'somebody@example.com\|SQLite format')" 0
"$S" > "$D/log" 2>&1 & server=$!
check "it runs" "$(within 20 200)" 200
for _ in $(seq 20); do ls "$D"/backups/*.db > /dev/null 2>&1 && break; sleep 1; done
backup=$(ls "$D"/backups/*.db | head -1); cp "$backup" "$D/old.db"; cp "$backup.key" "$D/old.db.key"
check "so is the backup" "$(grep -c 'somebody@example.com' "$backup")" 0

bao write -f transit/keys/excalipanel/rotate > /dev/null
check "with a new version of the key everything is still read" "$("$S" rehearse "$backup" | grep -c '1 people')" 1
"$S" wrap-again > /dev/null
check "both are encrypted by the new version" "$(cat "$D/data/server.db.key" "$backup.key" | grep -c 'vault:v2:')" 2
bao write transit/keys/excalipanel/config min_decryption_version=2 > /dev/null
check "the backup can still be used once the old version is retired" "$("$S" rehearse "$backup" | grep -c '1 people')" 1
check "a copy that somebody took before can't" "$("$S" check "$D/old.db" 2>&1 | grep -c 'says no')" 1

bao operator seal > /dev/null
check "sealed, it goes on for a while" "$(sleep 5; health)" 200
check "and then stops" "$(within 200 503)" 503
bao operator unseal "$UNSEAL" > /dev/null
check "unsealed, it goes on by itself" "$(within 60 200)" 200
bao token revoke "$(cat "$D/token")" > /dev/null
check "with its token revoked it stops within a minute or so" "$(within 75 503)" 503
before=$(cat "$D"/data/server.db | sha256sum)
check "and nothing plain is written meanwhile" "$(cat "$D"/data/* | grep -c 'somebody@example.com\|SQLite format')" 0
check "nor anything at all" "$(cat "$D"/data/server.db | sha256sum)" "$before"
token
check "with another one it goes on" "$(within 60 200)" 200
kill $server; wait $server 2>/dev/null; server=

mkdir "$D/new"; cp "$backup" "$D/new/server.db"; cp "$backup.key" "$D/new/server.db.key"
check "the backup is a server again somewhere else" "$(EXCALIPANEL_DATA="$D/new" "$S" evidence | python3 -c 'import json,sys;print(json.load(sys.stdin)["place"]["encryption"][:11])')" excalipanel
old=$(cat "$D/data/server.db.key")
"$S" new-data-key > /dev/null && check "the data gets another key" "$("$S" rehearse "$D/data/server.db" | grep -c '1 people')$([ "$old" != "$(cat "$D/data/server.db.key")" ] && echo " and it's another one")" "1 and it's another one" || bad=1
"$S" decrypt > /dev/null || bad=1
check "and can be plain again" "$(grep -q somebody@example.com "$D/data/server.db" && echo yes)" yes
exit $bad
