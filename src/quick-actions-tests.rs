use super::*;
use crate::{
    quick::{Command, MENU_OUTPUTS, SleepTimer, Status},
    renderer::Draw,
    state::{Overlay, SETTINGS_MENU},
};
use std::time::{Duration, Instant};

fn open_menu(state: &mut State) -> Vec<Effect> {
    state.focus = Target::SettingsMenu;
    state.activate()
}

fn texts(state: &State) -> Vec<String> {
    scene(state)
        .draw
        .iter()
        .filter_map(|draw| match draw {
            Draw::Text(label, ..) => Some(label.clone()),
            _ => None,
        })
        .collect()
}

fn reported(sound: &str, step: u16, remaining: u16) -> Status {
    Status {
        sound_output: Some(sound.into()),
        sleep: Some(SleepTimer { step, remaining }),
    }
}

#[test]
fn opening_the_clock_menu_reads_the_tv_once_and_shows_its_state() {
    let mut state = ready();
    assert_eq!(open_menu(&mut state), [Effect::Quick(Command::Read)]);
    assert!(state.quick_busy);
    // Reopening while the read is running does not queue another.
    state.back();
    assert!(open_menu(&mut state).is_empty());
    let menu = texts(&state);
    assert_eq!(menu.iter().filter(|text| *text == "…").count(), 2);

    assert!(
        state
            .quick_response(Command::Read, Ok(reported("tv_speaker", 30, 27)))
            .is_empty()
    );
    assert!(!state.quick_busy);
    let menu = texts(&state);
    for expected in [
        "Turn off screen",
        "Sleep timer",
        "27 min",
        "Sound",
        "TV speakers",
    ] {
        assert!(
            menu.iter().any(|text| text == expected),
            "{expected}: {menu:?}"
        );
    }
    let targets: Vec<_> = controls(&state).into_iter().map(|c| c.target).collect();
    assert_eq!(targets, SETTINGS_MENU);
}

#[test]
fn remote_reaches_every_quick_action_and_back_closes_the_menu() {
    let mut state = ready();
    open_menu(&mut state);
    for expected in &SETTINGS_MENU[1..] {
        state.direction(Direction::Down, &controls(&state));
        assert_eq!(&state.focus, expected);
    }
    state.direction(Direction::Down, &controls(&state));
    assert_eq!(state.focus, Target::SoundOutput);
    state.back();
    assert!(state.overlay.is_none());
    assert_eq!(state.focus, Target::SettingsMenu);
}

#[test]
fn sleep_timer_steps_through_durations_and_back_to_off() {
    let mut state = ready();
    open_menu(&mut state);
    state.quick_response(Command::Read, Ok(reported("tv_speaker", 0, 0)));
    assert!(texts(&state).iter().any(|text| text == "Off"));
    state.focus = Target::SleepTimer;
    assert_eq!(state.activate(), [Effect::Quick(Command::SleepTimer(15))]);
    // The row shows the choice at once and ignores presses until the TV answers.
    assert!(texts(&state).iter().any(|text| text == "15 min"));
    assert!(state.activate().is_empty());
    state.quick_response(Command::SleepTimer(15), Ok(reported("tv_speaker", 15, 15)));
    assert_eq!(state.activate(), [Effect::Quick(Command::SleepTimer(30))]);
    state.quick_response(Command::SleepTimer(30), Ok(reported("tv_speaker", 30, 30)));
    for step in [60, 90, 120, 0] {
        assert_eq!(state.activate(), [Effect::Quick(Command::SleepTimer(step))]);
        state.quick_response(
            Command::SleepTimer(step),
            Ok(reported("tv_speaker", step, step)),
        );
    }
    assert!(matches!(state.overlay, Some(Overlay::Settings)));
}

#[test]
fn sound_opens_a_list_of_outputs_and_switches_to_the_chosen_one() {
    let mut state = ready();
    open_menu(&mut state);
    state.quick_response(Command::Read, Ok(reported("bt_soundbar", 0, 0)));
    assert!(texts(&state).iter().any(|text| text == "Bluetooth"));
    state.focus = Target::SoundOutput;
    assert!(state.activate().is_empty());
    assert!(matches!(state.overlay, Some(Overlay::SoundOutputs)));
    // Focus starts on the output the TV uses, which carries the only check.
    assert_eq!(state.focus, Target::SoundChoice("bt_soundbar".into()));
    let rendered = scene(&state);
    let targets: Vec<_> = rendered.controls.iter().map(|c| c.target.clone()).collect();
    let expected: Vec<_> = MENU_OUTPUTS
        .iter()
        .map(|output| Target::SoundChoice((*output).into()))
        .collect();
    assert_eq!(targets, expected);
    let checks: Vec<_> = rendered
        .draw
        .iter()
        .filter_map(|draw| match draw {
            Draw::TintedImage(path, rect, ..) if path.ends_with("check.lvec") => Some(*rect),
            _ => None,
        })
        .collect();
    assert_eq!(checks.len(), 1);
    let bluetooth = &rendered.controls[3];
    assert!(bluetooth.rect.contains(checks[0].x, checks[0].y));
    for expected in ["TV speakers", "HDMI ARC", "Optical", "Headphones"] {
        assert!(
            texts(&state).iter().any(|text| text == expected),
            "{expected}"
        );
    }

    // Up/Down walk the list; Back returns to the Sound row.
    state.direction(Direction::Up, &controls(&state));
    assert_eq!(state.focus, Target::SoundChoice("external_optical".into()));
    state.back();
    assert!(matches!(state.overlay, Some(Overlay::Settings)));
    assert_eq!(state.focus, Target::SoundOutput);

    // Choosing another output switches and shows it in the clock menu at once.
    state.activate();
    state.focus = Target::SoundChoice("tv_speaker".into());
    assert_eq!(
        state.activate(),
        [Effect::Quick(Command::SoundOutput("tv_speaker".into()))]
    );
    assert!(matches!(state.overlay, Some(Overlay::Settings)));
    assert_eq!(state.focus, Target::SoundOutput);
    assert!(texts(&state).iter().any(|text| text == "TV speakers"));
    // The menu waits for the TV's answer before another change.
    assert!(state.activate().is_empty());
    assert!(matches!(state.overlay, Some(Overlay::Settings)));
    state.quick_response(
        Command::SoundOutput("tv_speaker".into()),
        Ok(reported("tv_speaker", 0, 0)),
    );

    // Choosing the current output only closes the list.
    state.activate();
    state.focus = Target::SoundChoice("tv_speaker".into());
    assert!(state.activate().is_empty());
    assert!(matches!(state.overlay, Some(Overlay::Settings)));

    // An output the menu does not list still appears while the TV uses it.
    state.quick_response(Command::Read, Ok(reported("lineout", 0, 0)));
    state.activate();
    assert_eq!(state.focus, Target::SoundChoice("lineout".into()));
    assert_eq!(controls(&state).len(), MENU_OUTPUTS.len() + 1);
}

#[test]
fn failed_actions_notify_and_read_the_tv_again() {
    let mut state = ready();
    open_menu(&mut state);
    // A failed read leaves the rows unknown rather than guessing.
    assert!(
        state
            .quick_response(Command::Read, Err("no root".into()))
            .is_empty()
    );
    assert!(state.notice.is_none());
    assert_eq!(texts(&state).iter().filter(|text| *text == "—").count(), 2);
    state.focus = Target::SoundOutput;
    assert_eq!(state.activate(), [Effect::Quick(Command::Read)]);
    assert!(state.notice.is_some());

    state.quick_response(Command::Read, Ok(reported("tv_speaker", 0, 0)));
    state.focus = Target::SleepTimer;
    state.activate();
    assert_eq!(
        state.quick_response(Command::SleepTimer(15), Err("systemd-run".into())),
        [Effect::Quick(Command::Read)]
    );
    assert!(state.quick_busy);
}

#[test]
fn screen_off_closes_the_menu_and_the_next_input_turns_it_on() {
    let mut state = ready();
    state.preferences.screensaver_minutes = 1;
    open_menu(&mut state);
    state.focus = Target::ScreenOff;
    assert_eq!(state.activate(), [Effect::Quick(Command::ScreenOff)]);
    assert!(state.overlay.is_none());
    assert_eq!(state.focus, Target::SettingsMenu);
    assert!(state.screen_off);
    // No screen saver video behind a dark panel.
    state.last_activity = Instant::now() - Duration::from_secs(600);
    assert_eq!(
        state.screensaver_wait(Instant::now()),
        Some("the screen is off")
    );
    assert_eq!(state.wake_screen(), Some(Effect::Quick(Command::ScreenOn)));
    assert!(!state.screen_off);
    assert_eq!(state.wake_screen(), None);
    // ScreenOn replies never replace the menu's status.
    state.quick = Some(reported("tv_speaker", 0, 0));
    state.quick_response(Command::ScreenOn, Ok(Status::default()));
    assert_eq!(state.quick, Some(reported("tv_speaker", 0, 0)));

    // A refused Screen off does not swallow the next wake.
    state.screen_off = true;
    state.quick_response(Command::ScreenOff, Err("denied".into()));
    assert!(!state.screen_off);
}
