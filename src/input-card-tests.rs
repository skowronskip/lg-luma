use super::{controls, ready, scene};
use crate::{
    model::{INPUT_CARD_CATEGORY, Input, Preferences},
    renderer::Draw,
    state::{Direction, Effect, Page, State, Subpage, Target},
};

fn open_input(state: &mut State, id: &str) {
    state.open(2);
    state.focus = Target::Sidebar(crate::state::INPUTS_SECTION);
    state.activate();
    state.focus = Target::InputMode(id.into());
    state.activate();
    assert_eq!(state.subpage, Some(Subpage::Input(id.into())));
}

fn card<'a>(state: &'a State, id: &str) -> Option<&'a crate::model::App> {
    state
        .inventory
        .apps
        .iter()
        .find(|app| app.id == id && app.category == INPUT_CARD_CATEGORY)
}

#[test]
fn remote_toggle_shows_an_input_as_a_drawer_card_instead_of_a_header_pill() {
    let mut state = ready();
    let id = state.inventory.inputs[0].id.clone();
    assert!(card(&state, &id).is_none());
    assert!(state.preferences.input_visible(&state.inventory.inputs[0]));
    let favorites = state.preferences.favorites.clone();

    open_input(&mut state, &id);
    for _ in 0..4 {
        state.direction(Direction::Down, &controls(&state));
    }
    assert_eq!(state.focus, Target::InputCard);
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert!(state.preferences.input_card(&id));
    let app = card(&state, &id).expect("the input joins the app list");
    assert_eq!(app.brand, "playstation");
    assert_eq!(app.mark, "playstation");
    assert_eq!(app.title, "HDMI 1");
    // Like a newly installed app, the card is in the drawer, not pinned to Home.
    assert_eq!(state.preferences.favorites, favorites);
    assert!(state.drawer_apps().iter().any(|app| app.id == id));
    assert!(!state.preferences.input_visible(&state.inventory.inputs[0]));

    // Saved choices survive a restart and a fresh inventory read.
    let saved = serde_json::to_string(&state.preferences).unwrap();
    let mut loaded: Preferences = serde_json::from_str(&saved).unwrap();
    loaded.sanitize();
    let mut restarted = State::new(loaded);
    restarted.set_inventory(crate::model::demo_inventory(), None);
    assert!(card(&restarted, &id).is_some());

    // Pinned to Home, the card is in the dock and the pill is gone; OK switches input.
    state.back();
    state.back();
    state.page = Page::Home;
    state.overlay = None;
    state.preferences.favorites = Some(vec![id.clone(), "netflix".into()]);
    assert!(state.dock_apps().iter().any(|app| app.id == id));
    assert!(
        !controls(&state)
            .iter()
            .any(|control| control.target == Target::Input(id.clone()))
    );
    state.focus = Target::DockApp(id.clone());
    assert_eq!(state.activate(), vec![Effect::Launch(id.clone())]);

    // Turning it off restores the pill and removes the card from favorites and hidden apps.
    state.launching = false;
    state.preferences.hidden.push(id.clone());
    open_input(&mut state, &id);
    state.focus = Target::InputCard;
    assert_eq!(state.activate(), vec![Effect::Save]);
    assert!(card(&state, &id).is_none());
    assert!(!state.preferences.favorites.as_ref().unwrap().contains(&id));
    assert!(!state.preferences.hidden.contains(&id));
    assert!(state.preferences.input_visible(&state.inventory.inputs[0]));
}

#[test]
fn input_cards_follow_names_icons_and_input_refreshes() {
    let mut state = ready();
    let id = state.inventory.inputs[2].id.clone();
    assert!(state.preferences.set_input_card(&id, true));
    state.sync_input_cards();
    assert_eq!(card(&state, &id).unwrap().brand, "input");
    assert_eq!(card(&state, &id).unwrap().mark, "hdmi");

    for (name, brand) in [
        ("Xbox Series X", "xbox"),
        ("RetroPie", "retropie"),
        ("Dekoder TOYA", "toya"),
        ("PS5", "playstation"),
        ("Living room PC", "input"),
    ] {
        state.preferences.set_input_name(&id, name);
        state.sync_input_cards();
        let app = card(&state, &id).unwrap();
        assert_eq!(app.brand, brand, "{name}");
        assert_eq!(app.title, name);
    }
    // An explicit icon wins over the name.
    state.preferences.set_input_icon(&id, "toya");
    state.sync_input_cards();
    assert_eq!(card(&state, &id).unwrap().brand, "toya");

    // A refresh that drops the input removes its card, and its return restores it.
    let inputs = state.inventory.inputs.clone();
    state.set_inputs(inputs[..2].to_vec());
    assert!(card(&state, &id).is_none());
    state.set_inputs(inputs);
    assert!(card(&state, &id).is_some());
    // Cards come from preferences, so a fresh TV inventory keeps exactly one copy.
    state.set_inventory(crate::model::demo_inventory(), None);
    assert_eq!(
        state
            .inventory
            .apps
            .iter()
            .filter(|app| app.id == id)
            .count(),
        1
    );
}

#[test]
fn usb_storage_and_invalid_ids_never_become_cards() {
    let mut state = ready();
    let usb = Input {
        id: "luma.usb.a1".into(),
        title: "Movies".into(),
        port: "USB".into(),
        connected: Some(true),
        signal: None,
    };
    let mut inputs = state.inventory.inputs.clone();
    inputs.push(usb.clone());
    state.set_inputs(inputs);
    assert!(!state.preferences.set_input_card(&usb.id, true));
    assert!(!state.preferences.set_input_card("bad;id", true));
    open_input(&mut state, &usb.id);
    assert!(
        !controls(&state)
            .iter()
            .any(|control| control.target == Target::InputCard)
    );

    let mut preferences: Preferences = serde_json::from_value(serde_json::json!({
        "input_cards": ["com.webos.app.hdmi2", "luma.usb.a1", "bad;id", "com.webos.app.hdmi2"]
    }))
    .unwrap();
    preferences.sanitize();
    assert_eq!(preferences.input_cards, ["com.webos.app.hdmi2"]);
}

#[test]
fn curated_and_generic_input_cards_render_their_artwork() {
    let mut state = ready();
    for input in state.inventory.inputs.clone() {
        state.preferences.set_input_card(&input.id, true);
    }
    state.sync_input_cards();
    state.preferences.favorites = Some(
        state
            .inventory
            .inputs
            .iter()
            .map(|input| input.id.clone())
            .collect(),
    );
    let draws = scene(&state).draw;
    let image = |suffix: &str| {
        draws.iter().any(|draw| {
            matches!(draw, Draw::Image(path, ..) | Draw::TintedImage(path, ..) if path.ends_with(suffix))
        })
    };
    assert!(image("logos/playstation.lvec"));
    assert!(image("surfaces/playstation.png"));
    // Apple TV and the unnamed port have no curated card: icon and name on the input surface.
    assert!(image("surfaces/input.png"));
    assert!(image("ui-icons/input-apple-tv.lvec"));
    assert!(image("ui-icons/input-hdmi.lvec"));
}
