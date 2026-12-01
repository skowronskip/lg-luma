//! Quick actions in the clock menu: turn the screen off, a sleep timer and the sound output.
//!
//! Every TV call runs as root through Homebrew Channel on the platform worker, never on the SDL
//! thread. The sleep timer is a transient systemd unit, so it keeps counting after another app
//! takes the screen or Luma closes.

use serde_json::{Value, json};
use std::time::{Duration, Instant};

/// Sleep timer steps in minutes; selecting the row moves to the next one, then back to off.
pub const SLEEP_STEPS: [u16; 5] = [15, 30, 60, 90, 120];
/// The sound menu, in order. webOS has no list of connected outputs, so the TV refuses one
/// that is not connected; the menu then reads the actual output back.
pub const MENU_OUTPUTS: [&str; 6] = [
    "tv_speaker",
    "external_arc",
    "external_optical",
    "bt_soundbar",
    "headphone",
    "tv_external_speaker",
];
/// webOS sound outputs Luma may switch to. Anything else the TV reports is shown, not chosen.
pub const OUTPUTS: [&str; 9] = [
    "tv_speaker",
    "external_arc",
    "external_optical",
    "external_speaker",
    "soundbar",
    "bt_soundbar",
    "headphone",
    "lineout",
    "tv_external_speaker",
];

const TIMER_UNIT: &str = "luma-sleep-timer";
const TIMER_FILE: &str = "/tmp/luma-sleep-timer";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Read,
    ScreenOff,
    /// Sent on the first input after Screen off, in case the TV did not wake the panel itself.
    ScreenOn,
    /// Minutes until the TV turns off; 0 cancels.
    SleepTimer(u16),
    SoundOutput(String),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SleepTimer {
    /// The selected step; 0 is off.
    pub step: u16,
    /// Whole minutes left, rounded up while the timer runs.
    pub remaining: u16,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    /// The TV's current output; `None` when it could not be read.
    pub sound_output: Option<String>,
    /// `None` when the timer could not be read.
    pub sleep: Option<SleepTimer>,
}

pub fn next_sleep_step(step: u16) -> u16 {
    SLEEP_STEPS
        .iter()
        .copied()
        .find(|next| *next > step)
        .unwrap_or(0)
}

pub fn is_known(output: &str) -> bool {
    OUTPUTS.contains(&output)
}

/// The sound menu's outputs, with the current one appended when the menu does not list it.
pub fn menu_outputs(current: Option<&str>) -> Vec<String> {
    let mut outputs: Vec<String> = MENU_OUTPUTS
        .iter()
        .map(|&output| output.to_owned())
        .collect();
    if let Some(current) = current
        && !MENU_OUTPUTS.contains(&current)
    {
        outputs.push(current.to_owned());
    }
    outputs
}

/// A translation key for an output's name, or a fixed name that is the same in every language.
pub enum OutputName {
    Key(&'static str),
    Fixed(&'static str),
}

pub fn output_name(output: &str) -> OutputName {
    match output {
        "tv_speaker" => OutputName::Key("soundTvSpeakers"),
        "external_arc" => OutputName::Fixed("HDMI ARC"),
        "external_optical" => OutputName::Key("soundOptical"),
        "bt_soundbar" => OutputName::Fixed("Bluetooth"),
        "headphone" => OutputName::Key("soundHeadphones"),
        "lineout" => OutputName::Fixed("Line out"),
        "tv_external_speaker" => OutputName::Key("soundTvAndExternal"),
        _ => OutputName::Key("soundExternal"),
    }
}

/// In-memory TV for desktop previews: actions change nothing outside Luma.
pub struct Desktop {
    sound_output: String,
    sleep: Option<(Instant, u16)>,
}

impl Default for Desktop {
    fn default() -> Self {
        Self {
            sound_output: "external_arc".into(),
            sleep: None,
        }
    }
}

impl Desktop {
    pub fn run(&mut self, command: &Command) -> Result<Status, String> {
        let now = Instant::now();
        match command {
            Command::Read | Command::ScreenOff | Command::ScreenOn => {}
            Command::SleepTimer(0) => self.sleep = None,
            Command::SleepTimer(minutes) => {
                self.sleep = Some((
                    now + Duration::from_secs(u64::from(*minutes) * 60),
                    *minutes,
                ));
            }
            Command::SoundOutput(output) => self.sound_output.clone_from(output),
        }
        let sleep = match self.sleep {
            Some((deadline, step)) if deadline > now => SleepTimer {
                step,
                remaining: remaining_minutes(deadline.duration_since(now).as_secs()),
            },
            _ => SleepTimer::default(),
        };
        Ok(Status {
            sound_output: Some(self.sound_output.clone()),
            sleep: Some(sleep),
        })
    }
}

fn remaining_minutes(seconds: u64) -> u16 {
    u16::try_from(seconds.div_ceil(60))
        .unwrap_or(u16::MAX)
        .max(1)
}

/// Runs a command on the TV, then reads back what the TV now reports.
pub fn run_on_tv(command: &Command) -> Result<Status, String> {
    match command {
        Command::Read => {}
        Command::ScreenOff => screen("turnOffScreen")?,
        Command::ScreenOn => {
            // The panel is usually on already; LG answers that with an error.
            if let Err(error) = screen("turnOnScreen") {
                eprintln!("Luma quick actions: {error}");
            }
            return Ok(Status::default());
        }
        Command::SoundOutput(output) => {
            if !is_known(output) {
                return Err(format!("Unknown sound output {output}"));
            }
            crate::platform::root_luna_call(
                "luna://com.webos.service.apiadapter/audio/changeSoundOutput",
                &json!({"output": output}),
            )?;
        }
        Command::SleepTimer(_) => {}
    }
    let sleep = crate::platform::root_exec(&timer_script(match command {
        Command::SleepTimer(minutes) => Some(*minutes),
        _ => None,
    }))
    .and_then(|reply| parse_timer(&reply));
    if let (Command::SleepTimer(minutes), Ok(timer)) = (command, &sleep)
        && timer.step != *minutes
    {
        return Err(format!("The sleep timer did not start ({minutes} min)"));
    }
    let sound_output = crate::platform::root_luna_call(
        "luna://com.webos.service.apiadapter/audio/getSoundOutput",
        &json!({}),
    )
    .and_then(|reply| {
        reply
            .get("soundOutput")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| "getSoundOutput returned no soundOutput".into())
    });
    for error in [sleep.as_ref().err(), sound_output.as_ref().err()]
        .into_iter()
        .flatten()
    {
        eprintln!("Luma quick actions: {error}");
    }
    if let (Command::SleepTimer(_), Err(error)) = (command, &sleep) {
        return Err(error.clone());
    }
    Ok(Status {
        sound_output: sound_output.ok(),
        sleep: sleep.ok(),
    })
}

fn screen(method: &str) -> Result<(), String> {
    // `standbyMode: active` keeps the TV running with the panel dark; older firmware names the
    // service `com.webos.service.tv.power`.
    let payload = json!({"standbyMode": "active"});
    crate::platform::root_luna_call(
        &format!("luna://com.webos.service.tvpower/power/{method}"),
        &payload,
    )
    .or_else(|first| {
        crate::platform::root_luna_call(
            &format!("luna://com.webos.service.tv.power/{method}"),
            &payload,
        )
        .map_err(|second| format!("{first}; {second}"))
    })
    .map(drop)
}

/// A root shell script that optionally replaces the timer, then prints its state as JSON.
/// The unit's command holds no `$` or `%`, which systemd would expand.
pub fn timer_script(set: Option<u16>) -> String {
    let mut script = String::new();
    if let Some(minutes) = set {
        script.push_str(&format!(
            "systemctl stop {TIMER_UNIT}.service >/dev/null 2>&1; rm -f {TIMER_FILE}; "
        ));
        if minutes > 0 {
            let seconds = u32::from(minutes) * 60;
            script.push_str(&format!(
                "systemd-run --unit={TIMER_UNIT} --collect /bin/sh -c 'sleep {seconds}; rm -f {TIMER_FILE}; /usr/bin/luna-send -n 1 luna://com.webos.service.tvpower/power/turnOffTV \"{{}}\"' >/dev/null 2>&1 && echo \"$(( $(date +%s) + {seconds} )) {minutes}\" > {TIMER_FILE}; "
            ));
        }
    }
    script.push_str(&format!(
        "if [ -f {TIMER_FILE} ] && systemctl is-active --quiet {TIMER_UNIT}.service; then set -- $(cat {TIMER_FILE}); echo \"{{\\\"returnValue\\\":true,\\\"remaining\\\":$(( $1 - $(date +%s) )),\\\"step\\\":$2}}\"; else echo '{{\"returnValue\":true,\"remaining\":0,\"step\":0}}'; fi"
    ));
    script
}

pub fn parse_timer(reply: &Value) -> Result<SleepTimer, String> {
    let field = |name: &str| {
        reply
            .get(name)
            .and_then(Value::as_i64)
            .ok_or_else(|| format!("Invalid sleep timer reply: {reply}"))
    };
    let (step, remaining) = (field("step")?, field("remaining")?);
    let step = u16::try_from(step)
        .ok()
        .filter(|step| SLEEP_STEPS.contains(step))
        .unwrap_or(0);
    if step == 0 || remaining <= 0 {
        return Ok(SleepTimer::default());
    }
    Ok(SleepTimer {
        step,
        remaining: remaining_minutes(remaining.unsigned_abs()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleep_steps_cycle_back_to_off() {
        let mut step = 0;
        let mut seen = vec![];
        for _ in 0..6 {
            step = next_sleep_step(step);
            seen.push(step);
        }
        assert_eq!(seen, [15, 30, 60, 90, 120, 0]);
    }

    #[test]
    fn the_sound_menu_lists_every_output_plus_an_unlisted_current_one() {
        assert_eq!(menu_outputs(Some("bt_soundbar")), MENU_OUTPUTS);
        assert_eq!(menu_outputs(None), MENU_OUTPUTS);
        let outputs = menu_outputs(Some("lineout"));
        assert_eq!(outputs.len(), MENU_OUTPUTS.len() + 1);
        assert_eq!(outputs.last().map(String::as_str), Some("lineout"));
        assert!(MENU_OUTPUTS.iter().all(|output| is_known(output)));
        assert!(!is_known("tv_speaker; reboot"));
    }

    #[test]
    fn timer_replies_round_minutes_up_and_reject_unknown_steps() {
        let timer =
            parse_timer(&json!({"returnValue": true, "remaining": 61, "step": 30})).unwrap();
        assert_eq!(
            timer,
            SleepTimer {
                step: 30,
                remaining: 2
            }
        );
        let ended =
            parse_timer(&json!({"returnValue": true, "remaining": -3, "step": 30})).unwrap();
        assert_eq!(ended, SleepTimer::default());
        let odd = parse_timer(&json!({"returnValue": true, "remaining": 600, "step": 7})).unwrap();
        assert_eq!(odd, SleepTimer::default());
        assert!(parse_timer(&json!({"returnValue": true})).is_err());
    }

    #[test]
    fn timer_scripts_keep_dollars_out_of_the_systemd_unit() {
        let script = timer_script(Some(30));
        let unit = script
            .split("/bin/sh -c '")
            .nth(1)
            .and_then(|rest| rest.split('\'').next())
            .unwrap();
        assert_eq!(
            unit,
            "sleep 1800; rm -f /tmp/luma-sleep-timer; /usr/bin/luna-send -n 1 luna://com.webos.service.tvpower/power/turnOffTV \"{}\""
        );
        assert!(!unit.contains('$') && !unit.contains('%'));
        let cancel = timer_script(Some(0));
        assert!(cancel.contains("systemctl stop luma-sleep-timer.service"));
        assert!(!cancel.contains("systemd-run"));
        assert!(!timer_script(None).contains("systemctl stop"));
    }

    #[test]
    fn desktop_preview_keeps_actions_in_memory() {
        let mut desktop = Desktop::default();
        let status = desktop.run(&Command::SleepTimer(15)).unwrap();
        assert_eq!(
            status.sleep,
            Some(SleepTimer {
                step: 15,
                remaining: 15
            })
        );
        let status = desktop
            .run(&Command::SoundOutput("tv_speaker".into()))
            .unwrap();
        assert_eq!(status.sound_output.as_deref(), Some("tv_speaker"));
        let status = desktop.run(&Command::SleepTimer(0)).unwrap();
        assert_eq!(status.sleep, Some(SleepTimer::default()));
    }
}
