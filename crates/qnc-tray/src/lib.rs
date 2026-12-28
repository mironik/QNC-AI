//! An icon in the system tray: its tooltip, its menu (what was chosen comes back on a channel)
//! and a notice beside it; and one running copy of a program. Neutral for its users; the system
//! does it through an adapter: Windows (a hidden message window on its own thread, the shell's
//! notify icon). Another system says it has no tray yet; nothing is made up.

use std::sync::mpsc::Receiver;

#[cfg(windows)]
mod alert;
#[cfg(windows)]
mod look;
#[cfg(windows)]
mod windows;
#[cfg(windows)]
mod menu_look;

mod question;
pub use question::Question;

/// What the user did with the icon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    /// A menu item, by the id its caller gave it (a click with either button shows the menu).
    Menu(u32),
}

/// The answer to a question with three choices.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Yes,
    No,
    Cancel,
}

/// One item of the icon's menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub id: u32,
    pub text: String,
    /// A line that only tells (where the story is): grey, nothing happens on it.
    pub enabled: bool,
    /// A box with a tick drawn before the text: `Some(true)` ticked, `Some(false)` empty, `None` no
    /// box (user 2026-11-18: the tray's mode is a choice kept on the computer).
    pub check: Option<bool>,
}

/// The icon in the tray; it goes away when this is dropped.
pub struct Tray {
    #[cfg(windows)]
    inner: windows::Tray,
    events: Receiver<TrayEvent>,
}

impl Tray {
    /// Puts the icon in the tray with its tooltip and menu. `icon` gives the picture of the icon
    /// at the size the system asks for (straight-alpha RGBA, rows top to bottom); without it, or
    /// when the system does not take the picture, the system's own application icon shows.
    pub fn start(tip: &str, menu: Vec<MenuItem>, icon: Option<fn(u32) -> Vec<u8>>) -> Result<Self, String> {
        #[cfg(windows)]
        {
            let (inner, events) = windows::Tray::start(tip, menu, icon)?;
            Ok(Self { inner, events })
        }
        #[cfg(not(windows))]
        {
            let _ = (tip, menu, icon);
            Err("the tray is not made for this system yet".into())
        }
    }

    /// What the user did, when they did something (never waits).
    pub fn try_event(&self) -> Option<TrayEvent> {
        self.events.try_recv().ok()
    }

    /// A notice beside the icon.
    pub fn notify(&self, title: &str, text: &str) {
        #[cfg(windows)]
        self.inner.notify(title, text);
        #[cfg(not(windows))]
        let _ = (title, text);
    }

    /// An error the user must see now: an overlay in the middle of the screen, above every window,
    /// with a button (`ok` is its text) that closes it. It does not wait for the answer. `key` names
    /// it: another alert of the same key replaces it, and `close_alert(key)` closes it when what it
    /// asked for is done (the card was put back).
    pub fn alert(&self, key: &str, title: &str, text: &str, ok: &str) {
        #[cfg(windows)]
        windows::alert(key, title, text, ok);
        #[cfg(not(windows))]
        let _ = (key, title, text, ok);
    }

    /// A notice the user should see (something went well): the overlay in the middle of the
    /// screen with a green band, that closes itself after `close_after`, or on its button.
    pub fn info(&self, key: &str, title: &str, text: &str, ok: &str, close_after: std::time::Duration) {
        #[cfg(windows)]
        windows::info(key, title, text, ok, close_after);
        #[cfg(not(windows))]
        let _ = (key, title, text, ok, close_after);
    }

    /// A question with Yes and No (No chosen when Enter is pressed): it does not wait; the answer
    /// comes on the channel. Another system answers No at once (it has no tray yet).
    pub fn confirm(&self, title: &str, text: &str) -> Receiver<bool> {
        #[cfg(windows)]
        {
            windows::confirm(title, text)
        }
        #[cfg(not(windows))]
        {
            let _ = (title, text);
            let (send, answer) = std::sync::mpsc::channel();
            let _ = send.send(false);
            answer
        }
    }

    /// A question with the buttons given (code, label; Enter chooses `enter`): it does not wait;
    /// the code chosen comes on the channel, none when the box was closed. Another system answers
    /// none at once (it has no tray yet).
    pub fn choose(&self, title: &str, text: &str, buttons: &[(&str, String)], enter: &str) -> Receiver<Option<String>> {
        #[cfg(windows)]
        {
            windows::choose(title, text, buttons.iter().map(|(code, label)| (code.to_string(), label.clone())).collect(), enter)
        }
        #[cfg(not(windows))]
        {
            let _ = (title, text, buttons, enter);
            let (send, answer) = std::sync::mpsc::channel();
            let _ = send.send(None);
            answer
        }
    }

    /// A question with Yes, No and Cancel (the text says what each does): it does not wait; the
    /// answer comes on the channel. Another system answers Cancel at once (it has no tray yet).
    pub fn ask(&self, title: &str, text: &str) -> Receiver<Answer> {
        #[cfg(windows)]
        {
            windows::ask(title, text)
        }
        #[cfg(not(windows))]
        {
            let _ = (title, text);
            let (send, answer) = std::sync::mpsc::channel();
            let _ = send.send(Answer::Cancel);
            answer
        }
    }

    /// Closes the alert of `key`, when one is shown.
    pub fn close_alert(&self, key: &str) {
        #[cfg(windows)]
        windows::close_alert(key);
        #[cfg(not(windows))]
        let _ = key;
    }

    /// A new menu.
    pub fn set_menu(&self, menu: Vec<MenuItem>) {
        #[cfg(windows)]
        self.inner.set_menu(menu);
        #[cfg(not(windows))]
        let _ = menu;
    }

    /// A new tooltip.
    pub fn set_tip(&self, tip: &str) {
        #[cfg(windows)]
        self.inner.set_tip(tip);
        #[cfg(not(windows))]
        let _ = tip;
    }
}

/// A wake-up one running program waits for and another program gives it (no state, only "now"):
/// a second copy that may not run asks the first to do what it was started for. The program that
/// listens holds it while it runs.
pub struct Signal {
    #[cfg(windows)]
    inner: windows::Signal,
}

impl Signal {
    pub fn listen(name: &str) -> Result<Self, String> {
        #[cfg(windows)]
        {
            Ok(Self { inner: windows::Signal::listen(name)? })
        }
        #[cfg(not(windows))]
        {
            let _ = name;
            Err("a signal between programs is not made for this system yet".into())
        }
    }

    /// Whether it was given since the last ask (never waits).
    pub fn fired(&self) -> bool {
        #[cfg(windows)]
        {
            self.inner.fired()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    /// Gives it to the program that listens; `false` when none listens.
    pub fn fire(name: &str) -> bool {
        #[cfg(windows)]
        {
            windows::Signal::fire(name)
        }
        #[cfg(not(windows))]
        {
            let _ = name;
            false
        }
    }
}

/// One running copy of a program on this computer for this user: `None` when another copy runs.
/// The copy holds it while it runs.
pub struct OneCopy {
    #[cfg(windows)]
    _inner: windows::OneCopy,
}

impl OneCopy {
    pub fn take(name: &str) -> Result<Option<Self>, String> {
        #[cfg(windows)]
        {
            Ok(windows::OneCopy::take(name)?.map(|inner| Self { _inner: inner }))
        }
        #[cfg(not(windows))]
        {
            let _ = name;
            Err("one copy of a program is not made for this system yet".into())
        }
    }
}
