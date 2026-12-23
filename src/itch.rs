use crate::store::Game;

pub fn owned(key: &str) -> Result<Vec<Game>, String> {
    let mut out = Vec::new();
    for page in 1..200 {
        let v: serde_json::Value = ureq::get("https://api.itch.io/profile/owned-keys")
            .set("Authorization", key)
            .query("page", &page.to_string())
            .call()
            .map_err(|_| "itch.io refused the request. Check your API key and connection.".to_string())?
            .into_json()
            .map_err(|e| e.to_string())?;
        let Some(keys) = v["owned_keys"].as_array().filter(|a| !a.is_empty()) else { break };
        for k in keys {
            let g = &k["game"];
            let (Some(id), Some(title), Some(url)) =
                (g["id"].as_u64(), g["title"].as_str(), g["url"].as_str())
            else {
                continue;
            };
            let cover = g["cover_url"].as_str().unwrap_or("").to_string();
            out.push(Game {
                source: "itch.io".into(),
                id: id.to_string(),
                title: title.into(),
                hero: cover.clone(),
                cover,
                target: url.into(),
                installed: false,
            });
        }
    }
    Ok(out)
}
