//! The server. Without a command it runs, and with one it looks after what's kept.

use excalipanel_service::config::Config;
use excalipanel_service::{Service, api, backups, jobs, real_clock, store};
use std::path::PathBuf;

const HELP: &str = "excalipanel-server: shared landscapes for Excalipanel

  excalipanel-server                          runs, with what's set in the environment
  excalipanel-server backup <file>            writes a copy of the database, also while the server runs
  excalipanel-server check <file>             says whether a copy is whole
  excalipanel-server list <file>              lists the landscapes in a database or a copy
  excalipanel-server recover <file> <landscape> <time> <to>
                                              writes a landscape as it was at a time, such as 2026-12-29T15:00:00Z, to an
                                              .excalipanel file. Nothing on the server changes
  excalipanel-server without-sso <organization>
                                              lets the people of an organization in again without its single sign-on, if
                                              that fails and nobody there can. Its id is in the address of its page
  excalipanel-server make-admin <organization> <address>
                                              makes a member an admin, if there's none left who gets in

What's set is in service/README.md.";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(|a| a.as_str()).collect();
    if let Err(e) = run(&args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: &[&str]) -> Result<(), String> {
    let config = || Config::from_env(|n| std::env::var(n).ok());
    let said = |e: excalipanel_service::Error| e.to_string();
    match args {
        [] => tokio::runtime::Runtime::new().map_err(|e| e.to_string())?.block_on(serve(config()?)),
        ["backup", to] => {
            let s = store::Store::open(&config()?.data.join("server.db")).map_err(said)?;
            backups::write(&s, &PathBuf::from(to)).map_err(said)?;
            println!("Written, and it's whole.");
            Ok(())
        }
        ["check", file] => {
            backups::check(&PathBuf::from(file)).map_err(said)?;
            println!("It's whole.");
            Ok(())
        }
        ["list", file] => {
            let day = |t: i64| chrono::DateTime::from_timestamp_millis(t).unwrap_or_default().format("%Y-%m-%d %H:%MZ").to_string();
            for (id, organization, name, created, changed, deleted) in backups::list(&PathBuf::from(file)).map_err(said)? {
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
            let (p, seq) = backups::as_it_was(&PathBuf::from(file), landscape, time).map_err(said)?;
            excalidraw_rs::app::write_file(&to, p.to_file().as_bytes()).map_err(|e| e.to_string())?;
            println!("Written as it was after change {seq}, with {} objects and {} diagrams. The server wasn't changed.", p.model.objects.len(), p.model.diagrams.len());
            Ok(())
        }
        ["without-sso", organization] => {
            let s = Service::open(config()?, real_clock()).map_err(said)?;
            s.lift_sso(organization).map_err(said)?;
            println!("People get in without single sign-on again. It can still be used, and an admin can have it be needed once more.");
            Ok(())
        }
        ["make-admin", organization, email] => {
            Service::open(config()?, real_clock()).map_err(said)?.make_admin(organization, email).map_err(said)?;
            println!("{email} is an admin now.");
            Ok(())
        }
        _ => {
            println!("{HELP}");
            Ok(())
        }
    }
}

async fn serve(c: Config) -> Result<(), String> {
    let (listen, address, provider) = (c.listen, c.address.clone(), c.provider.clone());
    let s = Service::open(c, real_clock()).map_err(|e| e.to_string())?;
    let l = tokio::net::TcpListener::bind(listen).await.map_err(|e| format!("{listen} can't be listened on: {e}"))?;
    println!("Listening on {listen} for {address}. Data is in {}", s.store.path.display());
    match provider {
        Some(p) => println!("People sign in with {p:?}"),
        None => println!("Nobody can sign in, as EXCALIPANEL_ISSUER and EXCALIPANEL_CLIENT aren't set"),
    }
    tokio::spawn(jobs::run(s.clone()));
    let done = s.clone();
    axum::serve(l, api::router(s).into_make_service_with_connect_info::<std::net::SocketAddr>()).with_graceful_shutdown(async {
        let _ = tokio::signal::ctrl_c().await;
    }).await.map_err(|e| e.to_string())?;
    done.keep_meters().map(drop).map_err(|e| e.to_string())
}
