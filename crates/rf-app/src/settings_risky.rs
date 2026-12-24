//! Keep or undo (notes/settings-redesign/design.md 4.9, decided 6.9, step M30): after a change whose failure leaves no visible way
//! back inside rustyfiles, a dialog asks "Keep this change?" and undoes it by itself after 15 seconds unless Keep is pressed.
//!
//! Only two settings get it: "Open folders, Win+E and File Explorer in rustyfiles" (`reg:default_fm`: if rustyfiles then fails to
//! open, no folder opens anywhere) and "Windows key opens rustyfiles' Start" (`shell_win_key`: if our Start does not come, the key
//! opens nothing). Both are asked when they are turned on, the direction that takes something over from Windows; turning them off
//! gives Windows its own back and asks nothing. The Dock switch, "Hide Windows' taskbar" and "Never let it slide up" are not asked:
//! rf-shellguard brings the taskbar back if the Dock dies (`parts::taskbar_warning`). A dialog put away without an answer (Esc)
//! counts as no answer: the countdown still undoes, since a person who cannot see or use the screen cannot answer either.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Window};

use crate::t;

/// How long the dialog waits before it undoes by itself.
pub(crate) const SECONDS: u64 = 15;

/// Where the question stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    Waiting,
    Kept,
    Undone,
}

/// The countdown, pure: the dialog's buttons and its timer only ask it what to do, so an undo runs once whoever asks first.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Countdown {
    pub answer: Answer,
    started: Instant,
}

impl Countdown {
    pub(crate) fn new(now: Instant) -> Self {
        Countdown { answer: Answer::Waiting, started: now }
    }

    /// Keep: the countdown stops (an answer given already stands).
    pub(crate) fn keep(&mut self) {
        if self.answer == Answer::Waiting {
            self.answer = Answer::Kept;
        }
    }

    /// Undo pressed: whether the change is to be undone now (only while nothing was answered yet).
    pub(crate) fn undo(&mut self) -> bool {
        let due = self.answer == Answer::Waiting;
        if due {
            self.answer = Answer::Undone;
        }
        due
    }

    /// The whole seconds left, for the dialog's line.
    pub(crate) fn left(&self, now: Instant) -> u64 {
        let gone = now.saturating_duration_since(self.started);
        Duration::from_secs(SECONDS).saturating_sub(gone).as_secs_f64().ceil() as u64
    }

    /// At a tick of the timer: whether the time ran out with no answer, so the change is undone now (once).
    pub(crate) fn tick(&mut self, now: Instant) -> bool {
        self.answer == Answer::Waiting && self.left(now) == 0 && self.undo()
    }
}

/// Asks to keep a change that was just made: `what` names it, `undo` puts it back. The countdown undoes after [`SECONDS`] with no
/// Keep, and closes the dialog if it is still the one on show.
pub(crate) fn ask(what: &str, undo: impl Fn(&mut App) + 'static, window: &mut Window, cx: &mut App) {
    use crate::prompt::{Button, Kind};
    let state = Rc::new(RefCell::new(Countdown::new(Instant::now())));
    let undo: Rc<dyn Fn(&mut App)> = Rc::new(undo);
    let message = format!("{what}\n\n{}", t!("{n} saniye içinde Tut'a basılmazsa değişiklik geri alınır.").replace("{n}", &SECONDS.to_string()));
    let (keep_state, undo_state, undo_now) = (state.clone(), state.clone(), undo.clone());
    crate::prompt::show(
        t!("Bu değişiklik kalsın mı?"),
        Some(message),
        None,
        vec![
            Button::new(t!("Tut"), Kind::Primary, move |_, _, _| {
                keep_state.borrow_mut().keep();
                Ok(())
            }),
            Button::new(t!("Geri al"), Kind::Normal, move |_, window, cx| {
                if undo_state.borrow_mut().undo() {
                    undo_now(cx);
                    window.refresh();
                }
                Ok(())
            }),
        ],
        window,
        cx,
    );
    #[cfg(windows)]
    let ours = crate::prompt::active_id(cx);
    window
        .spawn(cx, async move |cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;
                let (answer, due) = {
                    let mut st = state.borrow_mut();
                    let due = st.tick(Instant::now());
                    (st.answer, due)
                };
                if due {
                    let undo = undo.clone();
                    let _ = cx.update(move |window, cx| {
                        undo(cx);
                        // (the dialog goes only if it is still this one: another may have opened since)
                        #[cfg(windows)]
                        if ours.is_some() && crate::prompt::active_id(cx) == ours {
                            crate::prompt::close(window, cx);
                        }
                        window.refresh();
                    });
                }
                if answer != Answer::Waiting {
                    break;
                }
            }
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::{Answer, Countdown, SECONDS};
    use std::time::{Duration, Instant};

    /// Design 5.1 M30: the countdown undoes once when the time runs out, never after Keep, and an Undo pressed is the only undo.
    #[test]
    fn the_countdown_undoes_once_unless_kept() {
        let t0 = Instant::now();
        let at = |s: u64| t0 + Duration::from_secs(s);
        let mut c = Countdown::new(t0);
        assert_eq!(c.left(t0), SECONDS);
        for s in 1..SECONDS {
            assert!(!c.tick(at(s)), "nothing at {s} s");
            assert_eq!(c.left(at(s)), SECONDS - s);
        }
        assert!(c.tick(at(SECONDS)), "the time ran out: undone");
        assert!(!c.tick(at(SECONDS + 1)), "and only once");
        assert!(!c.undo(), "a late Undo does not undo again");
        assert_eq!(c.answer, Answer::Undone);

        // Keep stops it for good
        let mut k = Countdown::new(t0);
        k.keep();
        assert!(!k.tick(at(SECONDS + 5)));
        assert!(!k.undo(), "Undo after Keep does nothing");
        assert_eq!(k.answer, Answer::Kept);

        // Undo pressed undoes at once, and the timer then does nothing
        let mut u = Countdown::new(t0);
        assert!(u.undo());
        assert!(!u.tick(at(SECONDS)));
        u.keep();
        assert_eq!(u.answer, Answer::Undone, "an answer given stands");
    }
}
