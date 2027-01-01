//! The server. Without a command it runs, and with one it looks after what's kept.

use excalipanel_service::config::{Config, key_service};
use excalipanel_service::{Service, api, backups, crypt, jobs, moving, real_clock, sql, store};
use std::path::PathBuf;

const HELP: &str = "excalipanel-server: shared landscapes for Excalipanel

  excalipanel-server                          runs, with what's set in the environment
  excalipanel-server backup <file>            writes a copy of the database, also while the server runs
  excalipanel-server check <file>             says whether a copy is whole
  excalipanel-server rehearse <file>          gets everything back from a copy, only to see whether that works
  excalipanel-server evidence                 tells what there is to show to somebody who has to look into security, as JSON
  excalipanel-server list <file>              lists the landscapes in a database or a copy
  excalipanel-server recover <file> <landscape> <time> <to>
                                              writes a landscape as it was at a time, such as 2026-12-29T15:00:00Z, to an
                                              .excalipanel file. Nothing on the server changes
  excalipanel-server without-sso <organization>
                                              lets the people of an organization in again without its single sign-on, if
                                              that fails and nobody there can. Its id is in the address of its page
  excalipanel-server without-rules <organization>
                                              lets an organization be opened from everywhere again, if its rules keep everybody out
  excalipanel-server make-admin <organization> <address>
                                              makes a member an admin, if there's none left who gets in

  For accounts that are kept here, which docs/architecture/accounts.md explains:

  excalipanel-server accounts                 lists them
  excalipanel-server person <address> <name>  makes one, and gives the address to choose its password with
  excalipanel-server new-password <address>   gives such an address again, to somebody who forgot it
  excalipanel-server set-password <address>   takes the password from the standard input instead
  excalipanel-server without <address>        turns one off, and ends what's open with it. with <address> turns it on again
  excalipanel-server accounts-from-provider   gives everybody who came in by the identity provider an account, with all they have

  With the server stopped:

  excalipanel-server go-back <file>           puts a copy into the place of the database, after an update that didn't work out, or if it's
                                              damaged. What was there stays next to it
  excalipanel-server move --to postgres://... moves all data from the file into Postgres, which has to be empty. The file stays as it is. An
                                              address in a file, as file:/run/secrets/database, isn't seen by others on the same computer
  excalipanel-server move --to <file>         and back, with EXCALIPANEL_DATABASE set to where it is now

  And for encryption, which docs/architecture/encryption.md explains:

  excalipanel-server new-key <file>           puts a new key into a file, before those that are in it
  excalipanel-server encrypt | decrypt        encrypts all data with what's in EXCALIPANEL_KEY, or the other way round
  excalipanel-server new-data-key             has all data be encrypted with another key

  And while it runs:

  excalipanel-server wrap-again [<key>]       after there's a new version of the key: has the data and the backups need only that. Or has them
                                              need another key service from now on, with EXCALIPANEL_NEW_KEY_TOKEN for that one

What's set is in service/README.md.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(|a| a.as_str()).collect();
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

/// The account with an address.
fn whose(s: &Service, email: &str) -> Result<String, String> {
    let all = s.accounts().map_err(|e| e.to_string())?;
    all.into_iter().find(|a| a.email == email.trim().to_lowercase()).map(|a| a.user).ok_or_else(|| format!("{email} has no account here"))
}

fn run(args: &[&str]) -> Result<(), String> {
    let config = || Config::from_env(|n| std::env::var(n).ok());
    let said = |e: excalipanel_service::Error| e.to_string();
    let get = |n: &str| std::env::var(format!("EXCALIPANEL_{n}")).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    // what's done with a file needs nothing else to be set
    let key = || get("KEY").map(|k| key_service(&k, get, get("CA").map(PathBuf::from).as_deref())).transpose();
    let needed = || key()?.ok_or("Set EXCALIPANEL_KEY to what has the key, or is to have it.".to_string());
    let now = real_clock()();
    let service = || {
        let s = Service::beside(config()?, real_clock()).map_err(said)?;
        match s.locked() {
            Some(why) => Err(format!("The data is locked: {why}")),
            None => Ok(s),
        }
    };
    // accounts can be there before the server was started for the first time
    let begun = || {
        let c = config()?;
        if c.database.is_some() || c.data.join("server.db").exists() { service() } else { Service::open(c, real_clock()).map_err(said) }
    };
    match args {
        [] => tokio::runtime::Runtime::new().map_err(|e| e.to_string())?.block_on(serve(config()?)),
        ["backup", to] => {
            let c = config()?;
            let s = match &c.database {
                None => store::Store::open(&c.data.join("server.db"), crypt::for_server(&c.data, c.key.as_deref(), now).map_err(said)?),
                Some(a) => store::Store::open_in(a, sql::How::Beside, &c.data.join(crypt::POSTGRES), crypt::of_postgres(&c.data, c.key.as_deref(), now).map_err(said)?),
            }.map_err(said)?;
            backups::write(&s, &PathBuf::from(to)).map_err(said)?;
            println!("Written, and it's whole.");
            Ok(())
        }
        ["check", file] => {
            backups::check(&PathBuf::from(file), key()?.as_deref()).map_err(said)?;
            println!("It's whole.");
            Ok(())
        }
        ["list", file] => {
            let day = |t: i64| chrono::DateTime::from_timestamp_millis(t).unwrap_or_default().format("%Y-%m-%d %H:%MZ").to_string();
            for (id, organization, name, created, changed, deleted) in backups::list(&PathBuf::from(file), key()?.as_deref()).map_err(said)? {
                println!("{id}  {organization} / {name}  since {}, changed {}{}", day(created), day(changed), if deleted { ", deleted" } else { "" });
            }
            Ok(())
        }
        ["recover", file, landscape, time, to] => {
            let time = chrono::DateTime::parse_from_rfc3339(time).map_err(|e| format!("{time} isn't a time: {e}"))?.timestamp_millis();
            let to = PathBuf::from(to);
            if to.exists() {
                return Err(format!("{} is there already", to.display()));
            }
            let (p, seq) = backups::as_it_was(&PathBuf::from(file), key()?.as_deref(), landscape, time).map_err(said)?;
            excalidraw_rs::app::write_file(&to, p.to_file().as_bytes()).map_err(|e| e.to_string())?;
            println!("Written as it was after change {seq}, with {} objects and {} diagrams. The server wasn't changed.", p.model.objects.len(), p.model.diagrams.len());
            Ok(())
        }
        ["without-sso", organization] => {
            service()?.lift_sso(organization).map_err(said)?;
            println!("People get in without single sign-on again. It can still be used, and an admin can have it be needed once more.");
            Ok(())
        }
        ["without-rules", organization] => {
            service()?.lift_rules(organization).map_err(said)?;
            println!("The organization can be opened from everywhere again.");
            Ok(())
        }
        ["make-admin", organization, email] => {
            service()?.make_admin(organization, email).map_err(said)?;
            println!("{email} is an admin now.");
            Ok(())
        }
        ["accounts"] => {
            for a in begun()?.accounts().map_err(said)? {
                println!("{}  {}{}", a.email, a.name, if a.off { ", turned off" } else if a.ready { "" } else { ", has no password yet" });
            }
            Ok(())
        }
        ["person", email, name] => {
            let link = begun()?.add_account(email, name, true).map_err(said)?.unwrap_or_default();
            println!("{name} can choose a password here, once and within three days:\n\n  {link}\n");
            Ok(())
        }
        ["new-password", email] => {
            let s = service()?;
            let link = s.renew_account(&whose(&s, email)?, true).map_err(said)?.unwrap_or_default();
            println!("Another password can be chosen here, once and within three days:\n\n  {link}\n");
            Ok(())
        }
        ["set-password", email] => {
            // not as an argument, which others on the same computer can see
            let mut p = String::new();
            std::io::stdin().read_line(&mut p).map_err(|e| e.to_string())?;
            service()?.set_password(email, p.trim_end_matches(['\r', '\n'])).map_err(said)?;
            println!("{email} has this password from now on.");
            Ok(())
        }
        [on @ ("with" | "without"), email] => {
            let s = service()?;
            s.turn_account(&whose(&s, email)?, *on == "without").map_err(said)?;
            println!("{email} {}.", if *on == "with" { "gets in again" } else { "doesn't get in any more" });
            Ok(())
        }
        ["accounts-from-provider"] => {
            let all = service()?.accounts_from_provider().map_err(said)?;
            println!("{} people have an account here from now on, with all they had. Each can choose a password at their address, once and within three days:\n", all.len());
            all.iter().for_each(|(email, link)| println!("  {email}\n  {link}\n"));
            Ok(())
        }
        ["go-back", file] => {
            let (c, file) = (config()?, PathBuf::from(file));
            let aside = match &c.database {
                None => backups::go_back(&c.data, &file, c.key.as_deref(), now),
                Some(a) => moving::go_back(&c.data, a, &file, c.key.as_deref(), now),
            }.map_err(said)?;
            let place = if c.database.is_some() { "in the folder with the data" } else { "next to it" };
            println!("The server has what's in {} from now on. What was there is in {aside}, {place}. Start the version of the server now that this is of.", file.display());
            Ok(())
        }
        ["move", "--to", to] => {
            let c = config()?;
            let into = to.starts_with("postgres") || to.starts_with("file:");
            let done = match &c.database {
                None if into => moving::to_postgres(&c.data, &sql::Address::read(to, c.ca.as_deref())?, c.key.as_deref(), now),
                None => return Err("The data is in a file already. Say postgres://... to move it into Postgres, or set EXCALIPANEL_DATABASE to where it is.".into()),
                Some(_) if into => return Err("The data is in Postgres already. Move it into a file first, or take EXCALIPANEL_DATABASE away if it isn't.".into()),
                Some(a) => moving::to_file(&c.data, a, &PathBuf::from(to), c.key.as_deref(), now),
            }.map_err(said)?;
            for t in &done {
                println!("{:>10}  {}  {}", t.rows, &t.print[..16], t.table);
            }
            println!("All {} tables arrived, and were compared. What was there before is as it was.", done.len());
            if into {
                println!("Set EXCALIPANEL_DATABASE to that address before you start the server. What's in Postgres is only encrypted if whoever runs that sees to it. Delete {} once you're sure.", c.data.join("server.db").display());
            } else {
                println!("Take EXCALIPANEL_DATABASE away before you start the server, if this is where it's to look.");
            }
            Ok(())
        }
        ["rehearse", file] => {
            // whether or not the server runs, as nothing of it is touched
            let c = config()?;
            let r = excalipanel_service::place::rehearse(&PathBuf::from(file), &c.data, c.key.as_deref(), &*real_clock()).map_err(said)?;
            println!("All of it can be got back: {} landscapes with {} changes and {} pictures, and {} people, in {} seconds.", r.landscapes, r.changes, r.images, r.people, (r.took + 999) / 1000);
            Ok(())
        }
        ["evidence"] => {
            println!("{}", serde_json::to_string_pretty(&service()?.evidence().map_err(said)?).map_err(|e| e.to_string())?);
            Ok(())
        }
        ["new-key", to] => {
            crypt::new_key_file(&PathBuf::from(to)).map_err(said)?;
            println!("There's a new key in {to}. If there were others before, these are still in it, for what was encrypted with them.\nKeep a copy somewhere else: without it nobody can ever read the data again.");
            Ok(())
        }
        ["encrypt"] => {
            let c = config()?;
            if let Some(a) = &c.database {
                return Err(format!("The data is in {a}, and this can't encrypt what's there: only whoever runs that can. Backups, and what secrets of webhooks are made of, are encrypted as soon as the server starts with EXCALIPANEL_KEY."));
            }
            crypt::encrypt(&c.data, &*needed()?, now).map_err(said)?;
            println!("The data is encrypted from now on, and so are copies that were made before updates.");
            let plain: Vec<String> = c.backups.iter().filter_map(|d| std::fs::read_dir(d).ok()).flatten().flatten().map(|f| f.path())
                .filter(|p| p.extension().is_some_and(|e| e == "db") && crypt::is_plain(p).is_ok_and(|p| p == Some(true))).map(|p| p.display().to_string()).collect();
            if !plain.is_empty() {
                println!("These backups are from before, and anybody can still read them. Delete them once there are newer ones:\n  {}", plain.join("\n  "));
            }
            Ok(())
        }
        ["decrypt"] => {
            let c = config()?;
            if c.database.is_some() {
                crypt::no_key_with_postgres(&c.data, &*needed()?, now).map_err(said)?;
                println!("Backups from now on can be read by anybody who has them. Those from before keep their key. Take EXCALIPANEL_KEY away before you start the server.");
                return Ok(());
            }
            crypt::decrypt(&c.data, &*needed()?, now).map_err(said)?;
            println!("The data can be read by anybody who has the file. Take EXCALIPANEL_KEY away before you start the server.");
            Ok(())
        }
        ["wrap-again", rest @ ..] if rest.len() < 2 => {
            let c = config()?;
            let to = rest.first().map(|k| key_service(k, |n| get(&format!("NEW_{n}")), c.ca.as_deref())).transpose()?;
            let all = crypt::with_keys([c.data.as_path()].into_iter().chain(c.backups.as_deref()));
            let n = crypt::wrap_again(&all, &*needed()?, to.as_deref(), now).map_err(said)?;
            println!("The keys of {n} databases are encrypted with the newest key{}.", if to.is_some() { " there. Set EXCALIPANEL_KEY to that, and start the server again" } else { "" });
            Ok(())
        }
        ["new-data-key"] => {
            let c = config()?;
            if c.database.is_some() {
                crypt::new_key_with_postgres(&c.data, &*needed()?, now).map_err(said)?;
                println!("Backups have another key from now on. Those from before keep theirs. What's in Postgres has nothing to do with it.");
                return Ok(());
            }
            crypt::new_data_key(&c.data, &*needed()?, now).map_err(said)?;
            println!("The data is encrypted with another key now. Backups from before keep theirs.");
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}

/// By Ctrl+C, or as Docker and systemd do it.
async fn stopped() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        if let Ok(mut t) = signal(SignalKind::terminate()) {
            tokio::select! {
                _ = t.recv() => {}
                _ = tokio::signal::ctrl_c() => {}
            }
            return;
        }
    }
    let _ = tokio::signal::ctrl_c().await;
}

async fn serve(c: Config) -> Result<(), String> {
    let (listen, address, provider) = (c.listen, c.address.clone(), c.provider.clone());
    let s = Service::open(c, real_clock()).map_err(|e| e.to_string())?;
    let l = tokio::net::TcpListener::bind(listen).await.map_err(|e| format!("{listen} can't be listened on: {e}"))?;
    match (s.locked(), &s.config.key) {
        (Some(why), _) => println!("The data is locked until its key can be had: {why}"),
        (None, Some(k)) if s.config.database.is_some() => println!("Backups are encrypted. Their key is with {}", k.about()),
        (None, Some(k)) => println!("The data is encrypted. Its key is with {}", k.about()),
        _ => {}
    }
    if let Some(a) = s.config.database.as_ref().filter(|a| a.is_trusting()) {
        println!("Somebody between here and {} could read what's in it, or answer in its place. Say sslmode=verify-full in the address, so that it's looked at who that is", a.host());
    }
    match &s.config.database {
        None => println!("Listening on {listen} for {address}. Data is in {}", s.store.path.display()),
        Some(a) => println!("Listening on {listen} for {address}. Data is in {a}, and what goes with it in {}. It's only encrypted there if whoever runs that sees to it: this server doesn't", s.config.data.display()),
    }
    if let Some(p) = provider {
        println!("People sign in with {p:?}");
    }
    if s.config.accounts {
        println!("People sign in with an account that's kept here");
        if s.config.proxies.is_empty() && !listen.ip().is_loopback() {
            println!("Say in EXCALIPANEL_PROXIES which proxy is before this server. Without that whoever is on the same network can say they're somewhere else, and guess passwords for longer");
        }
        match s.locked().is_none().then(|| s.first_account()).transpose().map_err(|e| e.to_string())?.flatten() {
            Some(link) => println!("Nobody has been here yet. {} can choose a password here, once and within three days:\n\n  {link}\n", s.config.operators[0]),
            None if s.config.operators.is_empty() => println!("Set EXCALIPANEL_OPERATORS to your mail address, to be the first one"),
            None => {}
        }
    } else if s.identity.provider().is_none() {
        println!("Nobody can sign in, as EXCALIPANEL_ISSUER and EXCALIPANEL_CLIENT aren't set, and EXCALIPANEL_ACCOUNTS is no");
    }
    tokio::spawn(jobs::run(s.clone()));
    let (done, ending) = (s.clone(), s.clone());
    axum::serve(l, api::router(s).into_make_service_with_connect_info::<std::net::SocketAddr>()).with_graceful_shutdown(async move {
        stopped().await;
        // whoever listens would go on for as long as they like
        ending.hub.forget();
        ending.boards.forget();
    }).await.map_err(|e| e.to_string())?;
    done.keep_meters().map(drop).map_err(|e| e.to_string())
}
