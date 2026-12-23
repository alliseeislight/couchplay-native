use rusqlite::{params, Connection};
use std::{fs, path::PathBuf};

#[derive(Clone)]
pub struct Game {
    pub source: String,
    pub id: String,
    pub title: String,
    pub cover: String,
    pub hero: String,
    pub target: String,
    pub installed: bool,
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_default())
}

pub fn dir() -> PathBuf {
    let d = home().join(".local/share/couchplay");
    let _ = fs::create_dir_all(d.join("art"));
    d
}

fn db() -> rusqlite::Result<Connection> {
    let path = dir().join("library.db");
    let c = Connection::open(&path)?;
    // The database holds API keys, so only the owner may read it.
    let _ = fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600));
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS settings(key TEXT PRIMARY KEY, value TEXT);
         CREATE TABLE IF NOT EXISTS games(source TEXT, id TEXT, title TEXT, cover TEXT,
           hero TEXT, target TEXT, installed INTEGER, PRIMARY KEY(source, id));",
    )?;
    Ok(c)
}

pub fn get(key: &str) -> Option<String> {
    db().ok()?
        .query_row("SELECT value FROM settings WHERE key=?1", [key], |r| r.get(0))
        .ok()
}

pub fn set(key: &str, value: &str) -> Result<(), String> {
    db().and_then(|c| c.execute("REPLACE INTO settings VALUES(?1,?2)", [key, value]))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn save(games: &[Game]) -> Result<(), String> {
    let run = || -> rusqlite::Result<()> {
        let mut c = db()?;
        let tx = c.transaction()?;
        // Local games are rescanned each launch, so removed ones disappear.
        if games.iter().any(|g| g.source == "Linux" || g.source == "Non-Steam") {
            tx.execute("DELETE FROM games WHERE source IN ('Linux','Non-Steam')", [])?;
        }
        for g in games {
            tx.execute(
                "REPLACE INTO games VALUES(?1,?2,?3,?4,?5,?6,?7)",
                params![g.source, g.id, g.title, g.cover, g.hero, g.target, g.installed],
            )?;
        }
        tx.commit()
    };
    run().map_err(|e| e.to_string())
}

pub fn load() -> Vec<Game> {
    let run = || -> rusqlite::Result<Vec<Game>> {
        let c = db()?;
        let mut q = c.prepare(
            "SELECT source,id,title,cover,hero,target,installed FROM games
             ORDER BY installed DESC, title COLLATE NOCASE",
        )?;
        let rows = q.query_map([], |r| {
            Ok(Game {
                source: r.get(0)?,
                id: r.get(1)?,
                title: r.get(2)?,
                cover: r.get(3)?,
                hero: r.get(4)?,
                target: r.get(5)?,
                installed: r.get(6)?,
            })
        })?;
        rows.collect()
    };
    let mut games = run().unwrap_or_default();
    games.retain(|g| {
        !["Proton", "Steam Linux Runtime", "Legacy Steam Runtime", "Legacy Runtime", "Steamworks Common"]
            .iter()
            .any(|p| g.source == "Steam" && g.title.starts_with(p))
    });
    games
}
