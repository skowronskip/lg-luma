//! Curated artwork is an exact application-ID allowlist. Inventory titles and
//! partial ID matches must never replace another application's installed icon.
#[derive(Debug)]
pub struct Brand {
    pub key: &'static str,
    pub title: &'static str,
    pub ids: &'static [&'static str],
    pub category: &'static str,
}

impl Brand {
    /// Optical bounds, rather than a shared bounding box: heavy wordmarks need
    /// more breathing room than wide, fine-lettered logos such as YouTube.
    pub fn artwork_size(&self) -> (f32, f32) {
        match self.key {
            "netflix" => (0.76, 88.),
            "youtube" => (0.74, 88.),
            "apple-tv" => (0.43, 88.),
            "lg-store" => (0.36, 84.),
            "disney-plus" => (0.72, 105.6),
            "prime-video" => (0.72, 88.),
            "jellyfin" => (0.83, 88.),
            "arte" => (0.58, 88.),
            "zdf" => (0.50, 88.),
            "das-erste" => (0.70, 88.),
            "hulu" | "joyn" | "itvx" => (0.62, 48.),
            "nrk-tv" => (0.62, 56.),
            "tv2-play" => (0.56, 80.),
            "plex" => (0.62, 52.),
            "player" => (0.62, 52.),
            "polsat-box-go" => (0.66, 100.),
            "tvp-vod" => (0.46, 88.),
            "tvp-sport" => (0.72, 44.),
            "canal-plus" => (0.66, 52.),
            "xbox" => (0.46, 96.),
            "playstation" => (0.70, 48.),
            "retropie" => (0.70, 60.),
            "toya" => (0.56, 56.),
            "filmin" => (0.62, 46.),
            "hbo-max" | "bbc-iplayer" | "crunchyroll" | "twitch" | "dazn" | "paramount-plus"
            | "channel-4" | "wavve" => (0.70, 64.),
            "now-tv" => (0.70, 52.),
            "live-tv" | "browser" => (0.62, 68.),
            _ => (0.70, 56.),
        }
    }
}

const fn video(key: &'static str, title: &'static str, ids: &'static [&'static str]) -> Brand {
    Brand {
        key,
        title,
        ids,
        category: "Streaming",
    }
}
const fn music(key: &'static str, title: &'static str, ids: &'static [&'static str]) -> Brand {
    Brand {
        key,
        title,
        ids,
        category: "Music",
    }
}

pub const BRANDS: &[Brand] = &[
    video("live-tv", "Live TV", &["com.webos.app.livetv"]),
    Brand {
        key: "browser",
        title: "Web Browser",
        ids: &["com.webos.app.browser"],
        category: "Utilities",
    },
    Brand {
        key: "lg-store",
        title: "Apps",
        ids: &["com.webos.app.discovery"],
        category: "Utilities",
    },
    video("netflix", "Netflix", &["netflix"]),
    video("youtube", "YouTube", &["youtube.leanback.v4"]),
    video(
        "apple-tv",
        "Apple TV",
        &["com.apple.appletv", "com.apple.appletv.web"],
    ),
    video("disney-plus", "Disney+", &["com.disney.disneyplus-prod"]),
    video("prime-video", "Prime Video", &["amazon"]),
    video("jellyfin", "Jellyfin", &["org.jellyfin.webos"]),
    video("arte", "ARTE", &["com.arte.tv", "com.3827031.168353"]),
    video("zdf", "ZDF", &["de.zdf.app.zdfm3"]),
    video("das-erste", "ARD Mediathek", &["ard.mediathek"]),
    music(
        "spotify",
        "Spotify",
        &["spotify-beehive", "com.spotify.tv.webos"],
    ),
    video("plex", "Plex", &["cdp-30", "plex"]),
    video(
        "hbo-max",
        "HBO Max",
        &["com.wbd.stream", "com.hbo.hbomax", "hbo-go-2"],
    ),
    video(
        "paramount-plus",
        "Paramount+",
        &["com.pplus.webapp.prod-intl", "cbs"],
    ),
    video("peacock", "Peacock", &["com.peacocktv.peacock"]),
    video("hulu", "Hulu", &["hulu"]),
    video(
        "crunchyroll",
        "Crunchyroll",
        &["crunchyroll", "com.crunchyroll.webos"],
    ),
    video("twitch", "Twitch", &["tv.twitch.tv.starshot.lg", "twitch"]),
    video("dazn", "DAZN", &["dazn"]),
    video("rakuten-tv", "Rakuten TV", &["ui30"]),
    music(
        "apple-music",
        "Apple Music",
        &["com.apple.applemusic", "com.apple.music", "com.apple.ampl"],
    ),
    music(
        "amazon-music",
        "Amazon Music",
        &["com.theadelab.amclient-lg"],
    ),
    video(
        "bbc-iplayer",
        "BBC iPlayer",
        &["bbc.iplayer.3.0", "bbc.iplayer"],
    ),
    video("itvx", "ITVX", &["com.fvp.itv", "itvx"]),
    video(
        "channel-4",
        "Channel 4",
        &["com.fvp.ch4", "channel4", "all4.app"],
    ),
    video("now-tv", "NOW / Now TV", &["now.tv", "nowtv"]),
    video("rtl-plus", "RTL+", &["tvnow", "com.tvnow.webos"]),
    video("joyn", "Joyn", &["joyn"]),
    video("waipu-tv", "waipu.tv", &["tv.waipu.app.waipu-lg"]),
    video("zattoo", "Zattoo", &["zattoo", "com.zattoo.webapp"]),
    video(
        "skyshowtime",
        "SkyShowtime",
        &["com.skyshowtime.tv", "com.skyshowtime.skyshowtime"],
    ),
    video("coupang-play", "Coupang Play", &["coupangplay"]),
    video("tving", "TVING", &["cj.eandm"]),
    video("wavve", "Wavve", &["pooq"]),
    video("watcha", "Watcha Play", &["com.frograms.watchaplay.webos"]),
    video("movistar-plus", "Movistar+", &["telefonica"]),
    video("filmin", "Filmin", &["filmin"]),
    video("nrk-tv", "NRK TV", &["no.nrk.webos.smarttv"]),
    video("tv2-play", "TV 2 Play", &["tv2sumo"]),
    video("player", "Player", &["com.accedo.videa.tvn"]),
    video("polsat-box-go", "Polsat Box Go", &["ipla"]),
    video("tvp-vod", "TVP VOD", &["pl.tvp.vod.smarttv"]),
    video("tvp-sport", "TVP Sport", &["pl.tvp.sport.smarttv"]),
    video("canal-plus", "Canal+", &["canalplus"]),
];

/// Curated artwork for devices on HDMI inputs shown as app cards. These are
/// selected by the input's icon, never by an installed application's ID.
pub const INPUT_BRANDS: &[Brand] = &[
    input("xbox", "Xbox"),
    input("playstation", "PlayStation"),
    input("retropie", "RetroPie"),
    input("toya", "TOYA"),
];

const fn input(key: &'static str, title: &'static str) -> Brand {
    Brand {
        key,
        title,
        ids: &[],
        category: crate::model::INPUT_CARD_CATEGORY,
    }
}

/// Inputs without curated artwork use the generic input surface with their icon.
pub fn input_card_brand(icon: &str) -> &'static str {
    INPUT_BRANDS
        .iter()
        .find(|brand| brand.key == icon)
        .map_or("input", |brand| brand.key)
}

pub fn for_app(id: &str) -> Option<&'static Brand> {
    BRANDS.iter().find(|brand| brand.ids.contains(&id))
}

pub fn for_key(key: &str) -> Option<&'static Brand> {
    BRANDS
        .iter()
        .chain(INPUT_BRANDS)
        .find(|brand| brand.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_curated_id_is_unique_and_selects_its_brand_without_title_matching() {
        let mut ids = HashSet::new();
        for brand in BRANDS {
            assert!(!brand.ids.is_empty());
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(format!("assets/logos/{}.svg", brand.key))
                    .is_file(),
                "{} has no vector source",
                brand.key
            );
            for id in brand.ids {
                assert!(ids.insert(id), "Duplicate curated app ID: {id}");
                let app = crate::model::App::new(id, "A localized application title");
                assert_eq!(app.brand, brand.key);
                assert_eq!(app.category, brand.category);
                assert!(for_app(&format!("{id}.unrelated")).is_none());
            }
        }
    }

    #[test]
    fn now_tv_aliases_select_now_without_rebranding_other_sky_or_now_apps() {
        for id in ["now.tv", "nowtv"] {
            assert_eq!(for_app(id).unwrap().key, "now-tv");
        }
        for id in [
            "de.sky.skyonline",
            "com.skygo.app.de.q",
            "now.tv.news",
            "com.nowtv.hk",
        ] {
            assert!(for_app(id).is_none());
        }
    }

    #[test]
    fn input_brands_are_selected_by_input_icon_and_never_by_app_id() {
        for brand in INPUT_BRANDS {
            assert!(brand.ids.is_empty());
            assert!(
                crate::model::INPUT_ICONS
                    .iter()
                    .any(|(icon, _)| *icon == brand.key),
                "{} has no input icon",
                brand.key
            );
            assert_eq!(input_card_brand(brand.key), brand.key);
            assert!(for_app(brand.key).is_none());
            assert!(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(format!("assets/logos/{}.svg", brand.key))
                    .is_file()
            );
        }
        for (icon, _) in crate::model::INPUT_ICONS {
            if !INPUT_BRANDS.iter().any(|brand| brand.key == icon) {
                assert_eq!(input_card_brand(icon), "input");
            }
        }
    }

    #[test]
    fn desktop_demo_contains_every_bundled_logo_and_no_duplicate_apps() {
        let inventory = crate::model::demo_inventory();
        let ids: HashSet<_> = inventory.apps.iter().map(|app| &app.id).collect();
        assert_eq!(ids.len(), inventory.apps.len());
        for brand in BRANDS {
            assert!(
                inventory.apps.iter().any(|app| app.brand == brand.key),
                "The desktop demo is missing {}",
                brand.title
            );
        }
        for entry in
            std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/logos"))
                .unwrap()
        {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "svg") {
                assert!(
                    for_key(path.file_stem().unwrap().to_str().unwrap()).is_some(),
                    "Bundled logo has no demo card: {}",
                    path.display()
                );
            }
        }
    }
}
