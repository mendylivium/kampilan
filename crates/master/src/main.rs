//! Master server: accounts, listahan ng game servers, join tokens at resulta ng laban.
//! Ito lang ang may access sa PostgreSQL. HTTPS ang dapat na nasa harap nito (Caddy o nginx).
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use rand::RngCore;
use renet_netcode::ConnectToken;
use sha2::{Digest, Sha256};
use shared::net::api;
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct App {
    db: PgPool,
    official_key: Option<String>,
    /// Pampabagal ng panghuhula ng password: (bilang, simula ng minuto)
    tries: Mutex<HashMap<IpAddr, (u32, Instant)>>,
    trust_proxy: bool,
}
type St = State<Arc<App>>;

struct Err(StatusCode, String);
impl IntoResponse for Err {
    fn into_response(self) -> Response {
        (self.0, Json(api::ApiError { error: self.1 })).into_response()
    }
}
impl From<sqlx::Error> for Err {
    fn from(e: sqlx::Error) -> Self {
        log::error!("db: {e}");
        Err(StatusCode::INTERNAL_SERVER_ERROR, "May problema sa server. Subukan ulit mamaya.".into())
    }
}
type Res<T> = Result<Json<T>, Err>;
fn bad<T>(s: &str) -> Result<T, Err> {
    Result::Err(Err(StatusCode::BAD_REQUEST, s.into()))
}

fn rank(exp: i64) -> &'static str {
    match exp {
        ..500 => "Recruit",
        500..2_000 => "Private",
        2_000..6_000 => "Corporal",
        6_000..15_000 => "Sergeant",
        15_000..40_000 => "Lieutenant",
        40_000..100_000 => "Captain",
        100_000..250_000 => "Major",
        _ => "Colonel",
    }
}
fn token_hash(t: &str) -> Vec<u8> {
    Sha256::digest(t.as_bytes()).to_vec()
}
fn same(a: &str, b: &str) -> bool {
    Sha256::digest(a) == Sha256::digest(b)
}

impl App {
    fn throttle(&self, ip: SocketAddr, h: &HeaderMap) -> Result<(), Err> {
        let ip = if self.trust_proxy {
            h.get("x-forwarded-for").and_then(|v| v.to_str().ok()).and_then(|v| v.rsplit(',').next()).and_then(|v| v.trim().parse().ok()).unwrap_or(ip.ip())
        } else {
            ip.ip()
        };
        let mut m = self.tries.lock().unwrap();
        let now = Instant::now();
        m.retain(|_, v| now - v.1 < Duration::from_secs(60));
        let e = m.entry(ip).or_insert((0, now));
        e.0 += 1;
        if e.0 > 10 {
            return Result::Err(Err(StatusCode::TOO_MANY_REQUESTS, "Sobrang daming subok. Maghintay ng isang minuto.".into()));
        }
        Ok(())
    }
    async fn session(&self, id: i64, username: String, exp: i64) -> Res<api::Session> {
        let mut raw = [0u8; 32];
        rand::rng().fill_bytes(&mut raw);
        let token = api::to_hex(&raw);
        sqlx::query("DELETE FROM sessions WHERE expires_at < now()").execute(&self.db).await?;
        sqlx::query("INSERT INTO sessions VALUES ($1, $2, now() + interval '30 days')").bind(token_hash(&token)).bind(id).execute(&self.db).await?;
        Ok(Json(api::Session { token, username, exp, rank: rank(exp).into() }))
    }
    async fn account(&self, h: &HeaderMap) -> Result<(i64, String), Err> {
        let t = h.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or("");
        let row = sqlx::query("SELECT a.id, a.username FROM sessions s JOIN accounts a ON a.id = s.account_id WHERE s.token_hash = $1 AND s.expires_at > now()")
            .bind(token_hash(t))
            .fetch_optional(&self.db)
            .await?;
        match row {
            Some(r) => Ok((r.get(0), r.get(1))),
            None => Result::Err(Err(StatusCode::UNAUTHORIZED, "Mag-login ulit.".into())),
        }
    }
    fn is_official(&self, h: &HeaderMap) -> bool {
        match (&self.official_key, h.get("x-official-key").and_then(|v| v.to_str().ok())) {
            (Some(k), Some(v)) => same(k, v),
            _ => false,
        }
    }
}

async fn register(State(a): St, ConnectInfo(ip): ConnectInfo<SocketAddr>, h: HeaderMap, Json(c): Json<api::Credentials>) -> Res<api::Session> {
    a.throttle(ip, &h)?;
    let name = c.username.trim().to_string();
    if !(3..=16).contains(&name.len()) || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return bad("Username: 3-16 na letra, numero o underscore.");
    }
    if !(8..=128).contains(&c.password.len()) {
        return bad("Password: hindi bababa sa 8 characters.");
    }
    // sinasadyang mabigat ang argon2, kaya hiwalay na thread
    let hash = tokio::task::spawn_blocking(move || {
        let mut s = [0u8; 16];
        rand::rng().fill_bytes(&mut s);
        let salt = SaltString::encode_b64(&s).unwrap();
        argon2::Argon2::default().hash_password(c.password.as_bytes(), &salt).unwrap().to_string()
    })
    .await
    .unwrap();
    let r = sqlx::query("INSERT INTO accounts (username, pass_hash) VALUES ($1, $2) ON CONFLICT DO NOTHING RETURNING id").bind(&name).bind(hash).fetch_optional(&a.db).await?;
    match r {
        Some(r) => a.session(r.get(0), name, 0).await,
        None => bad("May gumagamit na ng username na iyan."),
    }
}

async fn login(State(a): St, ConnectInfo(ip): ConnectInfo<SocketAddr>, h: HeaderMap, Json(c): Json<api::Credentials>) -> Res<api::Session> {
    a.throttle(ip, &h)?;
    let r = sqlx::query("SELECT id, username, pass_hash, exp FROM accounts WHERE lower(username) = lower($1)").bind(c.username.trim()).fetch_optional(&a.db).await?;
    let ok = match &r {
        Some(r) => {
            let hash: String = r.get(2);
            tokio::task::spawn_blocking(move || PasswordHash::new(&hash).is_ok_and(|h| argon2::Argon2::default().verify_password(c.password.as_bytes(), &h).is_ok())).await.unwrap()
        }
        None => false,
    };
    match r.filter(|_| ok) {
        Some(r) => a.session(r.get(0), r.get(1), r.get(3)).await,
        None => Result::Err(Err(StatusCode::UNAUTHORIZED, "Mali ang username o password.".into())),
    }
}

async fn heartbeat(State(a): St, h: HeaderMap, Json(b): Json<api::Heartbeat>) -> Res<()> {
    let key = api::from_hex(&b.key).filter(|k| k.len() == 32);
    let Some(key) = key else { return bad("key") };
    if b.name.len() > 48 || b.address.len() > 80 || !b.address.contains(':') {
        return bad("name/address");
    }
    let official = a.is_official(&h);
    // hindi puwedeng agawin ng community server ang address ng buhay na server na iba ang key
    let n = sqlx::query(
        "INSERT INTO servers (address, name, netcode_key, official, players, bots, max_players) VALUES ($1,$2,$3,$4,$5,$6,$7)
         ON CONFLICT (address) DO UPDATE SET name=$2, netcode_key=$3, official=$4, players=$5, bots=$6, max_players=$7, seen_at=now()
         WHERE servers.netcode_key = $3 OR $4 OR (servers.seen_at < now() - interval '20 seconds' AND NOT servers.official)",
    )
    .bind(&b.address).bind(&b.name).bind(key).bind(official).bind(b.players).bind(b.bots).bind(b.max_players)
    .execute(&a.db)
    .await?
    .rows_affected();
    if n == 0 { bad("Gamit na ng ibang server ang address na iyan.") } else { Ok(Json(())) }
}

async fn servers(State(a): St) -> Res<Vec<api::ServerRow>> {
    let rows = sqlx::query("SELECT id, name, address, players, bots, max_players, official FROM servers WHERE seen_at > now() - interval '20 seconds' ORDER BY official DESC, players DESC, name LIMIT 100").fetch_all(&a.db).await?;
    Ok(Json(rows.iter().map(|r| api::ServerRow { id: r.get(0), name: r.get(1), address: r.get(2), players: r.get(3), bots: r.get(4), max_players: r.get(5), official: r.get(6) }).collect()))
}

async fn join(State(a): St, h: HeaderMap, Path(id): Path<i64>) -> Res<api::JoinTicket> {
    let (account, name) = a.account(&h).await?;
    let r = sqlx::query("SELECT address, netcode_key FROM servers WHERE id = $1 AND seen_at > now() - interval '20 seconds'").bind(id).fetch_optional(&a.db).await?;
    let Some(r) = r else { return bad("Offline na ang server na iyan.") };
    let (address, key): (String, Vec<u8>) = (r.get(0), r.get(1));
    let addr = tokio::task::spawn_blocking(move || address.to_socket_addrs().ok().and_then(|a| { let v: Vec<_> = a.collect(); v.iter().find(|a| a.is_ipv4()).or(v.first()).copied() })).await.unwrap();
    let Some(addr) = addr else { return bad("Hindi mahanap ang address ng server.") };
    let mut data = [0u8; 256];
    data[..8].copy_from_slice(&account.to_le_bytes());
    data[8] = name.len() as u8;
    data[9..9 + name.len()].copy_from_slice(name.as_bytes());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let t = ConnectToken::generate(now, shared::PROTOCOL_ID, 60, account as u64, 10, vec![addr], Some(&data), &key.try_into().unwrap())
        .map_err(|e| Err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    let mut out = vec![];
    t.write(&mut out).map_err(|e| Err(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    Ok(Json(api::JoinTicket { token: api::to_hex(&out) }))
}

/// Official servers lang ang nakapagbibigay ng EXP; kayang mandaya ng community host.
async fn result(State(a): St, h: HeaderMap, Json(m): Json<api::MatchResult>) -> Res<()> {
    if !a.is_official(&h) {
        return Ok(Json(()));
    }
    let mut tx = a.db.begin().await?;
    sqlx::query("INSERT INTO matches (address, results) VALUES ($1, $2)").bind(&m.address).bind(serde_json::to_value(&m.players).unwrap()).execute(&mut *tx).await?;
    for p in &m.players {
        let exp = p.kills as i64 * 10 + if p.won { 100 } else { 40 };
        sqlx::query("UPDATE accounts SET exp = exp + $2, kills = kills + $3, deaths = deaths + $4, wins = wins + $5, matches = matches + 1 WHERE id = $1")
            .bind(p.account_id).bind(exp).bind(p.kills as i64).bind(p.deaths as i64).bind(p.won as i64)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Json(()))
}

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,sqlx=warn")).init();
    let url = std::env::var("DATABASE_URL").expect("kailangan ang DATABASE_URL, hal. postgres://user:pass@localhost/kampilan");
    let bind = std::env::var("BIND").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let db = sqlx::postgres::PgPoolOptions::new().max_connections(16).connect(&url).await.expect("hindi makakonekta sa PostgreSQL");
    sqlx::migrate!().run(&db).await.expect("migrations");
    let app = Arc::new(App {
        db,
        official_key: std::env::var("KAMPILAN_OFFICIAL_KEY").ok().filter(|k| !k.is_empty()),
        tries: Mutex::default(),
        trust_proxy: std::env::var("TRUST_PROXY").is_ok_and(|v| v == "1"),
    });
    let r = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/v1/auth/register", post(register))
        .route("/v1/auth/login", post(login))
        .route("/v1/servers", get(servers))
        .route("/v1/servers/heartbeat", post(heartbeat))
        .route("/v1/servers/{id}/join", post(join))
        .route("/v1/matches", post(result))
        .with_state(app);
    let l = tokio::net::TcpListener::bind(&bind).await.expect("bind");
    log::info!("master nakikinig sa {bind}");
    axum::serve(l, r.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap();
}
