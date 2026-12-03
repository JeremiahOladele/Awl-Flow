//! Best-effort offline hints for already-resolved running-window identities.
//! Categories are presentation only, never a trust/security decision.
use crate::home_dock::Category;
use std::{collections::HashMap, sync::OnceLock};

fn database() -> &'static HashMap<(&'static str, &'static str), Category> {
    static DB: OnceLock<HashMap<(&'static str, &'static str), Category>> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = HashMap::new();
        for line in include_str!("app_categories.tsv")
            .lines()
            .filter(|s| !s.starts_with('#') && !s.is_empty())
        {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 3, "invalid curated category row");
            let c = match fields[0] {
                "media" => Category::Media,
                "music" => Category::Music,
                "games" => Category::Games,
                "social" => Category::Social,
                _ => panic!("invalid category"),
            };
            for key in fields[2].split('|') {
                assert!(
                    db.insert((fields[1], key), c).is_none(),
                    "duplicate category identity"
                );
            }
        }
        db
    })
}
pub fn classify(identity: Option<&str>) -> Category {
    let Some(identity) = identity else {
        return Category::Home;
    };
    let path = identity.replace('/', "\\").to_ascii_lowercase();
    if let Some(id) = path.strip_prefix("shell:appsfolder\\") {
        let package = id
            .split('!')
            .next()
            .unwrap_or(id)
            .split('_')
            .next()
            .unwrap_or(id);
        return database()
            .get(&("package", package))
            .copied()
            .unwrap_or(Category::Home);
    }
    let name = path.rsplit('\\').next().unwrap_or(&path);
    if let Some(category) = database().get(&("exe", name)) {
        return *category;
    }
    // Folder component boundaries avoid matching arbitrary substrings. Exact
    // recognized executables take precedence (e.g. a media tool inside a game).
    if name.ends_with(".exe")
        && [
            "\\steamapps\\common\\",
            "\\epic games\\",
            "\\gog games\\",
            "\\riot games\\",
        ]
        .iter()
        .any(|root| path.contains(root))
    {
        return Category::Games;
    }
    Category::Home
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identities_are_exact_case_insensitive_and_content_free() {
        for (id, c) in [
            (r"C:\Apps\VLC.EXE", Category::Media),
            (r"C:/Apps/Spotify.exe", Category::Music),
            (r"C:\Apps\Discord.exe", Category::Social),
            (
                r"D:\SteamLibrary\steamapps\common\New Game\Game.exe",
                Category::Games,
            ),
            (
                r"shell:AppsFolder\Microsoft.ZuneMusic_8wekyb3d8bbwe!App",
                Category::Music,
            ),
            (
                r"shell:AppsFolder\5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App",
                Category::Social,
            ),
        ] {
            assert_eq!(classify(Some(id)), c, "{id}");
        }
        for id in [
            None,
            Some(r"C:\Apps\chrome.exe"),
            Some(r"C:\Discord Files\editor.exe"),
            Some(r"C:\Apps\not-discord.exe"),
            Some(r"shell:AppsFolder\Other.Spotify_like!App"),
            Some(r"C:\Apps\javaw.exe"),
        ] {
            assert_eq!(classify(id), Category::Home);
        }
        assert!(database().len() > 150);
    }
}
