use super::*;
use crate::{
    model::{SCREENSAVER_MINUTES, ScreensaverStyle},
    renderer::Draw,
    state::{Page, SCREENSAVER_STYLE_SETTING, SCREENSAVER_TIME_SETTING, Screensaver, Subpage},
};
use std::time::{Duration, Instant};

fn idle(state: &mut State, minutes: u64) -> Instant {
    let now = Instant::now();
    state.last_activity = now - Duration::from_secs(minutes * 60);
    now
}

#[test]
fn general_settings_choose_the_idle_time_and_style() {
    let mut state = ready();
    state.open(2);
    state.focus = Target::Setting(SCREENSAVER_TIME_SETTING);
    state.activate();
    assert_eq!(state.subpage, Some(Subpage::ScreensaverTime));
    assert_eq!(state.focus, Target::Choice(0));
    state.focus = Target::Choice(2);
    assert_eq!(state.activate(), [Effect::Save]);
    assert_eq!(
        state.preferences.screensaver_minutes,
        SCREENSAVER_MINUTES[2]
    );
    assert_eq!(state.focus, Target::Setting(SCREENSAVER_TIME_SETTING));

    state.focus = Target::Setting(SCREENSAVER_STYLE_SETTING);
    state.activate();
    assert_eq!(state.subpage, Some(Subpage::ScreensaverStyle));
    assert_eq!(state.focus, Target::Choice(0));
    state.focus = Target::Choice(2);
    assert_eq!(state.activate(), [Effect::Save]);
    assert_eq!(state.preferences.screensaver_style, ScreensaverStyle::Clock);

    let saved = serde_json::to_value(&state.preferences).unwrap();
    assert_eq!(saved["screensaver_style"], "clock");
    let mut loaded: Preferences = serde_json::from_value(serde_json::json!({
        "screensaver_minutes": 7, "screensaver_style": "photos"
    }))
    .unwrap();
    loaded.sanitize();
    assert_eq!(loaded.screensaver_minutes, 0);
    assert_eq!(loaded.screensaver_style, ScreensaverStyle::Photos);
}

#[test]
fn the_screen_saver_waits_for_an_idle_resting_home() {
    let mut state = ready();
    let now = idle(&mut state, 60);
    // Off by default.
    assert!(!state.screensaver_due(now));
    state.preferences.screensaver_minutes = 10;
    let now = idle(&mut state, 9);
    assert!(!state.screensaver_due(now));
    let now = idle(&mut state, 10);
    assert!(state.screensaver_due(now));

    state.page = Page::Apps;
    assert!(!state.screensaver_due(now));
    state.page = Page::Home;
    state.overlay = Some(crate::state::Overlay::Inputs);
    assert!(!state.screensaver_due(now));
    state.overlay = None;

    state.start_screensaver(now);
    assert!(!state.screensaver_due(now));
    // Activity restarts the idle clock.
    assert!(state.stop_screensaver(now));
    assert!(!state.stop_screensaver(now));
    assert!(!state.screensaver_due(now));

    // A diagnostic override works even while the setting is off.
    state.preferences.screensaver_minutes = 0;
    state.screensaver_after = Some(Duration::from_secs(1));
    assert!(state.screensaver_due(now + Duration::from_secs(1)));
}

fn image_paths(state: &State) -> Vec<String> {
    scene(state)
        .draw
        .into_iter()
        .filter_map(|draw| match draw {
            Draw::Image(path, ..) | Draw::TintedImage(path, ..) => Some(path),
            _ => None,
        })
        .collect()
}

fn has_text(state: &State, expected: &str) -> bool {
    scene(state)
        .draw
        .iter()
        .any(|draw| matches!(draw, Draw::Text(text, ..) if text == expected))
}

#[test]
fn each_style_draws_only_the_screen_saver() {
    let mut state = ready();
    state.preferences.language = crate::i18n::Language::Pl;
    let now = Instant::now();
    state.start_screensaver(now);

    // Aerials without a playing video (any desktop) show the backgrounds.
    state.preferences.screensaver_style = ScreensaverStyle::Aerial;
    let saver = state.screensaver.clone().unwrap();
    assert_eq!(saver.style(&state.preferences), ScreensaverStyle::Photos);
    assert!(
        image_paths(&state)
            .iter()
            .any(|path| path.contains("wallpapers/"))
    );
    assert!(
        !scene(&state)
            .draw
            .iter()
            .any(|draw| matches!(draw, Draw::Glass(..)))
    );
    assert!(scene(&state).controls.is_empty());

    // A playing aerial leaves the surface transparent and names the shot, then what it shows.
    let iceland = (0..crate::aerial::aerials().len())
        .find(|index| {
            crate::aerial::caption(*index, crate::i18n::Language::Pl)
                .is_some_and(|caption| caption.name == "Ośnieżone szczyty na Islandii")
        })
        .unwrap();
    let played = Instant::now() - Duration::from_secs(160);
    state.screensaver = Some(saver.clone());
    state.dirty = false;
    state.aerial_playing(iceland, played);
    assert!(state.dirty);
    assert_eq!(state.screensaver.as_ref().unwrap().point, Some(0));
    assert!(image_paths(&state).is_empty());
    assert!(has_text(&state, "Ośnieżone szczyty na Islandii"));
    // 160 s in, the second point of interest is on screen; the tick notices the change.
    assert!(has_text(
        &state,
        "Zbliżając się do lodowca Mýrdalsjökull na Islandii"
    ));
    state.dirty = false;
    state.aerial_caption_tick(Instant::now());
    assert!(state.dirty);
    assert_eq!(state.screensaver.as_ref().unwrap().point, Some(1));
    state.dirty = false;
    state.aerial_caption_tick(Instant::now());
    assert!(!state.dirty);

    // A failed video falls back to photos.
    state.screensaver = Some(Screensaver {
        aerial: None,
        fallback: true,
        ..saver.clone()
    });
    assert!(
        image_paths(&state)
            .iter()
            .any(|path| path.contains("wallpapers/"))
    );

    state.preferences.screensaver_style = ScreensaverStyle::Clock;
    assert!(image_paths(&state).is_empty());
    assert!(
        scene(&state).draw.iter().any(
            |draw| matches!(draw, Draw::Shape(rect, ..) if rect.w == 1920. && rect.h == 1080.)
        )
    );
}
