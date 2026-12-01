use super::*;
use crate::{renderer::Draw, shelf::Card};

const YOUTUBE: &str = "youtube.leanback.v4";

fn cards(count: usize) -> std::collections::BTreeMap<String, Vec<Card>> {
    let cards = (0..count)
        .map(|index| Card {
            title: format!("Video {index}"),
            content_target: format!("v=video{index}&launch=launcher"),
            image: format!("https://i.ytimg.com/vi/video{index}/hqdefault.jpg"),
        })
        .collect();
    std::collections::BTreeMap::from([(YOUTUBE.to_owned(), cards)])
}

fn shelf_state(count: usize) -> State {
    let mut state = ready();
    state.preferences.reduced_motion = true;
    state.set_shelves(Ok(cards(count)));
    state.focus = Target::App(YOUTUBE.into());
    state.tick();
    state
}

fn shelf_targets(state: &State) -> Vec<Target> {
    controls(state)
        .into_iter()
        .map(|control| control.target)
        .filter(|target| matches!(target, Target::ShelfItem(..)))
        .collect()
}

#[test]
fn focusing_an_app_with_cards_shows_its_shelf_instead_of_the_widgets() {
    let mut state = shelf_state(6);
    assert!(state.dock_apps().iter().any(|app| app.id == YOUTUBE));
    assert_eq!(state.shelf_app(), Some(YOUTUBE));
    assert_eq!(state.shelf_visibility, 1.);
    // Cards past the right screen edge are not drawn until focus scrolls to them.
    assert_eq!(shelf_targets(&state).len(), 5);
    // Widget controls give way to the cards.
    assert!(
        !controls(&state)
            .iter()
            .any(|control| control.target == Target::WeatherConfigure)
    );
    let texts: Vec<_> = scene(&state)
        .draw
        .iter()
        .filter_map(|draw| match draw {
            Draw::Text(text, ..) => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|text| text == "Video 0"));

    // Another app without cards hides it again; the weather widget comes back.
    state.focus = Target::App("netflix".into());
    state.tick();
    assert_eq!(state.shelf_app(), None);
    assert_eq!(state.shelf_visibility, 0.);
    assert_eq!(state.shelf_shown, None);
    assert!(shelf_targets(&state).is_empty());
    assert!(
        controls(&state)
            .iter()
            .any(|control| control.target == Target::WeatherConfigure)
    );
}

#[test]
fn the_remote_enters_walks_and_leaves_the_shelf() {
    let mut state = shelf_state(3);
    state.direction(Direction::Up, &controls(&state));
    assert_eq!(state.focus, Target::ShelfItem(YOUTUBE.into(), 0));
    state.direction(Direction::Left, &controls(&state));
    assert_eq!(state.focus, Target::ShelfItem(YOUTUBE.into(), 0));
    for expected in [1, 2, 2] {
        state.direction(Direction::Right, &controls(&state));
        assert_eq!(state.focus, Target::ShelfItem(YOUTUBE.into(), expected));
    }
    assert_eq!(
        state.activate(),
        [Effect::LaunchContent {
            id: YOUTUBE.into(),
            target: "v=video2&launch=launcher".into()
        }]
    );
    state.direction(Direction::Down, &controls(&state));
    assert_eq!(state.focus, Target::App(YOUTUBE.into()));

    state.direction(Direction::Up, &controls(&state));
    assert!(state.back().is_empty());
    assert_eq!(state.focus, Target::App(YOUTUBE.into()));
    assert_eq!(state.page, crate::state::Page::Home);

    state.direction(Direction::Up, &controls(&state));
    state.direction(Direction::Up, &controls(&state));
    assert_eq!(state.focus, state.first_input_target());
}

#[test]
fn without_cards_up_from_the_app_reaches_the_header_as_before() {
    let mut state = shelf_state(0);
    assert_eq!(state.shelf_app(), None);
    let before = {
        let mut plain = ready();
        plain.focus = Target::App(YOUTUBE.into());
        plain.direction(Direction::Up, &controls(&plain));
        plain.focus
    };
    state.direction(Direction::Up, &controls(&state));
    assert_eq!(state.focus, before);
    assert!(!matches!(state.focus, Target::ShelfItem(..)));
}

#[test]
fn the_focused_card_stays_on_screen_and_thumbnails_replace_placeholders() {
    let mut state = shelf_state(8);
    state.focus = Target::ShelfItem(YOUTUBE.into(), 7);
    let rendered = scene(&state);
    let last = rendered
        .controls
        .iter()
        .find(|control| control.target == Target::ShelfItem(YOUTUBE.into(), 7))
        .unwrap();
    assert!(last.rect.x >= 0. && last.rect.x + last.rect.w <= 1836.5);

    let path = "/tmp/shelf/0123.jpg";
    assert!(!rendered.draw.iter().any(
        |draw| matches!(draw, Draw::Image(image, ..) | Draw::TintedImage(image, ..) if image == path)
    ));
    state.shelf_thumbnail(
        "https://i.ytimg.com/vi/video7/hqdefault.jpg".into(),
        path.into(),
    );
    assert!(scene(&state).draw.iter().any(
        |draw| matches!(draw, Draw::Image(image, ..) | Draw::TintedImage(image, ..) if image == path)
    ));
}

#[test]
fn new_cards_keep_focus_valid_and_failed_reads_keep_the_old_ones() {
    let mut state = shelf_state(5);
    state.focus = Target::ShelfItem(YOUTUBE.into(), 4);
    state.shelf_thumbnail(
        "https://i.ytimg.com/vi/video4/hqdefault.jpg".into(),
        "/tmp/4.jpg".into(),
    );
    state.set_shelves(Err("Homebrew Channel needs root access".into()));
    assert_eq!(state.shelves[YOUTUBE].len(), 5);
    state.set_shelves(Ok(cards(2)));
    assert_eq!(state.focus, Target::ShelfItem(YOUTUBE.into(), 1));
    // Thumbnails of cards that are gone are forgotten.
    assert!(state.shelf_thumbnails.is_empty());
    state.set_shelves(Ok(std::collections::BTreeMap::new()));
    assert_eq!(state.focus, Target::App(YOUTUBE.into()));
}

#[test]
fn overlays_the_drawer_and_moving_hide_the_shelf() {
    let mut state = shelf_state(3);
    state.focus = Target::SettingsMenu;
    state.activate();
    state.focus = Target::App(YOUTUBE.into());
    assert_eq!(state.shelf_app(), None);
    state.back();
    state.focus = Target::App(YOUTUBE.into());
    assert_eq!(state.shelf_app(), Some(YOUTUBE));
    state.open(1);
    assert_eq!(state.shelf_app(), None);
}

#[test]
fn shelf_launches_are_quiet_on_tv_and_named_on_desktop() {
    let mut state = shelf_state(2);
    let mut requests = vec![];
    crate::launch_content(
        &mut state,
        true,
        YOUTUBE.into(),
        "v=video1&launch=launcher".into(),
        |request| requests.push(request),
    );
    assert!(state.launching);
    assert!(matches!(
        &requests[..],
        [crate::Request::LaunchContent { id, target }]
            if id == YOUTUBE && target == "v=video1&launch=launcher"
    ));
    crate::launch_content(&mut state, true, YOUTUBE.into(), "v=x".into(), |_| {
        panic!("a pending launch must not be sent twice")
    });

    let mut desktop = shelf_state(2);
    crate::launch_content(
        &mut desktop,
        false,
        YOUTUBE.into(),
        "v=video1&launch=launcher".into(),
        |_| panic!("desktop previews must not call TV services"),
    );
    assert!(desktop.notice.unwrap().0.contains("Video 1"));
}
