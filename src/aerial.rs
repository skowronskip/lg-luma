//! Apple TV aerial videos for the screen saver. The list and localized place names are
//! bundled from OrangeJedi/Aerial (MIT); the 1080p H.264 videos stream from Apple and
//! belong to Apple. On webOS they play through the TV's media pipeline on an SDL-webOS
//! exported video window beneath Luma's transparent surface. Elsewhere there is no player
//! and the screen saver shows photos instead.
// Only the TV build plays videos; elsewhere just the place names are used.
#![cfg_attr(
    not(all(feature = "webos", target_os = "linux", target_arch = "arm")),
    allow(dead_code)
)]
use crate::i18n::Language;
use std::sync::OnceLock;

const LIST: &str = include_str!("../assets/screensaver/aerials.tsv");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeOfDay {
    Day,
    Twilight,
    Night,
}

#[derive(Debug)]
pub struct Aerial {
    pub time: TimeOfDay,
    pub url: &'static str,
    names: Vec<&'static str>,
}

struct Catalog {
    languages: Vec<&'static str>,
    aerials: Vec<Aerial>,
}

fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut languages = vec![];
        let mut aerials = vec![];
        for line in LIST.lines() {
            if let Some(header) = line.strip_prefix("# time\turl\t") {
                languages = header.split('\t').collect();
                continue;
            }
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let mut fields = line.split('\t');
            let time = match fields.next() {
                Some("night") => TimeOfDay::Night,
                Some("twilight") => TimeOfDay::Twilight,
                _ => TimeOfDay::Day,
            };
            let Some(url) = fields.next() else { continue };
            aerials.push(Aerial {
                time,
                url,
                names: fields.collect(),
            });
        }
        Catalog { languages, aerials }
    })
}

pub fn aerials() -> &'static [Aerial] {
    &catalog().aerials
}

/// The place shown in the corner, in the interface language when the list has it.
pub fn place(index: usize, language: Language) -> &'static str {
    let catalog = catalog();
    let Some(aerial) = catalog.aerials.get(index) else {
        return "";
    };
    let column = catalog
        .languages
        .iter()
        .position(|code| *code == language.code())
        .unwrap_or(0);
    aerial
        .names
        .get(column)
        .or_else(|| aerial.names.first())
        .copied()
        .unwrap_or("")
}

fn time_of_day(hour: u8) -> TimeOfDay {
    match hour {
        6..=7 | 17..=19 => TimeOfDay::Twilight,
        8..=16 => TimeOfDay::Day,
        _ => TimeOfDay::Night,
    }
}

/// A video for this hour (night, twilight or day, as on Apple TV), never the previous one.
/// `seed` spreads choices; any value is valid.
pub fn pick(hour: u8, previous: Option<usize>, seed: u64) -> usize {
    let wanted = time_of_day(hour);
    let all = aerials();
    let matching: Vec<usize> = (0..all.len())
        .filter(|index| all[*index].time == wanted && Some(*index) != previous)
        .collect();
    let pool: Vec<usize> = if matching.is_empty() {
        (0..all.len())
            .filter(|index| Some(*index) != previous)
            .collect()
    } else {
        matching
    };
    // A small mix so consecutive seeds do not walk the list in order.
    let mixed = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(17);
    pool.get((mixed % pool.len().max(1) as u64) as usize)
        .copied()
        .unwrap_or(0)
}

#[cfg(all(feature = "webos", target_os = "linux", target_arch = "arm"))]
pub mod player {
    use libc::{c_char, c_int};
    use serde_json::{Value, json};
    use std::{
        ffi::{CStr, CString},
        sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
        thread,
        time::{Duration, Instant},
    };

    #[repr(C)]
    struct Rect {
        x: c_int,
        y: c_int,
        w: c_int,
        h: c_int,
    }

    const EXPORTED_VIDEO: c_int = 0;

    unsafe extern "C" {
        fn SDL_webOSCreateExportedWindow(kind: c_int) -> *const c_char;
        fn SDL_webOSSetExportedWindow(id: *const c_char, src: *mut Rect, dst: *mut Rect) -> c_int;
        fn SDL_webOSDestroyExportedWindow(id: *const c_char);
        fn SDL_webOSGetPanelResolution(width: *mut c_int, height: *mut c_int) -> c_int;
    }

    #[derive(Debug)]
    pub enum Event {
        Playing(usize),
        Ended(usize),
        Failed(String),
    }

    enum Message {
        Play(usize, String),
        Media(Value),
    }

    /// One exported video window and a worker that drives the media pipeline. Create and
    /// drop it on the SDL thread; the worker makes the Luna calls.
    pub struct Player {
        window: CString,
        messages: Sender<Message>,
        pub events: Receiver<Event>,
    }

    impl Player {
        pub fn new() -> Result<Self, String> {
            // SAFETY: called on the SDL thread after the window exists; the returned string
            // is owned by SDL-webOS and copied before any other SDL call.
            let window = unsafe {
                let id = SDL_webOSCreateExportedWindow(EXPORTED_VIDEO);
                if id.is_null() {
                    return Err("SDL-webOS could not create a video window".into());
                }
                CStr::from_ptr(id).to_owned()
            };
            let (mut width, mut height) = (1920, 1080);
            // SAFETY: plain out-parameters; a failure keeps the 1080p defaults.
            unsafe { SDL_webOSGetPanelResolution(&mut width, &mut height) };
            let mut source = Rect {
                x: 0,
                y: 0,
                w: 1920,
                h: 1080,
            };
            let mut destination = Rect {
                x: 0,
                y: 0,
                w: width,
                h: height,
            };
            // SAFETY: the id and rectangles outlive the call.
            unsafe { SDL_webOSSetExportedWindow(window.as_ptr(), &mut source, &mut destination) };
            let (messages, inbox) = mpsc::channel();
            let (sender, events) = mpsc::channel();
            let id = window.to_string_lossy().into_owned();
            let media = messages.clone();
            thread::Builder::new()
                .name("luma-aerial".into())
                .spawn(move || worker(id, inbox, media, sender))
                .map_err(|error| error.to_string())?;
            eprintln!("Luma aerial: video window {}", window.to_string_lossy());
            Ok(Self {
                window,
                messages,
                events,
            })
        }

        pub fn play(&self, index: usize, url: &str) {
            let _ = self.messages.send(Message::Play(index, url.into()));
        }
    }

    impl Drop for Player {
        fn drop(&mut self) {
            // Dropping the sender ends the worker, which unloads the video.
            // SAFETY: the id came from SDL_webOSCreateExportedWindow on this thread.
            unsafe { SDL_webOSDestroyExportedWindow(self.window.as_ptr()) };
        }
    }

    struct Current {
        index: usize,
        media: String,
        _stream: Option<crate::luna::Subscription>,
        loaded: bool,
        since: Instant,
    }

    fn unload(current: Option<Current>) {
        if let Some(current) = current {
            let _ = crate::luna::call(
                "luna://com.webos.media/unload",
                &json!({"mediaId": current.media}),
            );
        }
    }

    fn worker(
        window: String,
        inbox: Receiver<Message>,
        media: Sender<Message>,
        events: Sender<Event>,
    ) {
        let mut current: Option<Current> = None;
        loop {
            let message = match inbox.recv_timeout(Duration::from_millis(500)) {
                Ok(message) => message,
                Err(RecvTimeoutError::Timeout) => {
                    if let Some(playing) = &current
                        && !playing.loaded
                        && playing.since.elapsed() > Duration::from_secs(25)
                    {
                        let _ = events.send(Event::Failed("The video did not load".into()));
                        unload(current.take());
                    }
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            };
            match message {
                Message::Play(index, url) => {
                    unload(current.take());
                    let payload = json!({
                        "uri": url,
                        "type": "media",
                        "payload": {"option": {
                            "appId": crate::platform::APP_ID,
                            "windowId": window,
                        }},
                    });
                    let reply = crate::luna::call("luna://com.webos.media/load", &payload);
                    eprintln!("Luma aerial: load {url}: {reply:?}");
                    let Some(id) = reply
                        .as_ref()
                        .ok()
                        .and_then(|value| value.get("mediaId"))
                        .and_then(Value::as_str)
                        .map(str::to_owned)
                    else {
                        let _ = events.send(Event::Failed(format!("Load failed: {reply:?}")));
                        continue;
                    };
                    let forward = media.clone();
                    let stream = crate::luna::subscribe_until_dropped(
                        "luna://com.webos.media/subscribe",
                        &json!({"mediaId": id}),
                        move |value| {
                            let _ = forward.send(Message::Media(value));
                        },
                    );
                    if let Err(error) = &stream {
                        eprintln!("Luma aerial: subscribe: {error}");
                    }
                    current = Some(Current {
                        index,
                        media: id,
                        _stream: stream.ok(),
                        loaded: false,
                        since: Instant::now(),
                    });
                }
                Message::Media(value) => {
                    let Some(playing) = current.as_mut() else {
                        continue;
                    };
                    if value.get("loadCompleted").is_some() && !playing.loaded {
                        playing.loaded = true;
                        let reply = crate::luna::call(
                            "luna://com.webos.media/play",
                            &json!({"mediaId": playing.media}),
                        );
                        eprintln!("Luma aerial: play: {reply:?}");
                        let _ = events.send(match reply {
                            Ok(_) => Event::Playing(playing.index),
                            Err(error) => Event::Failed(error),
                        });
                    } else if value.get("endOfStream").is_some() {
                        let _ = events.send(Event::Ended(playing.index));
                    } else if let Some(error) = value.get("error") {
                        eprintln!("Luma aerial: media error: {error}");
                        let _ = events.send(Event::Failed(error.to_string()));
                        unload(current.take());
                    }
                }
            }
        }
        unload(current.take());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bundled_list_has_localized_places_and_apple_urls() {
        let all = aerials();
        assert_eq!(all.len(), 114);
        for aerial in all {
            assert!(aerial.url.starts_with("https://sylvan.apple.com/"));
            assert!(aerial.url.ends_with(".mov"), "{}", aerial.url);
            assert_eq!(aerial.names.len(), Language::ALL.len());
        }
        for language in Language::ALL {
            for index in 0..all.len() {
                assert!(!place(index, language).is_empty());
            }
        }
        let china = (0..all.len())
            .find(|index| place(*index, Language::En) == "China")
            .unwrap();
        assert_eq!(place(china, Language::Pl), "Chiny");
        assert_eq!(place(999, Language::Pl), "");
    }

    #[test]
    fn picks_follow_the_time_of_day_and_never_repeat() {
        let all = aerials();
        for (hour, time) in [
            (12, TimeOfDay::Day),
            (23, TimeOfDay::Night),
            (3, TimeOfDay::Night),
            (18, TimeOfDay::Twilight),
        ] {
            for seed in 0..50 {
                let first = pick(hour, None, seed);
                assert_eq!(all[first].time, time, "{hour}:00");
                assert_ne!(pick(hour, Some(first), seed), first);
            }
        }
        let distinct: std::collections::BTreeSet<_> =
            (0..40).map(|seed| pick(12, None, seed)).collect();
        assert!(distinct.len() > 10);
    }
}
