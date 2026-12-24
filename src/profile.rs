//! Steam profile, friends, playtime and achievements (official Web API).
use crate::{local, steam, store};
use serde_json::Value;
use std::{collections::HashMap, fs, io::Read};

fn get(path: &str, extra: &[(&str, &str)]) -> Option<Value> {
    let key = store::get("steam_key")?;
    let mut r = ureq::get(&format!("https://api.steampowered.com/{path}/"))
        .query("key", &key)
        .timeout(std::time::Duration::from_secs(15));
    for (k, v) in extra {
        r = r.query(k, v);
    }
    r.call().ok()?.into_json().ok()
}

pub struct Friend {
    pub id: String,
    pub name: String,
    pub status: String,
    online: bool,
}

fn summaries(ids: &str) -> Vec<Value> {
    get("ISteamUser/GetPlayerSummaries/v2", &[("steamids", ids)])
        .and_then(|v| v["response"]["players"].as_array().cloned())
        .unwrap_or_default()
}

const BASE: u64 = 76_561_197_960_265_728;

/// The account you signed in with, or the one the Steam app is logged into.
pub fn steam_id() -> Option<String> {
    store::get("steam_id").or_else(|| {
        let text = steam::roots().iter().find_map(|r| fs::read_to_string(r.join("config/loginusers.vdf")).ok())?;
        let mut found = None;
        local::pairs(&text, |stack, key, value| {
            if key.eq_ignore_ascii_case("MostRecent") && value == "1" {
                found = stack.last().cloned();
            } else if key == "PersonaName" && found.is_none() {
                found = stack.last().cloned();
            }
        });
        found
    })
}

fn download(url: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let r = ureq::get(url).timeout(std::time::Duration::from_secs(15)).call().ok()?;
    r.into_reader().read_to_end(&mut out).ok()?;
    Some(out)
}

fn tag(xml: &str, name: &str) -> Option<String> {
    let inner = xml.split_once(&format!("<{name}>"))?.1.split_once(&format!("</{name}>"))?.0;
    Some(inner.trim().trim_start_matches("<![CDATA[").trim_end_matches("]]>").to_string())
}

/// Name and avatar: Steam's local files first, then the public profile page.
pub fn me() -> Option<(String, Vec<u8>)> {
    let id = steam_id()?;
    let mut name = None;
    let mut avatar = Vec::new();
    for root in steam::roots() {
        if let Ok(text) = fs::read_to_string(root.join("config/loginusers.vdf")) {
            local::pairs(&text, |stack, key, value| {
                if key == "PersonaName" && stack.last() == Some(&id) {
                    name = Some(value.to_string());
                }
            });
        }
        if let Ok(b) = fs::read(root.join(format!("config/avatarcache/{id}.png"))) {
            avatar = b;
        }
    }
    if name.is_none() || avatar.is_empty() {
        if let Some(xml) = download(&format!("https://steamcommunity.com/profiles/{id}?xml=1"))
            .map(|b| String::from_utf8_lossy(&b).into_owned())
        {
            name = name.or_else(|| tag(&xml, "steamID"));
            if avatar.is_empty() {
                avatar = tag(&xml, "avatarFull").and_then(|u| download(&u)).unwrap_or_default();
            }
        }
    }
    Some((name?, avatar))
}

/// Without an API key: names from Steam's local files (no online status).
fn local_friends(me: &str) -> Vec<Friend> {
    let mut out: Vec<Friend> = Vec::new();
    for dir in local::steam_users() {
        let Ok(text) = fs::read_to_string(dir.join("localconfig.vdf")) else { continue };
        local::pairs(&text, |stack, key, value| {
            let n = stack.len();
            if key == "name" && n >= 2 && stack[n - 2] == "friends" {
                let Ok(account) = stack[n - 1].parse::<u64>() else { return };
                let id = (BASE + account).to_string();
                if id != me && !out.iter().any(|f| f.id == id) {
                    out.push(Friend { id, name: value.into(), status: "Open chat".into(), online: false });
                }
            }
        });
    }
    out.sort_by_key(|f| f.name.to_lowercase());
    out
}

pub fn friends() -> Result<Vec<Friend>, String> {
    let id = steam_id().ok_or("Sign in with Steam first.")?;
    if store::get("steam_key").is_none() {
        let list = local_friends(&id);
        return if list.is_empty() { Err("No friends found in Steam's local files.".into()) } else { Ok(list) };
    }
    let v = get("ISteamUser/GetFriendList/v1", &[("steamid", &id), ("relationship", "friend")])
        .ok_or("Couldn't load friends. Check your API key, and set Friends List to Public.")?;
    let ids: Vec<String> = v["friendslist"]["friends"]
        .as_array()
        .map(|a| a.iter().filter_map(|f| f["steamid"].as_str().map(String::from)).collect())
        .unwrap_or_default();
    let mut out: Vec<Friend> = ids
        .chunks(100)
        .flat_map(|c| summaries(&c.join(",")))
        .filter_map(|p| {
            let state = p["personastate"].as_u64().unwrap_or(0);
            let status = match (p["gameextrainfo"].as_str(), state) {
                (Some(game), _) => format!("Playing {game}"),
                (None, 0) => "Offline".into(),
                _ => "Online".into(),
            };
            Some(Friend {
                id: p["steamid"].as_str()?.into(),
                name: p["personaname"].as_str()?.into(),
                status,
                online: state > 0,
            })
        })
        .collect();
    out.sort_by_key(|f| (!f.online, f.name.to_lowercase()));
    Ok(out)
}

/// Minutes played per app id.
pub fn playtimes() -> HashMap<String, u64> {
    let Some(id) = steam_id() else { return HashMap::new() };
    let v = get(
        "IPlayerService/GetOwnedGames/v1",
        &[("steamid", &id), ("include_played_free_games", "1")],
    );
    v.and_then(|v| v["response"]["games"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|g| Some((g["appid"].as_u64()?.to_string(), g["playtime_forever"].as_u64()?)))
        .collect()
}

#[derive(Clone, Default)]
pub struct Trophies {
    pub progress: String,
    pub latest: String,
    /// (name, unlocked), unlocked ones first.
    pub list: Vec<(String, bool)>,
}

pub fn trophies(appid: &str) -> Option<Trophies> {
    let id = steam_id()?;
    // The public stats page works without a key if game details are public.
    let url = format!("https://steamcommunity.com/profiles/{id}/stats/{appid}/?xml=1&l=english");
    let xml = String::from_utf8_lossy(&download(&url)?).into_owned();
    let all: Vec<(String, bool, u64)> = xml
        .split("<achievement closed=\"")
        .skip(1)
        .filter_map(|a| {
            let time = tag(a, "unlockTimestamp").and_then(|t| t.parse().ok()).unwrap_or(0);
            Some((tag(a, "name")?, a.starts_with('1'), time))
        })
        .collect();
    if all.is_empty() {
        return None;
    }
    let count = all.iter().filter(|a| a.1).count();
    let latest = all.iter().filter(|a| a.1).max_by_key(|a| a.2).map(|a| a.0.clone());
    let mut list: Vec<(String, bool)> = all.iter().map(|a| (a.0.clone(), a.1)).collect();
    list.sort_by_key(|x| !x.1);
    Some(Trophies {
        progress: format!("{}%", count * 100 / list.len()),
        latest: latest.unwrap_or_else(|| "None yet".into()),
        list,
    })
}

/// Finds the Steam app with exactly this name, ignoring case and punctuation.
pub fn find_app(title: &str) -> Option<String> {
    let plain = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    let v: Value = ureq::get("https://store.steampowered.com/api/storesearch/")
        .query("term", title).query("l", "english").query("cc", "US")
        .timeout(std::time::Duration::from_secs(15))
        .call().ok()?.into_json().ok()?;
    v["items"].as_array()?.iter()
        .find(|i| i["name"].as_str().is_some_and(|n| plain(n) == plain(title)))
        .and_then(|i| i["id"].as_u64())
        .map(|i| i.to_string())
}

/// Release date and genre from the public store page.
pub fn store_info(appid: &str) -> Option<(String, String)> {
    let v: Value = ureq::get("https://store.steampowered.com/api/appdetails")
        .query("appids", appid).query("l", "english")
        .timeout(std::time::Duration::from_secs(15))
        .call().ok()?.into_json().ok()?;
    let d = &v[appid]["data"];
    Some((d["release_date"]["date"].as_str()?.into(), d["genres"][0]["description"].as_str().unwrap_or("Game").into()))
}
