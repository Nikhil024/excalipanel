#!/bin/sh
# Looks after Excalipanel on a NAS: ./excalipanel.sh setup, and then what it says. See docs/architecture/nas.md.
set -eu
cd "$(dirname "$0")"
umask 077

say() { printf '%s\n' "$*"; }
fail() { say "$*" >&2; exit 1; }
# asks something. The answer can also come from a variable of the same name, so that nobody has to be there
ask() {
  eval "had=\${$1:-}"
  if [ -n "$had" ]; then return; fi
  if [ ! -t 0 ]; then [ -n "$3" ] || fail "$1 is missing: $2"; eval "$1=\$3"; return; fi
  printf '%s%s: ' "$2" "${3:+ [$3]}"
  read -r answer
  eval "$1=\${answer:-\$3}"
}
# whoever runs this with sudo makes files that the containers couldn't read
own() { if [ "$(id -u)" = 0 ]; then . ./.env; chown -R "$PUID:$PGID" "$@"; fi; }
secret() { head -c 32 /dev/urandom | base64 | tr -d '/+=\n'; }
compose() { docker compose "$@"; }
up() { compose up -d --wait --wait-timeout 120 || { compose logs --no-color --tail 5 excalipanel dex caddy >&2; fail "It didn't start. The lines above say why."; }; }
server() { compose run --rm --no-deps -T excalipanel excalipanel-server "$@"; }
# what would mean something else in the files that it's put into
plain() { case $1 in *[\'\"\\\`\$\|\#]*) fail "$1 has a quote or something else in it that can't be used here";; esac; }

# dex reads one file. It's made anew of the people in ./dex/people whenever these change: address, name, id, and what became of the password
write_dex() {
  . ./.env
  {
    say "issuer: https://$NAME:$PORT/dex"
    say "storage: { type: sqlite3, config: { file: /dex/dex.db } }"
    say "web: { http: 0.0.0.0:5556 }"
    say "oauth2: { skipApprovalScreen: true }"
    say "enablePasswordDB: true"
    say "staticClients:"
    say "  - { id: excalipanel, name: Excalipanel, secret: '$CLIENT_SECRET', redirectURIs: ['https://$NAME:$PORT/sign-in/back'] }"
    say "staticPasswords:"
    while IFS='|' read -r email name id hash; do
      [ -n "$email" ] && say "  - { email: '$email', username: '$name', userID: '$id', hash: '$hash' }"
    done < ./dex/people
  } > ./dex/dex.yaml.new
  mv ./dex/dex.yaml.new ./dex/dex.yaml
  own ./dex/dex.yaml ./dex/people
}

add_person() {
  ask EMAIL "Mail address, which is also what they sign in with" ""
  ask WHO "Name" "${EMAIL%%@*}"
  plain "$EMAIL"; plain "$WHO"
  case $EMAIL in ?*@?*) ;; *) fail "$EMAIL isn't a mail address";; esac
  if [ -z "${PASSWORD:-}" ]; then
    [ -t 0 ] || fail "PASSWORD is missing"
    stty -echo; printf 'Password, 10 letters at least: '; read -r PASSWORD; stty echo; say
  fi
  [ ${#PASSWORD} -ge 10 ] || fail "That's too short."
  # given by the way in, as others can see how a program was called
  hash=$(printf '%s\n%s\n' "$PASSWORD" "$PASSWORD" | docker run --rm -i caddy:2 caddy hash-password --algorithm bcrypt 2>/dev/null | tail -n 1)
  case $hash in '$2'*) ;; *) fail "The password couldn't be kept.";; esac
  touch ./dex/people
  id=$(grep -F "$EMAIL|" ./dex/people | head -n 1 | cut -d'|' -f3)
  [ -n "$id" ] || id=$(secret | cut -c1-20)
  grep -vF "$EMAIL|" ./dex/people > ./dex/people.new || true
  say "$EMAIL|$WHO|$id|$hash" >> ./dex/people.new
  mv ./dex/people.new ./dex/people
  write_dex
}

case ${1:-help} in setup|help|-h|--help) ;; *) [ -e .env ] || fail "Begin with ./excalipanel.sh setup";; esac

case ${1:-help} in
setup)
  [ ! -e .env ] || fail "It's set up already. What's set is in .env"
  docker compose version > /dev/null 2>&1 || fail "Docker with compose is missing. On Synology it's Container Manager, on QNAP Container Station."
  say "By which name do your computers reach this one? It has to be the same everywhere at home, such as diskstation.local or one that your router gives it."
  ask NAME "Name" "$(hostname | tr 'A-Z' 'a-z' | cut -d. -f1).local"
  ask PORT "Port, one that nothing else has" "8443"
  ask PLACE "Where it stands, for people who ask" "At home"
  case $NAME in *[!A-Za-z0-9.-]*) fail "$NAME isn't a name of a computer";; esac
  plain "$PLACE"
  case $PORT in ''|*[!0-9]*) fail "$PORT isn't a port";; esac
  say "Now you, who looks after it."
  mkdir -p data backups caddy dex key
  {
    say "NAME=$NAME"; say "PORT=$PORT"; say "PLACE='$PLACE'"; say "PUID=${PUID:-$(id -u)}"; say "PGID=${PGID:-$(id -g)}"; say "CLIENT_SECRET=$(secret)"; say "TZ=${TZ:-UTC}"
    [ -z "${IMAGE:-}" ] || say "IMAGE=$IMAGE"
  } > .env
  add_person || { rm -f .env; exit 1; }
  { say "OPERATORS=$EMAIL"; say "FOUNDERS=$EMAIL"; } >> .env
  own data backups caddy dex key
  say; say "Ready. Go on with:  ./excalipanel.sh start"
  ;;
start)
  up
  . ./.env
  cp caddy/caddy/pki/authorities/local/root.crt excalipanel-certificate.crt 2>/dev/null && chmod 644 excalipanel-certificate.crt || true
  say "It runs at https://$NAME:$PORT"
  say "Browsers and the app trust it once excalipanel-certificate.crt, which is in this folder, is known to each computer. How is in docs/architecture/nas.md."
  ;;
stop) compose down ;;
person) add_person; compose restart dex; say "$WHO can sign in as $EMAIL. Invite them on the page of your organization." ;;
remove)
  [ -n "${2:-}" ] || fail "Whom? ./excalipanel.sh remove ann@example.com"
  grep -qF "$2|" dex/people || fail "$2 isn't there"
  grep -vF "$2|" dex/people > dex/people.new || true
  mv dex/people.new dex/people; write_dex; compose restart dex
  say "$2 can't sign in any more. Remove them from your organization too, which ends what they have open."
  ;;
encrypt)
  . ./.env
  [ -z "${KEY:-}" ] || fail "It's encrypted already."
  compose stop excalipanel
  [ -e key/excalipanel.key ] || compose run --rm --no-deps -T excalipanel excalipanel-server new-key /key/excalipanel.key
  if [ -e data/server.db ]; then compose run --rm --no-deps -T -e EXCALIPANEL_KEY=file:/key/excalipanel.key excalipanel excalipanel-server encrypt; fi
  say "KEY=file:/key/excalipanel.key" >> .env
  up
  say "Copy key/excalipanel.key to somewhere that isn't this NAS, now. Without it nobody can ever read your data again."
  ;;
backup) mkdir -p backups; server backup "/backups/by-hand-$(date +%Y-%m-%d-%H%M%S).db" ;;
rehearse) f=$(ls -t backups/*.db 2>/dev/null | head -n 1); [ -n "$f" ] || fail "There's no backup yet."; server rehearse "/$f" ;;
restore)
  [ -e "${2:-}" ] || fail "Which one? ./excalipanel.sh restore backups/<file>"
  case $2 in backups/*) ;; *) fail "Put it into the folder backups first.";; esac
  compose stop excalipanel; server go-back "/$2"
  # one from before it was encrypted is encrypted now
  . ./.env
  if [ -n "${KEY:-}" ] && [ ! -e "$2.key" ]; then server encrypt; fi
  up ;;
update) compose pull; up; compose images ;;
server) shift; server "$@" ;;
*)
  say "./excalipanel.sh setup       asks what it needs to know, once
                start | stop
                person      somebody else who can sign in, or a new password for somebody
                remove <address>
                encrypt     encrypts all data, with a key in the folder key
                backup      one more, besides that of each day
                rehearse    gets everything back from the newest backup, only to see that it works
                restore backups/<file>
                update      gets newer versions, and starts these
                server ...  whatever else excalipanel-server can do" ;;
esac
