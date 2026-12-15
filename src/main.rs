#![forbid(unsafe_code)]
//! sigmaos-apple-music-dl — CLI over the AppleMusicDl entity store.
//!
//! Commands per entity (track (Track), download (Download)):
//!   <entity> add <id> [field ...] | list | get <id> | count
//!   stats
//!
//! Store: `--store PATH`, `$SIGMAOS_APPLE_MUSIC_DL_STORE`, else
//! `$XDG_STATE_HOME/sigmaos/apple-music-dl.db`.

use apple_music_dl::{AppleMusicDl, Download, Track};
use std::path::PathBuf;
use std::process::ExitCode;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-apple-music-dl: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-apple-music-dl [--store PATH] <command>\n\
         \n\
         commands:\n         \x20 track add <id> [fields...] | list | get <id> | count\n\
         \x20 download add <id> [fields...] | list | get <id> | count\n\
\
         \x20 stats";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn store_path(args: &[String]) -> Result<(PathBuf, Vec<String>), ExitCode> {
    let mut path = std::env::var("SIGMAOS_APPLE_MUSIC_DL_STORE")
        .map(PathBuf::from)
        .ok()
        .or_else(|| {
            std::env::var("XDG_STATE_HOME")
                .ok()
                .map(|d| PathBuf::from(d).join("sigmaos/apple-music-dl.db"))
        })
        .or_else(|| {
            std::env::var("HOME")
                .ok()
                .map(|h| PathBuf::from(h).join(".local/state/sigmaos/apple-music-dl.db"))
        })
        .unwrap_or_else(|| PathBuf::from("apple-music-dl.db"));
    let mut rest = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            match it.next() {
                Some(p) => path = PathBuf::from(p),
                None => return Err(fail("--store requires a path")),
            }
        } else {
            rest.push(a.clone());
        }
    }
    Ok((path, rest))
}

fn arg_at(args: &[String], i: usize) -> &str {
    args.get(i).map(String::as_str).unwrap_or("")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let (path, rest) = match store_path(&args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let mut mgr = match AppleMusicDl::load_from(&path) {
        Ok(m) => m,
        Err(e) => return fail(format!("cannot load {}: {e}", path.display())),
    };
    let (cmd, rest) = match rest.split_first() {
        Some((c, sub)) => (c.as_str(), sub),
        None => usage(),
    };

    let mut dirty = false;
    match cmd {
        "track" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                if let Err(err) = mgr.add_track(Track {
                    id: arg_at(rest, 1).to_string(),
                    name: arg_at(rest, 2).to_string(),
                    url: arg_at(rest, 3).to_string(),
                }) {
                    return fail(err);
                }
                dirty = true;
            }
            Some("list") => {
                for item in mgr.track_items() {
                    println!(
                        "{}",
                        [item.id.as_str(), item.name.as_str(), item.url.as_str()].join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_track(id) {
                    Some(item) => println!(
                        "{}",
                        [item.id.as_str(), item.name.as_str(), item.url.as_str()].join("\t")
                    ),
                    None => return fail(format!("no track {id:?}")),
                }
            }
            Some("count") => println!("{}", mgr.track_items().count()),
            _ => usage(),
        },
        "download" => match rest.first().map(String::as_str) {
            Some("add") => {
                if rest.len() < 2 {
                    usage();
                }
                mgr.add_download(Download {
                    id: arg_at(rest, 1).to_string(),
                    track_id: arg_at(rest, 2).to_string(),
                    path: arg_at(rest, 3).to_string(),
                });
                dirty = true;
            }
            Some("list") => {
                for item in mgr.download_items() {
                    println!(
                        "{}",
                        [item.id.as_str(), item.track_id.as_str(), item.path.as_str()].join("\t")
                    );
                }
            }
            Some("get") => {
                let id = match rest.get(1) {
                    Some(i) => i,
                    None => usage(),
                };
                match mgr.get_download(id) {
                    Some(item) => println!(
                        "{}",
                        [item.id.as_str(), item.track_id.as_str(), item.path.as_str()].join("\t")
                    ),
                    None => return fail(format!("no download {id:?}")),
                }
            }
            Some("count") => println!("{}", mgr.download_items().count()),
            _ => usage(),
        },
        "stats" => {
            println!("track: {}", mgr.track_items().count());
            println!("download: {}", mgr.download_items().count());
        }
        _ => usage(),
    }

    if dirty {
        if let Err(e) = mgr.save_to(&path) {
            return fail(format!("cannot save {}: {e}", path.display()));
        }
    }
    ExitCode::SUCCESS
}
