#!/bin/bash
# Everything that docs/architecture/nas.md says, with the real containers: nas.sh <image of the server> [folder for pictures]. It needs Docker, node and Playwright.
set -u
H=$(cd "$(dirname "$0")" && pwd); D=$(mktemp -d); N=nas.home.arpa; P=${NAS_PORT:-8443}; A=https://$N:$P; shots=${2:-}; bad=0
cp -r "$H/../../deploy/nas/." "$D"; cd "$D" || exit 2; chmod 755 "$D"
trap 'docker compose down -t 3 > /dev/null 2>&1; cd /; rm -rf "$D"' EXIT
check() { if [ "$2" = "$3" ]; then echo "ok    $1"; else echo "WRONG $1: $2 instead of $3"; bad=1; fi; }
x() { ./excalipanel.sh "$@" 2> "$D/err" || { echo "      $*: $(tail -8 "$D/err")" >&2; bad=1; false; }; }
person() { node "$H/nas.cjs" "$A" "$@" 2>&1; }
part() { python3 -c 'import json,sys;v=json.load(sys.stdin);print(v[sys.argv[1]])' "$1" 2> /dev/null; }

export PUID=1000 PGID=1000
IMAGE=$1 NAME=$N PORT=$P EMAIL=ann@home.example WHO=Ann PASSWORD=short ./excalipanel.sh setup > /dev/null 2>&1
check "a setup that goes wrong leaves nothing behind" "$(ls -A | grep -c '^\.env\|^people\|^\.new')" 0
IMAGE=$1 NAME=$N PORT=$P PLACE="At home, in the test" EMAIL=ann@home.example WHO="Ann Müller" PASSWORD='correct horse' x setup > /dev/null || exit 2
x start > /dev/null || { echo "WRONG it doesn't start"; exit 2; }
echo "ok    it starts"
check "its certificate is right for whoever has the file" "$(curl -sS --noproxy '*' --resolve $N:$P:127.0.0.1 --cacert excalipanel-certificate.crt -o /dev/null -w '%{http_code}' $A/health)" 200
check "and for nobody else" "$(curl -s --noproxy '*' --resolve $N:$P:127.0.0.1 -o /dev/null -w '%{http_code}' $A/health)" 000
check "Ann signs in and publishes something" "$(person ann@home.example 'correct horse' begin $shots | part landscapes)" "['Checkout example']"
check "a wrong password is refused" "$(person ann@home.example 'wrong horse!' refused)" refused
EMAIL=ben@home.example WHO=Ben PASSWORD='another horse' x person > /dev/null; sleep 2
check "Ben signs in, and is in no organization yet" "$(person ben@home.example 'another horse' look | part organizations)" "[]"
EMAIL=ben@home.example WHO=Ben PASSWORD='yet another horse' x person > /dev/null; sleep 2
check "his old password is no good after he has a new one" "$(person ben@home.example 'another horse' refused)" refused
check "and he's the same person with it" "$(person ben@home.example 'yet another horse' look | part name)" Ben
EMAIL=n@home.example WHO=N PASSWORD='a third horse' x person > /dev/null; sleep 2
check "somebody whose address is the end of another one is somebody else" "$(person n@home.example 'a third horse' look | part name)$(person ben@home.example 'yet another horse' look | part name)" NBen
x remove n@home.example > /dev/null; sleep 2
check "and only they are taken out" "$(person ben@home.example 'yet another horse' look | part name)" Ben
check "the server can't read what makes certificates" "$(docker compose exec -T excalipanel sh -c 'ls /caddy; find / -name root.key 2> /dev/null' 2> /dev/null | grep -c key)" 0
check "nobody else is asked who somebody is" "$(docker ps --format '{{.Names}}' | grep -c dex)" 0
EMAIL=n@home.example WHO=N PASSWORD='a fourth horse' x person > /dev/null; check "whoever was taken out can be put in again" "$(person n@home.example 'a fourth horse' look | part name)" N
echo rubbish > backups/rubbish.db; ./excalipanel.sh restore backups/rubbish.db > /dev/null 2>&1
check "a restore that can't be done stops nothing" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
rm backups/rubbish.db
x backup > /dev/null; check "there's a backup by hand" "$(ls backups/by-hand-*.db | wc -l)" 1
check "everything can be got back from it" "$(x rehearse | grep -c '1 landscapes')" 1
x encrypt > /dev/null; check "it's encrypted" "$(cat data/server.db* | grep -c 'ann@home.example')" 0
check "and all of it is there" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
check "the page says so" "$(person ann@home.example 'correct horse' look | part encrypted)" True
x stop > /dev/null; x start > /dev/null; check "it's all there after a restart" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
x restore "$(ls backups/by-hand-*.db)" > /dev/null; check "a backup from before it was encrypted is got back" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
check "and is encrypted now" "$(cat data/server.db* | grep -c 'ann@home.example')" 0
sleep 1; x backup > /dev/null; x restore "$(ls -t backups/by-hand-*.db | head -n 1)" > /dev/null; check "so is an encrypted one" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
x update > /dev/null; check "an update with an image of one's own goes on with that" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
# over to Postgres and back
./excalipanel.sh postgres > /dev/null 2>&1; check "what's encrypted isn't moved into Postgres without a yes" "$(ls -d postgres 2> /dev/null; person ann@home.example 'correct horse' look | part database)" False
SURE=yes x postgres > /dev/null; check "the data is in Postgres, all of it" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
check "and the page says that it isn't encrypted there" "$(person ann@home.example 'correct horse' look | part database)$(person ann@home.example 'correct horse' look | part encrypted)" TrueFalse
check "the password is in no list of what's set, and in no log" "$(w=$(cat postgres/password); { docker inspect $(docker compose ps -q); docker compose logs; } 2> /dev/null | grep -c "$w")" 0
check "nobody else gets to the database" "$(docker compose exec -T caddy wget -q -T 3 -O - http://postgres:5432 2>&1 | grep -c 'bad address')$(docker compose port postgres 5432 2> /dev/null | grep -c '[1-9]')" 10
sleep 1; x backup > /dev/null; x rehearse > /dev/null; check "a backup of it is encrypted" "$(cat "$(ls -t backups/by-hand-*.db | head -n 1)" | grep -c 'ann@home.example')" 0
x restore "$(ls -t backups/by-hand-*.db | head -n 1)" > /dev/null; check "and is got back" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
x stop > /dev/null; x start > /dev/null; x update > /dev/null; check "it's all there after a restart and an update" "$(person ann@home.example 'correct horse' look | part landscapes)" "['Checkout example']"
x stop > /dev/null; check "commands find it also if all of it is stopped" "$(x server evidence | grep -c '"checks"')" 1; x start > /dev/null
x file > /dev/null; check "and in a file again, encrypted" "$(person ann@home.example 'correct horse' look | part landscapes)$(person ann@home.example 'correct horse' look | part encrypted)$(cat data/server.db* | grep -c 'ann@home.example')" "['Checkout example']True0"
check "without anything of Postgres that runs" "$(docker compose ps -a --format '{{.Service}}' | grep -c postgres)" 0
begun=$(date +%s); x stop > /dev/null; check "it stops when it's told to, and isn't killed" "$([ $(($(date +%s) - begun)) -lt 9 ] && echo yes)" yes; x start > /dev/null
x remove ben@home.example > /dev/null; sleep 2; check "Ben can't sign in any more" "$(person ben@home.example 'yet another horse' refused)" refused
check "nothing in there runs as root" "$(docker compose top 2> /dev/null | grep -c '^root')" 0
exit $bad
