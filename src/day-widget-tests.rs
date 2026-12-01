use super::*;
use crate::{
    i18n::Language,
    model::{HomeWidget, WidgetPosition},
    renderer::Draw,
    state::{Overlay, WIDGETS_SECTION},
};

fn scene_at(state: &State, now: time::OffsetDateTime) -> view::Scene {
    let assets = view::Assets {
        root: PathBuf::new(),
        version: "test".into(),
        metrics: BTreeMap::new(),
        artwork: crate::app_artwork::Service::new(false),
    };
    view::scene(state, &assets, now)
}

fn texts(scene: &view::Scene) -> Vec<String> {
    scene
        .draw
        .iter()
        .filter_map(|draw| match draw {
            Draw::Text(label, ..) => Some(label.clone()),
            _ => None,
        })
        .collect()
}

fn has_icon(scene: &view::Scene, name: &str) -> bool {
    scene.draw.iter().any(|draw| {
        matches!(draw, Draw::TintedImage(path, ..) if path.ends_with(&format!("ui-icons/{name}.lvec")))
    })
}

fn warsaw() -> crate::weather::Location {
    crate::weather::Location {
        name: "Warszawa".into(),
        region: String::new(),
        country: "Polska".into(),
        latitude: 52.2297,
        longitude: 21.0122,
    }
}

/// 6 December 2026 (Mikołajki), 18:30 in Warsaw.
fn st_nicholas_evening() -> time::OffsetDateTime {
    time::Date::from_calendar_date(2026, time::Month::December, 6)
        .unwrap()
        .with_hms(18, 30, 0)
        .unwrap()
        .assume_offset(time::UtcOffset::from_hms(1, 0, 0).unwrap())
}

fn day_state(language: Language, location: Option<crate::weather::Location>) -> State {
    let mut preferences = Preferences {
        language,
        weather_location: location,
        ..Preferences::default()
    };
    preferences.set_widget_present(HomeWidget::Day, true);
    let mut state = State::new(preferences);
    state.set_inventory(demo_inventory(), None);
    state
}

#[test]
fn day_widget_is_added_once_from_the_catalog_and_has_nothing_to_configure() {
    let mut state = ready();
    assert!(!state.preferences.has_widget(HomeWidget::Day));
    state.open(2);
    state.section = WIDGETS_SECTION;
    assert_eq!(
        state.preferences.available_widget(HomeWidget::Day),
        Some(HomeWidget::Day)
    );
    state.focus = Target::WidgetAdd;
    state.activate();
    assert!(
        controls(&state)
            .iter()
            .any(|control| control.target == Target::AddWidget(HomeWidget::Day))
    );
    state.pointer_focus(Target::AddWidget(HomeWidget::Day));
    assert!(state.activate().is_empty());
    assert_eq!(state.activate(), [Effect::Save]);
    assert!(state.preferences.has_widget(HomeWidget::Day));
    assert_eq!(state.preferences.widget_span(HomeWidget::Day), (2, 2));
    // A single instance: the catalog no longer offers it.
    assert_eq!(state.preferences.available_widget(HomeWidget::Day), None);

    let cell = state.preferences.widget_position(HomeWidget::Day).cell();
    state.overlay = Some(Overlay::WidgetOptions { cell });
    let targets: Vec<_> = controls(&state).into_iter().map(|c| c.target).collect();
    assert!(targets.contains(&Target::MoveWidget(HomeWidget::Day)));
    assert!(targets.contains(&Target::RemoveWidget(HomeWidget::Day)));
    assert!(!targets.contains(&Target::ConfigureWidget(HomeWidget::Day)));
    // Even if reached some other way, Configure is a harmless no-op.
    state.focus = Target::ConfigureWidget(HomeWidget::Day);
    assert!(state.activate().is_empty());
    assert_eq!(state.subpage, None);
}

#[test]
fn polish_day_widget_shows_name_days_holidays_sun_and_moon() {
    let state = day_state(Language::Pl, Some(warsaw()));
    let scene = scene_at(&state, st_nicholas_evening());
    let texts = texts(&scene);
    for expected in ["IMIENINY", "Mikołaja, Emiliana", "Mikołajki", "7 h 55 min"] {
        assert!(
            texts.iter().any(|text| text == expected),
            "{expected}: {texts:?}"
        );
    }
    assert!(
        texts.iter().any(|text| text.starts_with("7:29")),
        "{texts:?}"
    );
    assert!(
        texts.iter().any(|text| text.starts_with("3:24")),
        "{texts:?}"
    );
    assert!(texts.iter().any(|text| text == "Sierp ubywający"));
    for icon in ["sunrise", "sunset", "moon-waning-crescent"] {
        assert!(has_icon(&scene, icon), "{icon}");
    }
}

#[test]
fn other_languages_omit_polish_calendar_and_a_missing_city_asks_for_one() {
    let state = day_state(Language::En, None);
    let scene = scene_at(&state, st_nicholas_evening());
    let texts = texts(&scene);
    assert!(!texts.iter().any(|text| text == "NAME DAYS"));
    assert!(!texts.iter().any(|text| text.contains("Mikołaj")));
    assert!(
        texts
            .iter()
            .any(|text| text == Language::En.t("daySunHint"))
    );
    assert!(!has_icon(&scene, "sunrise"));
    assert!(texts.iter().any(|text| text == "Waning crescent"));
    assert!(has_icon(&scene, "moon-waning-crescent"));
}

#[test]
fn day_widget_preferences_round_trip_and_invalid_positions_reset() {
    let mut preferences = Preferences::default();
    assert!(!preferences.has_widget(HomeWidget::Day));
    assert_eq!(
        preferences.widget_position(HomeWidget::Day),
        WidgetPosition::from_cell(8).unwrap()
    );
    preferences.set_widget_present(HomeWidget::Day, true);
    let saved = serde_json::to_string(&preferences).unwrap();
    let loaded: Preferences = serde_json::from_str(&saved).unwrap();
    assert!(loaded.has_widget(HomeWidget::Day));

    let mut loaded: Preferences = serde_json::from_value(serde_json::json!({
        "day_widget": {"enabled": true, "position": {"column": 5, "row": 3}}
    }))
    .unwrap();
    loaded.sanitize();
    assert_eq!(
        loaded.widget_position(HomeWidget::Day),
        HomeWidget::Day.default_position()
    );
    // Reset turns the Day widget off like the other optional widgets.
    assert!(loaded.reset_widgets());
    assert!(!loaded.has_widget(HomeWidget::Day));
}
