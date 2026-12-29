use game_server::{Config, run};
use std::sync::{Arc, atomic::AtomicBool};

const HELP: &str = "Kampilan game server

  --name NAME         pangalan sa server list
  --port N            UDP port (default 27100)
  --public HOST:PORT  address na kokontakin ng players
  --bots N            punuin ng bots hanggang N players (0 = wala)
  --skill 0..1        husay ng bots
  --squad N           ilan bawat squad, 1 hanggang 4 (default 1)
  --lobby N           segundo ng paghihintay bago lumipad (default 30)
  --weather W         araw, hamog, kulimlim o ulan (default: pabago-bago)
  --rooms N           server na maraming room: hanggang N na room ang magagawa ng mga player
  --max-players N     kabuuang koneksyon kapag may --rooms, hanggang 1024 (default 500)
  --master URL        hal. https://master.example.com (walang nito = open/LAN server)

Env: KAMPILAN_OFFICIAL_KEY para sa official servers.";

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
            "--weather" => {
                c.sky = Some(match v.as_str() {
                    "araw" => shared::net::Sky::Araw,
                    "hamog" => shared::net::Sky::Hamog,
                    "kulimlim" => shared::net::Sky::Kulimlim,
                    "ulan" => shared::net::Sky::Ulan,
                    _ => fail(&a),
                })
            }
            "--rooms" => c.rooms = v.parse().unwrap_or_else(|_| fail(&a)),
            "--max-players" => c.max_players = v.parse().unwrap_or_else(|_| fail(&a)),
            "--master" => c.master = Some(v),
            _ => fail(&a),
        }
    }
    c.bind.set_port(port);
    c.public = public.unwrap_or_else(|| format!("127.0.0.1:{port}"));
    c.official_key = std::env::var("KAMPILAN_OFFICIAL_KEY").ok();
    let name = c.name.clone();
    if let Err(e) = run(c, Arc::new(AtomicBool::new(false)), |a| log::info!("'{name}' nakikinig sa {a}")) {
        eprintln!("hindi masimulan ang server: {e}");
        std::process::exit(1);
    }
}

fn fail(a: &str) -> ! {
    eprintln!("mali o kulang ang {a}\n\n{HELP}");
    std::process::exit(2)
}
