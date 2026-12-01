//! An Apple TV-style Top Shelf: the content cards an app publishes to webOS
//! (`com.webos.applicationManager/getAllContents`, the source of LG's own Home rows), shown above
//! the dock while that app's card is focused. Selecting one launches the app with the card's
//! `contentTarget`, as LG's Home does.
//!
//! The worker reads the cards as root through Homebrew Channel and downloads thumbnails only
//! from each app's fixed image host, over HTTPS without redirects or proxies, into a small disk
//! cache. Decoding and cropping stay on the worker; the SDL thread only uploads the pixels.
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::Duration,
};

/// Apps whose cards appear on the shelf, with the only host their thumbnails may come from.
pub const APPS: [(&str, &str); 1] = [("youtube.leanback.v4", "i.ytimg.com")];
/// Read the cards again this often while Home is shown.
pub const REFRESH: Duration = Duration::from_secs(15 * 60);
/// After another app had the screen, read again if the last read is at least this old.
pub const REFRESH_ON_RETURN: Duration = Duration::from_secs(60);
const MAX_CARDS: usize = 20;
const MAX_TITLE: usize = 200;
const MAX_TARGET: usize = 2048;
const MAX_IMAGE_BYTES: u64 = 1 << 20;
/// Thumbnails are cropped to 16:9 and kept at most this wide.
const THUMBNAIL_WIDTH: u32 = 640;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub title: String,
    /// Passed to the app as `params.contentTarget`, e.g. `v=…` for YouTube.
    pub content_target: String,
    /// The validated thumbnail URL; empty when the card has none.
    pub image: String,
}

pub fn image_host(app: &str) -> Option<&'static str> {
    APPS.iter()
        .find(|(id, _)| *id == app)
        .map(|(_, host)| *host)
}

fn valid_text(text: &str, limit: usize) -> bool {
    !text.is_empty() && text.chars().count() <= limit && !text.chars().any(char::is_control)
}

/// An HTTPS URL on exactly `host`, without credentials or a port.
pub fn valid_image_url(url: &str, host: &str) -> bool {
    url.len() <= 2048
        && url.parse::<ureq::http::Uri>().is_ok_and(|uri| {
            uri.scheme_str() == Some("https")
                && uri.port().is_none()
                && uri
                    .authority()
                    .is_some_and(|authority| authority.as_str() == host)
        })
}

/// Cards from a `getAllContents` reply for the shelf apps, in the order the apps published them.
pub fn parse(reply: &Value) -> BTreeMap<String, Vec<Card>> {
    let mut shelves: BTreeMap<String, Vec<Card>> = BTreeMap::new();
    let groups = reply
        .get("allContents")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    for item in groups
        .iter()
        .filter_map(|group| group.get("contents").and_then(Value::as_array))
        .flatten()
    {
        if item.get("type").and_then(Value::as_str) != Some("content") {
            continue;
        }
        let click = item.get("onClick");
        let field = |value: Option<&Value>, name: &str| {
            value
                .and_then(|value| value.get(name))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_owned()
        };
        let app = field(click, "targetAppId");
        let Some(host) = image_host(&app) else {
            continue;
        };
        let title = field(Some(item), "titleText");
        let content_target = field(click, "contentId");
        if !valid_text(&title, MAX_TITLE) || !valid_text(&content_target, MAX_TARGET) {
            continue;
        }
        let image = field(item.get("image"), "url");
        let image = if valid_image_url(&image, host) {
            image
        } else {
            String::new()
        };
        let cards = shelves.entry(app).or_default();
        if cards.len() < MAX_CARDS
            && !cards
                .iter()
                .any(|card| card.content_target == content_target)
        {
            cards.push(Card {
                title,
                content_target,
                image,
            });
        }
    }
    shelves
}

/// Sample cards for desktop previews; they have no thumbnails and never touch the network.
pub fn demo() -> BTreeMap<String, Vec<Card>> {
    let cards = [
        "Aerial flight over the Faroe Islands in 4K",
        "Ten minutes of rain on a cabin roof",
        "Building a tiny house in the forest",
        "Northern lights timelapse",
        "Street food tour of Kraków",
        "Lo-fi beats to relax to",
    ]
    .iter()
    .enumerate()
    .map(|(index, title)| Card {
        title: (*title).to_owned(),
        content_target: format!("v=demo{index}"),
        image: String::new(),
    })
    .collect();
    BTreeMap::from([(APPS[0].0.to_owned(), cards)])
}

pub enum Reply {
    Cards(Result<BTreeMap<String, Vec<Card>>, String>),
    /// A thumbnail decoded from `path`, ready to upload under that path.
    Thumbnail {
        url: String,
        path: String,
        image: image::RgbaImage,
    },
}

pub struct Service {
    sender: Sender<()>,
    pub receiver: Receiver<Reply>,
}

impl Service {
    /// `cache` holds downloaded thumbnails; without it (desktop) the shelf shows sample cards.
    pub fn new(webos: bool, cache: Option<PathBuf>) -> Self {
        let (sender, requests) = mpsc::channel::<()>();
        let (replies, receiver) = mpsc::channel();
        let spawned = thread::Builder::new()
            .name("top-shelf".into())
            .spawn(move || {
                let agent = ureq::Agent::config_builder()
                    .timeout_global(Some(Duration::from_secs(8)))
                    .max_redirects(0)
                    .proxy(None)
                    .build()
                    .new_agent();
                while requests.recv().is_ok() {
                    // Coalesce refreshes queued while the previous one ran.
                    while requests.try_recv().is_ok() {}
                    let cards = if webos { read_tv() } else { Ok(demo()) };
                    let urls: BTreeSet<String> = cards
                        .iter()
                        .flat_map(BTreeMap::values)
                        .flatten()
                        .filter(|card| !card.image.is_empty())
                        .map(|card| card.image.clone())
                        .collect();
                    if replies.send(Reply::Cards(cards)).is_err() {
                        return;
                    }
                    let Some(cache) = &cache else { continue };
                    let mut kept = BTreeSet::new();
                    for url in urls {
                        match thumbnail(&agent, cache, &url) {
                            Ok((path, image)) => {
                                kept.insert(path.clone());
                                let reply = Reply::Thumbnail {
                                    url,
                                    path: path.to_string_lossy().into_owned(),
                                    image,
                                };
                                if replies.send(reply).is_err() {
                                    return;
                                }
                            }
                            Err(error) => eprintln!("Luma shelf: {error}"),
                        }
                    }
                    prune(cache, &kept);
                }
            });
        if let Err(error) = spawned {
            eprintln!("Luma shelf: {error}");
        }
        Self { sender, receiver }
    }

    pub fn refresh(&self) {
        let _ = self.sender.send(());
    }
}

fn read_tv() -> Result<BTreeMap<String, Vec<Card>>, String> {
    crate::platform::root_luna_call(
        "luna://com.webos.applicationManager/getAllContents",
        &serde_json::json!({}),
    )
    .map(|reply| parse(&reply))
}

/// A stable file name for a thumbnail URL (FNV-1a), without its image extension.
pub fn cache_name(url: &str) -> String {
    let hash = url.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

const EXTENSIONS: [&str; 3] = ["jpg", "webp", "png"];

fn thumbnail(
    agent: &ureq::Agent,
    cache: &Path,
    url: &str,
) -> Result<(PathBuf, image::RgbaImage), String> {
    let name = cache_name(url);
    if let Some(path) = EXTENSIONS
        .iter()
        .map(|extension| cache.join(format!("{name}.{extension}")))
        .find(|path| path.is_file())
        && let Ok(image) = image::open(&path)
    {
        return Ok((path, crop(image)));
    }
    let mut response = agent
        .get(url)
        .header("User-Agent", "LumaNative")
        .call()
        .map_err(|error| format!("{url}: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("{url}: HTTP {}", response.status()));
    }
    let mut bytes = vec![];
    response
        .body_mut()
        .as_reader()
        .take(MAX_IMAGE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("{url}: {error}"))?;
    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Err(format!("{url}: thumbnail over {MAX_IMAGE_BYTES} bytes"));
    }
    let format = image::guess_format(&bytes).map_err(|error| format!("{url}: {error}"))?;
    let extension = match format {
        image::ImageFormat::Jpeg => "jpg",
        image::ImageFormat::WebP => "webp",
        image::ImageFormat::Png => "png",
        _ => return Err(format!("{url}: unsupported thumbnail format")),
    };
    let image = crop(
        image::load_from_memory_with_format(&bytes, format)
            .map_err(|error| format!("{url}: {error}"))?,
    );
    // Cache the cropped pixels' source so a later run, or an evicted texture, finds them.
    std::fs::create_dir_all(cache).map_err(|error| error.to_string())?;
    let path = cache.join(format!("{name}.{extension}"));
    std::fs::write(&path, &bytes).map_err(|error| error.to_string())?;
    Ok((path, image))
}

/// Centre-crops to 16:9 (YouTube's 4:3 thumbnails carry letterbox bars) and limits the width.
pub fn crop(image: image::DynamicImage) -> image::RgbaImage {
    let (width, height) = (image.width(), image.height());
    let (crop_width, crop_height) = if width * 9 > height * 16 {
        (height * 16 / 9, height)
    } else {
        (width, width * 9 / 16)
    };
    let cropped = image.crop_imm(
        (width - crop_width) / 2,
        (height - crop_height) / 2,
        crop_width.max(1),
        crop_height.max(1),
    );
    if cropped.width() > THUMBNAIL_WIDTH {
        cropped
            .thumbnail(THUMBNAIL_WIDTH, THUMBNAIL_WIDTH * 9 / 16)
            .into_rgba8()
    } else {
        cropped.into_rgba8()
    }
}

/// Removes thumbnails no current card uses.
fn prune(cache: &Path, kept: &BTreeSet<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(cache) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !kept.contains(&path) && path.is_file() {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn card(app: &str, title: &str, target: &str, image: &str) -> Value {
        json!({
            "type": "content",
            "titleText": title,
            "image": {"url": image, "width": 480, "height": 270},
            "onClick": {"targetAppId": app, "contentId": target, "launchParam": ""}
        })
    }

    #[test]
    fn only_shelf_apps_valid_cards_and_their_image_host_are_kept() {
        let reply = json!({"returnValue": true, "allContents": [
            {"launchPointId": "youtube", "contents": [
                {"type": "title", "titleText": "", "onClick": {"targetAppId": "youtube.leanback.v4"}},
                card("youtube.leanback.v4", "Silksong launch trailer", "v=7hj4g173FhM&launch=launcher", "https://i.ytimg.com/vi/7hj4g173FhM/hqdefault.jpg"),
                card("youtube.leanback.v4", "Duplicate", "v=7hj4g173FhM&launch=launcher", "https://i.ytimg.com/a.jpg"),
                card("youtube.leanback.v4", "Elsewhere", "v=other", "https://evil.example/i.ytimg.com.jpg"),
                card("youtube.leanback.v4", "Plain HTTP", "v=http", "http://i.ytimg.com/a.jpg"),
                card("youtube.leanback.v4", "", "v=untitled", ""),
                card("youtube.leanback.v4", "Bad\ntarget", "v=x", ""),
            ]},
            {"launchPointId": "amazon", "contents": [
                card("amazon", "Reacher", "detail?gti=1", "https://m.media-amazon.com/a.jpg"),
            ]},
        ]});
        let shelves = parse(&reply);
        assert_eq!(shelves.keys().collect::<Vec<_>>(), ["youtube.leanback.v4"]);
        let cards = &shelves["youtube.leanback.v4"];
        let titles: Vec<_> = cards.iter().map(|card| card.title.as_str()).collect();
        assert_eq!(
            titles,
            ["Silksong launch trailer", "Elsewhere", "Plain HTTP"]
        );
        assert_eq!(cards[0].content_target, "v=7hj4g173FhM&launch=launcher");
        assert_eq!(
            cards[0].image,
            "https://i.ytimg.com/vi/7hj4g173FhM/hqdefault.jpg"
        );
        // A card keeps its launch target when its image is not from the app's host.
        assert_eq!(cards[1].image, "");
        assert_eq!(cards[2].image, "");
        assert!(parse(&json!({"returnValue": false})).is_empty());
    }

    #[test]
    fn image_urls_must_be_https_on_the_exact_host() {
        assert!(valid_image_url(
            "https://i.ytimg.com/vi/x/hq720.jpg",
            "i.ytimg.com"
        ));
        for url in [
            "https://i.ytimg.com:8443/x.jpg",
            "https://user@i.ytimg.com/x.jpg",
            "https://i.ytimg.com.example/x.jpg",
            "ftp://i.ytimg.com/x.jpg",
            "",
        ] {
            assert!(!valid_image_url(url, "i.ytimg.com"), "{url}");
        }
    }

    #[test]
    fn thumbnails_are_cropped_to_sixteen_by_nine_and_bounded() {
        let letterboxed = image::DynamicImage::new_rgba8(480, 360);
        let cropped = crop(letterboxed);
        assert_eq!((cropped.width(), cropped.height()), (480, 270));
        let large = crop(image::DynamicImage::new_rgba8(1280, 720));
        assert_eq!((large.width(), large.height()), (640, 360));
        let tall = crop(image::DynamicImage::new_rgba8(100, 400));
        assert_eq!((tall.width(), tall.height()), (100, 56));
        assert_eq!(cache_name("a"), cache_name("a"));
        assert_ne!(cache_name("a"), cache_name("b"));
    }

    #[test]
    fn desktop_cards_have_no_images() {
        let demo = demo();
        assert!(demo[APPS[0].0].iter().all(|card| card.image.is_empty()));
    }
}
