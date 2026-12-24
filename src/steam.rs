use crate::store::{home, Game};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};
use std::{fs, path::PathBuf};

pub fn roots() -> Vec<PathBuf> {
    [".local/share/Steam", ".steam/steam", ".var/app/com.valvesoftware.Steam/.local/share/Steam"]
        .iter()
        .map(|p| home().join(p))
        .filter(|p| p.join("steamapps").is_dir())
        .collect()
}

/// Values of every `"key" "value"` line in a Valve VDF/ACF file.
fn values(text: &str, key: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.split('"').collect();
            (p.len() >= 4 && p[1].eq_ignore_ascii_case(key)).then(|| p[3].replace("\\\\", "\\"))
        })
        .collect()
}

pub fn game(appid: &str, title: &str, installed: bool) -> Game {
    let cdn = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{appid}");
    Game {
        source: "Steam".into(),
        id: appid.into(),
        title: title.into(),
        cover: format!("{cdn}/library_600x900.jpg"),
        hero: format!("{cdn}/library_hero.jpg"),
        target: format!("steam://rungameid/{appid}"),
        installed,
    }
}

pub fn installed() -> Vec<Game> {
    let mut libs = Vec::new();
    for root in roots() {
        libs.push(root.clone());
        if let Ok(t) = fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            libs.extend(values(&t, "path").into_iter().map(PathBuf::from));
        }
    }
    let mut out: Vec<Game> = Vec::new();
    for lib in libs {
        let Ok(entries) = fs::read_dir(lib.join("steamapps")) else { continue };
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.starts_with("appmanifest_") || !name.ends_with(".acf") {
                continue;
            }
            let Ok(t) = fs::read_to_string(e.path()) else { continue };
            let (Some(id), Some(title)) = (
                values(&t, "appid").into_iter().next(),
                values(&t, "name").into_iter().next(),
            ) else {
                continue;
            };
            let tool = ["Proton", "Steam Linux Runtime", "Steamworks Common"]
                .iter()
                .any(|p| title.starts_with(p));
            if !tool && !out.iter().any(|g| g.id == id) {
                out.push(game(&id, &title, true));
            }
        }
    }
    out
}

pub fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        let hex = (b[i] == b'%')
            .then(|| s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok()))
            .flatten();
        match hex {
            Some(v) => {
                out.push(v);
                i += 3;
            }
            None => {
                out.push(if b[i] == b'+' { b' ' } else { b[i] });
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Opens Steam's own login page and returns the verified SteamID64.
pub fn sign_in() -> Result<String, String> {
    let err = |e: std::io::Error| e.to_string();
    let listener = TcpListener::bind("127.0.0.1:0").map_err(err)?;
    listener.set_nonblocking(true).map_err(err)?;
    let port = listener.local_addr().map_err(err)?.port();
    let realm = format!("http://127.0.0.1:{port}");
    let select = "http://specs.openid.net/auth/2.0/identifier_select";
    let url = format!(
        "https://steamcommunity.com/openid/login?openid.ns={}&openid.mode=checkid_setup\
         &openid.return_to={}&openid.realm={}&openid.identity={}&openid.claimed_id={}",
        encode("http://specs.openid.net/auth/2.0"),
        encode(&format!("{realm}/steam")),
        encode(&realm),
        encode(select),
        encode(select),
    );
    crate::open(&url)?;

    let start = Instant::now();
    loop {
        if start.elapsed() > Duration::from_secs(180) {
            return Err("Steam sign-in timed out. Try again.".into());
        }
        let Ok((mut stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        };
        stream.set_nonblocking(false).map_err(err)?;
        stream.set_read_timeout(Some(Duration::from_secs(5))).map_err(err)?;
        let mut line = String::new();
        if BufReader::new(&stream).read_line(&mut line).is_err() {
            continue;
        }
        let Some(query) = line.split_whitespace().nth(1).and_then(|p| p.strip_prefix("/steam?"))
        else {
            continue;
        };
        let params: Vec<(String, String)> = query
            .split('&')
            .filter_map(|kv| kv.split_once('='))
            .map(|(k, v)| (decode(k), decode(v)))
            .collect();
        let _ = stream.write_all(
            b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\nDone. Return to CouchPlay.",
        );

        // Ask Steam to confirm the response really came from Steam.
        let form: Vec<(&str, &str)> = params
            .iter()
            .map(|(k, v)| {
                let v = if k == "openid.mode" { "check_authentication" } else { v.as_str() };
                (k.as_str(), v)
            })
            .collect();
        let reply = ureq::post("https://steamcommunity.com/openid/login")
            .send_form(&form)
            .map_err(|e| e.to_string())?
            .into_string()
            .map_err(err)?;
        let id = params
            .iter()
            .find(|(k, _)| k == "openid.claimed_id")
            .and_then(|(_, v)| v.strip_prefix("https://steamcommunity.com/openid/id/"));
        return match id {
            Some(id) if reply.contains("is_valid:true") => Ok(id.to_string()),
            _ => Err("Steam rejected the sign-in.".into()),
        };
    }
}

pub fn owned(key: &str, steamid: &str) -> Result<Vec<Game>, String> {
    let v: serde_json::Value = ureq::get("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/")
        .query("key", key)
        .query("steamid", steamid)
        .query("include_appinfo", "1")
        .query("include_played_free_games", "1")
        .call()
        // Never show the raw error: its URL contains the API key.
        .map_err(|_| "Steam refused the request. Check your API key and connection.".to_string())?
        .into_json()
        .map_err(|e| e.to_string())?;
    let list = v["response"]["games"]
        .as_array()
        .ok_or("Steam returned no games. Set Game details to Public in your privacy settings.")?;
    let local: Vec<String> = installed().into_iter().map(|g| g.id).collect();
    Ok(list
        .iter()
        .filter_map(|g| {
            let id = g["appid"].as_u64()?.to_string();
            Some(game(&id, g["name"].as_str()?, local.contains(&id)))
        })
        .collect())
}
