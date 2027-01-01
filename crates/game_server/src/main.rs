use game_server::{Config, run};
use std::sync::{Arc, atomic::AtomicBool};

const HELP: &str = "Kampilan game server

  --name NAME         name in the server list
  --port N            UDP port (default 27100)
  --public HOST:PORT  address the players connect to
  --mode M            royale, invasion, tdm, ffa, capture or bomb (default royale)
  --map M             talipapa, daungan, kuta or baryo, for every mode except royale (default: changes every match)
  --bots N            fill with bots up to N players (0 = none)
  --skill 0..1        how good the bots are
  --squad N           players per squad in battle royale, 1 to 4 (default 1)
  --lobby N           seconds to wait before a match (default 30)
  --weather W         sunny, foggy, cloudy or rainy (default: changes every match)
  --rooms N           server with many rooms: players can create up to N rooms
  --max-players N     total connections with --rooms, up to 1024 (default 500)
  --master URL        e.g. https://master.example.com (without it: open/LAN server)

Env: KAMPILAN_OFFICIAL_KEY for official servers.";

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,renetcode=off")).init();
    let mut c = Config::default();
    let mut port = shared::DEFAULT_PORT;
    let mut public = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--help" || a == "-h" {
            println!("{HELP}");
            return;
        }
        let v = args.next().unwrap_or_else(|| fail(&a));
        match a.as_str() {
            "--name" => c.name = v,
            "--port" => port = v.parse().unwrap_or_else(|_| fail(&a)),
            "--public" => public = Some(v),
            "--bots" => c.fill = v.parse().unwrap_or_else(|_| fail(&a)),
            "--skill" => c.skill = v.parse().unwrap_or_else(|_| fail(&a)),
            "--squad" => c.squad = v.parse().unwrap_or_else(|_| fail(&a)),
            "--lobby" => c.lobby = v.parse().unwrap_or_else(|_| fail(&a)),
            "--mode" => {
                c.laro = match v.as_str() {
                    "royale" => shared::Laro::Royale,
                    "tdm" => shared::Laro::Tdm,
                    "ffa" => shared::Laro::Ffa,
                    "capture" => shared::Laro::Abc,
                    "bomb" => shared::Laro::Bomba,
                    "invasion" => shared::Laro::Salakay,
                    _ => fail(&a),
                }
            }
            "--map" => c.arena = ["talipapa", "daungan", "kuta", "baryo"].iter().position(|m| *m == v).unwrap_or_else(|| fail(&a)) as u8,
            "--weather" => {
                c.sky = Some(match v.as_str() {
                    "araw" | "sunny" => shared::net::Sky::Araw,
                    "hamog" | "foggy" => shared::net::Sky::Hamog,
                    "kulimlim" | "cloudy" => shared::net::Sky::Kulimlim,
                    "ulan" | "rainy" => shared::net::Sky::Ulan,
                    _ => fail(&a),
                })
            }
            "--rooms" => c.rooms = v.parse().unwrap_or_else(|_| fail(&a)),
            "--max-players" => c.max_players = v.parse().unwrap_or_else(|_| fail(&a)),
            "--master" => c.master = Some(v),
            _ => fail(&a),
        }
    }
    if !c.laro.royale() {
        let max = c.laro.max() as usize;
        (c.squad, c.seats, c.fill) = (1, max, c.fill.min(max));
    }
    c.bind.set_port(port);
    c.public = public.unwrap_or_else(|| format!("127.0.0.1:{port}"));
    c.official_key = std::env::var("KAMPILAN_OFFICIAL_KEY").ok();
    let name = c.name.clone();
    if let Err(e) = run(c, Arc::new(AtomicBool::new(false)), |a| log::info!("'{name}' listening on {a}")) {
        eprintln!("could not start the server: {e}");
        std::process::exit(1);
    }
}

fn fail(a: &str) -> ! {
    eprintln!("wrong or missing value for {a}\n\n{HELP}");
    std::process::exit(2)
}
