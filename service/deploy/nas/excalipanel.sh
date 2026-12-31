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
own() { if [ "$(id -u)" = 0 ]; then . ./.env; chown -hR "$PUID:$PGID" "$@"; fi; }
# a new file, made where no container can put something in its way, and then put into its place at once
fresh() { mktemp ./.new.XXXXXXXX; }
secret() { head -c 32 /dev/urandom | base64 | tr -d '/+=\n'; }
# who was set up before the server had accounts of its own has Dex say who somebody is
with_dex() { [ -e .env ] && ! grep -q '^ISSUER=' .env; }
compose() { if with_dex; then docker compose --profile dex "$@"; else docker compose "$@"; fi; }
up() { compose up -d --wait --wait-timeout 120 || { compose logs --no-color --tail 5 >&2; fail "It didn't start. The lines above say why."; }; }
server() {
  # it needs its database, also if all of it is stopped
  if in_postgres; then compose up -d --wait --wait-timeout 120 postgres > /dev/null; fi
  compose run --rm --no-deps -T excalipanel excalipanel-server "$@"
}
# whether the data is in Postgres, and the compose files for having it there
in_postgres() { grep -q '^COMPOSE_FILE=.*compose\.postgres\.yaml' .env; }
WITH_POSTGRES=compose.yaml:compose.postgres.yaml
# what would mean something else in the files that it's put into
plain() { case $1 in *[\'\"\\\`\$\|\#]*) fail "$1 has a quote or something else in it that can't be used here";; esac; }

# dex reads one file. It's made anew of what's in ./people whenever that changes: address, name, id, and what became of the password
write_dex() {
  . ./.env
  new=$(fresh)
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
    done < ./people
  } > "$new"
  own "$new"
  mv "$new" ./dex/dex.yaml
}
# somebody by their whole address: what's kept of them, or everybody else
one_of() { M="$1" awk -F'|' '$1 == ENVIRON["M"]' ./people; }
all_but() { M="$1" awk -F'|' '$1 != ENVIRON["M"]' ./people; }

ask_person() {
  ask EMAIL "Mail address, which is also what they sign in with" ""
  EMAIL=$(printf '%s' "$EMAIL" | tr 'A-Z' 'a-z')
  ask WHO "Name" "${EMAIL%%@*}"
  plain "$EMAIL"; plain "$WHO"
  case $EMAIL in ?*@?*) ;; *) fail "$EMAIL isn't a mail address";; esac
  if [ -z "${PASSWORD:-}" ]; then
    [ -t 0 ] || fail "PASSWORD is missing"
    stty -echo; printf 'Password, 10 letters at least: '; read -r PASSWORD; stty echo; say
  fi
  [ ${#PASSWORD} -ge 10 ] || fail "That's too short."
}

# an account that the server keeps, or another password for it. That's given by the way in, as others can see how a program was called
add_account() {
  if ! server accounts | cut -d' ' -f1 | grep -qxF "$EMAIL"; then server person "$EMAIL" "$WHO" > /dev/null; fi
  printf '%s\n' "$PASSWORD" | server set-password "$EMAIL" > /dev/null || fail "Take another password. Nothing else was changed."
  # they could have been taken out before
  server with "$EMAIL" > /dev/null
}

# the same with Dex, which has them in ./people
add_to_dex() {
  # given by the way in, as others can see how a program was called
  hash=$(printf '%s\n%s\n' "$PASSWORD" "$PASSWORD" | docker run --rm -i caddy:2 caddy hash-password --algorithm bcrypt 2>/dev/null | tail -n 1)
  case $hash in '$2'*) ;; *) fail "The password couldn't be kept.";; esac
  touch ./people
  id=$(one_of "$EMAIL" | head -n 1 | cut -d'|' -f3)
  [ -n "$id" ] || id=$(secret | cut -c1-20)
  new=$(fresh)
  { all_but "$EMAIL"; say "$EMAIL|$WHO|$id|$hash"; } > "$new"
  mv "$new" ./people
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
  # nothing is there until all of it is, so that it can be begun again
  trap 'rm -f .env .new.*' EXIT
  ask_person
  mkdir -p data backups caddy certificate key
  new=$(fresh)
  {
    say "NAME=$NAME"; say "PORT=$PORT"; say "PLACE='$PLACE'"; say "PUID=${PUID:-$(id -u)}"; say "PGID=${PGID:-$(id -g)}"; say "TZ=${TZ:-UTC}"
    say "OPERATORS=$EMAIL"; say "FOUNDERS=$EMAIL"
    say "# who people sign in with: accounts that this server keeps. For another provider set ISSUER, CLIENT, CLIENT_SECRET and PROVIDER"
    say "ACCOUNTS=yes"; say "ISSUER="; say "CLIENT="
    [ -z "${IMAGE:-}" ] || say "IMAGE=$IMAGE"
  } > "$new"
  mv "$new" .env
  own data backups caddy certificate key
  add_account
  trap - EXIT
  say; say "Ready. Go on with:  ./excalipanel.sh start"
  ;;
start)
  up
  . ./.env
  if [ ! -L certificate/root.crt ] && grep -q 'BEGIN CERTIFICATE' certificate/root.crt 2>/dev/null; then
    new=$(fresh); cat certificate/root.crt > "$new"; chmod 644 "$new"; mv "$new" excalipanel-certificate.crt
  fi
  say "It runs at https://$NAME:$PORT"
  say "Browsers and the app trust it once excalipanel-certificate.crt, which is in this folder, is known to each computer. How is in docs/architecture/nas.md."
  ;;
stop) compose down ;;
person)
  . ./.env
  if with_dex; then ask_person; add_to_dex; write_dex; compose restart dex
  elif [ "${ACCOUNTS:-no}" = yes ]; then ask_person; add_account
  else fail "People sign in with $ISSUER, so that's where they get an account."; fi
  say "$WHO can sign in as $EMAIL. Invite them on the page of your organization."
  ;;
accounts)
  with_dex || fail "There's nothing to change: Dex isn't used."
  mkdir -p backups
  # the way back, if it's needed
  server backup "/backups/before-accounts-$(date +%Y-%m-%d-%H%M%S).db"
  compose stop excalipanel dex
  new=$(fresh); { cat .env; say "ACCOUNTS=yes"; say "ISSUER="; say "CLIENT="; } > "$new"
  cp .env "$new.old"; own "$new"; mv "$new" .env
  if ! said=$(server accounts-from-provider); then mv "$new.old" .env; up; fail "It didn't work, and all is as it was."; fi
  rm -f "$new.old"
  docker compose --profile dex rm -sf dex > /dev/null 2>&1 || true
  # said before it's started, as nobody can read it again
  say "$said"
  up
  say "Pass each address on to whom it's for. Dex isn't needed any more, and nor are the folder dex and the file people."
  ;;
remove)
  [ -n "${2:-}" ] || fail "Whom? ./excalipanel.sh remove ann@example.com"
  if ! with_dex; then server without "$2"; exit; fi
  [ -n "$(one_of "$2")" ] || fail "$2 isn't there"
  new=$(fresh); all_but "$2" > "$new"; mv "$new" ./people
  write_dex; compose restart dex
  say "$2 can't sign in any more. Remove them from your organization too, which ends what they have open."
  ;;
encrypt)
  . ./.env
  [ -z "${KEY:-}" ] || fail "It's encrypted already."
  compose stop excalipanel
  if in_postgres; then say "The data itself is in Postgres, and stays readable for whoever has this NAS. Backups are encrypted from now on."; fi
  [ -e key/excalipanel.key ] || compose run --rm --no-deps -T excalipanel excalipanel-server new-key /key/excalipanel.key
  if ! in_postgres && [ -e data/server.db ]; then compose run --rm --no-deps -T -e EXCALIPANEL_KEY=file:/key/excalipanel.key excalipanel excalipanel-server encrypt || { up; fail "It couldn't be encrypted. The server goes on as it was."; }; fi
  say "KEY=file:/key/excalipanel.key" >> .env
  up
  say "Copy key/excalipanel.key to somewhere that isn't this NAS, now. Without it nobody can ever read your data again."
  ;;
postgres)
  in_postgres && fail "The data is in Postgres already."
  . ./.env
  if [ -n "${KEY:-}" ]; then
    say "Your data is encrypted now. In Postgres it won't be: only backups will, and whoever has this NAS can read the rest."
    ask SURE "Move it anyway? yes or no" "no"
    [ "$SURE" = yes ] || fail "Nothing was changed."
  fi
  [ ! -e postgres/data ] || [ -z "$(ls -A postgres/data)" ] || fail "There's something in postgres/data already. Put it somewhere else first."
  mkdir -p backups postgres/data
  server backup "/backups/before-postgres-$(date +%Y-%m-%d-%H%M%S).db" || fail "There has to be a backup first, and that didn't work. Nothing was changed."
  word=$(secret)
  new=$(fresh); say "$word" > "$new"; mv "$new" postgres/password
  new=$(fresh); say "postgres://excalipanel:$word@postgres:5432/excalipanel?sslmode=disable" > "$new"; mv "$new" postgres/address
  own postgres
  back() { COMPOSE_FILE=$WITH_POSTGRES compose rm -sf postgres; rm -rf postgres/data postgres/password postgres/address; rmdir postgres 2> /dev/null || true; up; fail "$1 The server goes on with the file."; }
  COMPOSE_FILE=$WITH_POSTGRES compose up -d --wait --wait-timeout 120 postgres || back "Postgres didn't start."
  compose stop excalipanel
  # it comes from the file, so there's no other database yet
  COMPOSE_FILE=$WITH_POSTGRES compose run --rm --no-deps -T -e EXCALIPANEL_DATABASE= excalipanel excalipanel-server move --to file:/database/address || back "It couldn't be moved."
  say "COMPOSE_FILE=$WITH_POSTGRES" >> .env
  up
  say "The data is in Postgres now, in the folder postgres. data/server.db is what it was before. Delete it once you're sure. ./excalipanel.sh file goes back."
  ;;
file)
  in_postgres || fail "The data is in a file already."
  mkdir -p backups
  server backup "/backups/before-file-$(date +%Y-%m-%d-%H%M%S).db" || fail "There has to be a backup first, and that didn't work. Nothing was changed."
  compose stop excalipanel
  aside=$(date +%Y-%m-%d-%H%M%S)
  for f in server.db server.db.key; do if [ -e "data/$f" ]; then mv "data/$f" "data/replaced-$aside.${f#server.}"; fi; done
  server move --to /data/server.db || { up; fail "It couldn't be moved. The server goes on with Postgres."; }
  compose rm -sf postgres
  new=$(fresh); grep -v '^COMPOSE_FILE=' .env > "$new"; mv "$new" .env
  up
  say "The data is in data/server.db again. What's in the folder postgres is old now. Delete it once you're sure."
  ;;
backup) mkdir -p backups; server backup "/backups/by-hand-$(date +%Y-%m-%d-%H%M%S).db" ;;
rehearse) f=$(ls -t backups/*.db 2>/dev/null | head -n 1); [ -n "$f" ] || fail "There's no backup yet."; server rehearse "/$f" ;;
restore)
  [ -e "${2:-}" ] || fail "Which one? ./excalipanel.sh restore backups/<file>"
  case $2 in backups/*) ;; *) fail "Put it into the folder backups first.";; esac
  # whether it can be used is known before anything is stopped
  server check "/$2" || fail "That can't be used, so nothing was changed."
  compose stop excalipanel
  server go-back "/$2" || { up; fail "It didn't work, and the server goes on with what it had."; }
  # one from before it was encrypted is encrypted now
  . ./.env
  if [ -n "${KEY:-}" ] && [ ! -e "$2.key" ] && ! in_postgres; then server encrypt; fi
  # and in one from before there were accounts here nobody could sign in
  if [ "${ACCOUNTS:-no}" = yes ] && said=$(server accounts-from-provider); then case $said in "0 people"*) ;; *) say "$said";; esac; fi
  up ;;
update) compose pull --ignore-pull-failures; up; compose images ;;
restart) compose restart excalipanel; up ;;
server) shift; server "$@" ;;
*)
  say "./excalipanel.sh setup       asks what it needs to know, once
                start | stop
                restart     also after a stick with the key was put in
                person      somebody else who can sign in, or a new password for somebody
                remove <address>
                accounts    if you've had it for longer: does without Dex, and everybody keeps what they have
                encrypt     encrypts all data, with a key in the folder key
                postgres    moves the data into Postgres, for whoever wants it there. The file is better for most at home
                file        and back
                backup      one more, besides that of each day
                rehearse    gets everything back from the newest backup, only to see that it works
                restore backups/<file>
                update      gets newer versions, and starts these
                server ...  whatever else excalipanel-server can do" ;;
esac
