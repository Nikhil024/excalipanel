#!/bin/bash
# Somebody who set it up before the server had accounts of its own gets the new files, and goes over to these: nas-before.sh <image of the server>. It needs
# Docker, node, Playwright and the history of this repository.
set -u
H=$(cd "$(dirname "$0")" && pwd); D=$(mktemp -d); N=nas.home.arpa; P=${NAS_PORT:-8444}; A=https://$N:$P; bad=0; OLD=957f8fd
git -C "$H/../../.." archive $OLD:service/deploy/nas | tar x -C "$D" || exit 2
cd "$D" || exit 2; chmod 755 "$D"
trap 'docker compose --profile dex down -t 3 > /dev/null 2>&1; cd /; rm -rf "$D"' EXIT
check() { if [ "$2" = "$3" ]; then echo "ok    $1"; else echo "WRONG $1: $2 instead of $3"; bad=1; fi; }
x() { ./excalipanel.sh "$@" 2> "$D/err" || { echo "      $*: $(tail -8 "$D/err")" >&2; bad=1; false; }; }
person() { node "$H/nas.cjs" "$A" "$@" 2>&1; }
part() { python3 -c 'import json,sys;v=json.load(sys.stdin);print(v[sys.argv[1]])' "$1" 2> /dev/null; }
runs() { docker compose --profile dex ps --format '{{.Service}}' 2> /dev/null | grep -c '^dex$'; }

export PUID=1000 PGID=1000
IMAGE=$1 NAME=$N PORT=$P PLACE="At home, in the test" EMAIL=ann@home.example WHO="Ann Müller" PASSWORD='correct horse' x setup > /dev/null || exit 2
x start > /dev/null || { echo "WRONG it doesn't start"; exit 2; }
check "it's as it was before, with Dex" "$(person ann@home.example 'correct horse' begin | part landscapes) $(runs)" "['Checkout example'] 1"
cp "$H"/../../deploy/nas/{compose.yaml,Caddyfile,excalipanel.sh} .
x start > /dev/null
check "the new files change nothing by themselves" "$(person ann@home.example 'correct horse' look | part landscapes) $(runs)" "['Checkout example'] 1"
EMAIL=ben@home.example WHO=Ben PASSWORD='another horse' x person > /dev/null; sleep 2
check "Ben is let in the old way" "$(person ben@home.example 'another horse' look | part name)" Ben
said=$(x accounts)
check "Dex is gone" "$(runs)" 0
link() { printf '%s\n' "$said" | grep -A1 "^  $1" | grep -o 'https.*#.*'; }
check "Ann chooses a password, and has what she had" "$(person "$(link ann@home.example)" 'green grass grows' choose | part landscapes)" "['Checkout example']"
check "and gets in with it" "$(person ann@home.example 'green grass grows' look | part landscapes)" "['Checkout example']"
check "Ben as well" "$(person "$(link ben@home.example)" 'tea and biscuits' choose | part name)" Ben
check "it's done once" "$(./excalipanel.sh accounts 2>&1)" "There's nothing to change: Dex isn't used."
x stop > /dev/null; x start > /dev/null; check "it stays like this" "$(person ann@home.example 'green grass grows' look | part landscapes) $(runs)" "['Checkout example'] 0"
exit $bad
