use std::cell::RefCell;
use std::io;
use std::rc::Rc;
use std::time::Duration;

use pavuc_core::Command;
use pavuc_core::clock::{Clock, ManualClock};

use super::{Ports, RECONNECT_INTERVAL, run};
use crate::screens::mixer::MixerScreen;
use crate::testing::{FakeServer, Scripted, ServerLog, Step, Turn, sample_state};
use crate::ui::input::Key;

const TICK: Duration = Duration::from_millis(100);

/// What a run did: the draws (each one's status line), the commands sent, the connects.
struct Run {
    screen: MixerScreen,
    draws: Vec<String>,
    log: Rc<RefCell<ServerLog>>,
    connects: Vec<Duration>,
    result: io::Result<()>,
}

/// Runs the loop on `turns` of the first server and `steps` of input; reconnecting gives
/// a server of `reconnected` turns when it is given, and fails otherwise.
fn play(turns: Vec<Turn>, steps: Vec<Step>, reconnected: Option<Vec<Turn>>) -> Run {
    let clock = ManualClock::new();
    let log = Rc::new(RefCell::new(ServerLog::default()));
    let mut screen = MixerScreen::default();
    let mut draws = Vec::new();
    let mut connects = Vec::new();
    let mut events = Scripted::new(&clock, steps);
    let mut next = reconnected;
    let result = run(
        &mut screen,
        Box::new(FakeServer::new(turns, &log)),
        TICK,
        Ports {
            connect: &mut || {
                connects.push(clock.now());
                match next.take() {
                    Some(turns) => Ok(Box::new(FakeServer::new(turns, &log))),
                    None => Err("refused".to_string()),
                }
            },
            events: &mut events,
            clock: &clock,
            draw: &mut |screen| {
                draws.push(screen.status.clone());
                Ok(())
            },
        },
    );
    Run {
        screen,
        draws,
        log,
        connects,
        result,
    }
}

#[test]
fn quits_on_q_after_one_draw() {
    let run = play(vec![], vec![Step::Key(Key::Char('q'))], None);
    assert!(run.result.is_ok());
    assert!(run.screen.should_quit);
    assert_eq!(run.draws.len(), 1);
}

#[test]
fn draws_only_when_something_changed() {
    let steps = vec![
        Step::Wait,
        Step::Wait,
        Step::Resize,
        Step::Wait,
        Step::Key(Key::Char('q')),
    ];
    let run = play(vec![Turn::Idle], steps, None);
    assert_eq!(run.draws.len(), 2, "the first frame and the resize");
}

#[test]
fn a_new_snapshot_is_shown_and_keys_send_commands() {
    let steps = vec![Step::Key(Key::Char('m')), Step::Key(Key::Char('q'))];
    let run = play(vec![Turn::Changed(sample_state())], steps, None);
    assert!(run.result.is_ok());
    assert_eq!(run.screen.state.sink_inputs.len(), 2);
    assert_eq!(
        run.log.borrow().executed,
        vec![Command::SetSinkInputMute {
            index: 100,
            mute: true
        }]
    );
}

#[test]
fn a_refused_command_shows_in_the_status_line() {
    let turns = vec![Turn::Idle, Turn::Refused(vec!["could not mute".into()])];
    let run = play(turns, vec![Step::Wait, Step::Key(Key::Char('q'))], None);
    assert_eq!(run.draws, vec!["", "Could not mute"]);
}

#[test]
fn a_lost_server_is_retried_every_interval_until_it_is_back() {
    let turns = vec![Turn::Changed(sample_state()), Turn::Lost];
    let waits = (RECONNECT_INTERVAL.as_millis() / TICK.as_millis()) as usize;
    let mut steps = vec![Step::Wait];
    // One interval with the server refusing, a second until it accepts.
    steps.extend(std::iter::repeat_n(Step::Wait, 2 * waits));
    steps.push(Step::Key(Key::Char('q')));
    let back = vec![Turn::Changed(sample_state())];

    let clock_free = play(turns.clone(), steps.clone(), None);
    assert!(
        clock_free.screen.disconnected,
        "never back without a server"
    );
    // The loss shows on the second turn, after the first wait.
    assert_eq!(
        clock_free.connects,
        vec![TICK + RECONNECT_INTERVAL, TICK + 2 * RECONNECT_INTERVAL],
        "one attempt per interval"
    );

    let run = play(turns, steps, Some(back));
    assert!(!run.screen.disconnected);
    assert_eq!(run.connects, vec![TICK + RECONNECT_INTERVAL]);
    assert!(
        run.draws
            .contains(&"Connection to the audio server lost, reconnecting...".to_string())
    );
    assert!(
        run.draws
            .contains(&"Reconnected to the audio server".to_string())
    );
    assert_eq!(
        run.screen.state.sink_inputs.len(),
        2,
        "the new server's snapshot"
    );
}

#[test]
fn an_input_error_ends_the_loop() {
    let run = play(vec![], vec![], None);
    assert_eq!(
        run.result.expect_err("no input").kind(),
        io::ErrorKind::UnexpectedEof
    );
}
