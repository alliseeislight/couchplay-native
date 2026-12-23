//! Steam profile, friends, playtime and achievements (official Web API).
use crate::store;
use serde_json::Value;
use std::collections::HashMap;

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

/// Name and avatar bytes of the signed-in account.
pub fn me() -> Option<(String, Vec<u8>)> {
    let p = summaries(&store::get("steam_id")?).into_iter().next()?;
    let mut avatar = Vec::new();
    if let Ok(r) = ureq::get(p["avatarfull"].as_str()?).call() {
        let _ = std::io::Read::read_to_end(&mut r.into_reader(), &mut avatar);
    }
    Some((p["personaname"].as_str()?.into(), avatar))
}

pub fn friends() -> Result<Vec<Friend>, String> {
    let id = store::get("steam_id").ok_or("Sign in with Steam first.")?;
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
    let Some(id) = store::get("steam_id") else { return HashMap::new() };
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
    let id = store::get("steam_id")?;
    let v = get(
        "ISteamUserStats/GetPlayerAchievements/v1",
        &[("steamid", &id), ("appid", appid), ("l", "english")],
    )?;
    let a = v["playerstats"]["achievements"].as_array()?;
    let done = |x: &Value| x["achieved"].as_u64() == Some(1);
    let name = |x: &Value| x["name"].as_str().or(x["apiname"].as_str()).unwrap_or("").to_string();
    let mut list: Vec<(String, bool)> = a.iter().map(|x| (name(x), done(x))).collect();
    list.sort_by_key(|x| !x.1);
    let count = list.iter().filter(|x| x.1).count();
    Some(Trophies {
        progress: format!("{}%", count * 100 / a.len().max(1)),
        latest: a
            .iter()
            .filter(|x| done(x))
            .max_by_key(|x| x["unlocktime"].as_u64())
            .map(name)
            .unwrap_or_else(|| "None yet".into()),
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
