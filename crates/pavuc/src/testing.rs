//! Fakes for the ports and sample data, shared by the unit tests (docs/ARCHITECTURE.md
//! §7.7).

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;
use std::time::Duration;

use pavuc_core::clock::ManualClock;
use pavuc_core::{
    Card, Command, Device, DeviceState, Error, Port, Profile, PulseState, Result, Server, Stream,
    volume,
};

use crate::screens::mixer::MixerScreen;
use crate::ui::input::{Events, Input, Key};

/// What a [`FakeServer`] did, readable after the loop took the server.
#[derive(Debug, Default)]
pub struct ServerLog {
    /// The commands it was sent, in order.
    pub executed: Vec<Command>,
}

/// One turn of a [`FakeServer`]'s main loop.
#[derive(Debug, Clone)]
pub enum Turn {
    /// Nothing new.
    Idle,
    /// The snapshot is now this.
    Changed(PulseState),
    /// These commands were refused.
    Refused(Vec<String>),
    /// The connection is lost.
    Lost,
}

/// A server that plays a script of turns, then stays idle.
pub struct FakeServer {
    turns: VecDeque<Turn>,
    state: PulseState,
    failures: Vec<String>,
    log: Rc<RefCell<ServerLog>>,
}

impl FakeServer {
    /// Plays `turns`, logging into `log`.
    pub fn new(turns: impl IntoIterator<Item = Turn>, log: &Rc<RefCell<ServerLog>>) -> Self {
        Self {
            turns: turns.into_iter().collect(),
            state: PulseState::default(),
            failures: Vec::new(),
            log: Rc::clone(log),
        }
    }
}

impl Server for FakeServer {
    fn iterate(&mut self) -> Result<bool> {
        match self.turns.pop_front().unwrap_or(Turn::Idle) {
            Turn::Idle => Ok(false),
            Turn::Changed(state) => {
                self.state = state;
                Ok(true)
            }
            Turn::Refused(failures) => {
                self.failures = failures;
                Ok(false)
            }
            Turn::Lost => Err(Error::Disconnected),
        }
    }

    fn snapshot(&self) -> PulseState {
        self.state.clone()
    }

    fn execute(&mut self, command: Command) {
        self.log.borrow_mut().executed.push(command);
    }

    fn take_failures(&mut self) -> Vec<String> {
        std::mem::take(&mut self.failures)
    }
}

/// One step of an input script.
#[derive(Debug, Clone, Copy)]
pub enum Step {
    /// A key comes.
    Key(Key),
    /// The terminal is resized.
    Resize,
    /// Nothing comes: the clock moves on by the wait's timeout.
    Wait,
}

/// Input from a script, moving a [`ManualClock`] when the loop waits.
pub struct Scripted<'a> {
    steps: VecDeque<Step>,
    clock: &'a ManualClock,
}

impl<'a> Scripted<'a> {
    /// Plays `steps` in order, against `clock`.
    pub fn new(clock: &'a ManualClock, steps: impl IntoIterator<Item = Step>) -> Self {
        Self {
            steps: steps.into_iter().collect(),
            clock,
        }
    }
}

impl Events for Scripted<'_> {
    /// The next step; once the script has ended, an error, so a loop that never quits fails
    /// its test instead of hanging it.
    fn next(&mut self, timeout: Duration) -> io::Result<Option<Input>> {
        match self.steps.pop_front() {
            Some(Step::Key(key)) => Ok(Some(Input::Key(key))),
            Some(Step::Resize) => Ok(Some(Input::Resize)),
            Some(Step::Wait) => {
                self.clock.advance(timeout);
                Ok(None)
            }
            None => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the script ended before the mixer quit",
            )),
        }
    }
}

/// A device named `name`, idle, with one volume per channel.
pub fn device(index: u32, name: &str, volume: Vec<u32>) -> Device {
    Device {
        index,
        name: name.to_string(),
        description: format!("{name} description"),
        channels: volume.len() as u8,
        volume,
        mute: false,
        base_volume: volume::NORMAL,
        card: None,
        ports: Vec::new(),
        active_port: None,
        monitor: false,
        state: DeviceState::Idle,
    }
}

/// A stream named `name` on device `device`, with one volume per channel.
pub fn stream(index: u32, name: &str, device: u32, volume: Vec<u32>) -> Stream {
    Stream {
        index,
        name: name.to_string(),
        app_name: name.to_string(),
        media_name: String::new(),
        device,
        client: None,
        channels: volume.len() as u8,
        volume,
        mute: false,
        has_volume: true,
        volume_writable: true,
        corked: false,
    }
}

/// A port named `name`.
pub fn port(name: &str, available: bool) -> Port {
    Port {
        name: name.to_string(),
        description: format!("{name} port"),
        available,
    }
}

/// Two outputs, a microphone and a monitor, two playing streams, one recording, a card.
pub fn sample_state() -> PulseState {
    let half = volume::NORMAL / 2;
    let mut speakers = device(1, "speakers", vec![half, half]);
    speakers.ports = vec![port("analog", true), port("hdmi", false)];
    speakers.active_port = Some("hdmi".to_string());
    let headset = device(2, "headset", vec![volume::NORMAL]);
    let mic = device(10, "mic", vec![half, half]);
    let mut monitor = device(11, "speakers.monitor", vec![volume::NORMAL]);
    monitor.monitor = true;
    PulseState {
        sinks: vec![speakers, headset],
        sources: vec![mic, monitor],
        sink_inputs: vec![
            stream(100, "music", 1, vec![half, half]),
            stream(101, "video", 2, vec![volume::NORMAL]),
        ],
        source_outputs: vec![stream(200, "recorder", 11, vec![volume::NORMAL])],
        cards: vec![Card {
            index: 5,
            name: "card".to_string(),
            description: "Sound card".to_string(),
            profiles: vec![
                Profile {
                    name: "stereo".to_string(),
                    description: "Analog Stereo".to_string(),
                    available: true,
                },
                Profile {
                    name: "off".to_string(),
                    description: "Off".to_string(),
                    available: true,
                },
            ],
            active_profile: Some("off".to_string()),
        }],
        default_sink: Some("speakers".to_string()),
        ..PulseState::default()
    }
}

/// The mixer showing [`sample_state`].
pub fn sample_screen() -> MixerScreen {
    let mut screen = MixerScreen::default();
    screen.update_state(sample_state());
    screen
}
