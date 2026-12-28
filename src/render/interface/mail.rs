//! Independent navigation of a bounded post queue. A selection refers to a
//! serial number, never to the building, ship or an index into a live list.
use super::settings::{Part, Window};
use super::*;
use crate::logistics::{
    mail::{Letter, Mailbox},
    Manage,
};
use minifb::Key;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PostAction {
    Filter(usize),
    Toggle,
    First,
    Previous,
    Next,
    Last,
    Delete,
    Go,
    OfferSave,
    Mission,
}
use PostAction::*;

#[derive(Default)]
pub(super) struct Post {
    topic: usize,
    selected: Option<u64>,
    acknowledged: u64,
    refresh_serial: u64,
    pressed_id: Option<u64>,
    pub action: Option<PostAction>,
}

impl Post {
    fn list<'a>(&self, mail: &'a Mailbox) -> impl DoubleEndedIterator<Item = &'a Letter> {
        let topic = self.topic;
        mail.letters
            .iter()
            .filter(move |m| topic == 0 || m.notice.topic() == topic)
    }

    pub fn current<'a>(&self, mail: &'a Mailbox) -> Option<(&'a Letter, usize, usize)> {
        let mut current = None;
        let mut last = None;
        let mut count = 0;
        for m in self.list(mail) {
            count += 1;
            last = Some(m);
            if Some(m.id) == self.selected {
                current = Some((m, count));
            }
        }
        let (m, at) = current.unwrap_or((last?, count));
        Some((m, at, count))
    }

    fn move_to(&mut self, action: PostAction, mail: &Mailbox) {
        let current = self.current(mail).map(|(m, _, _)| m.id);
        let id = match action {
            Filter(i) => {
                self.topic = i;
                self.list(mail).next_back()
            }
            First => self.list(mail).next(),
            Previous => self.list(mail).rev().find(|m| Some(m.id) < current),
            Next => self.list(mail).find(|m| Some(m.id) > current),
            Last => self.list(mail).next_back(),
            _ => return,
        };
        if id.is_some() || matches!(action, Filter(_)) {
            self.selected = id.map(|m| m.id);
        }
    }

    pub(super) fn topic(&self) -> usize {
        self.topic
    }

    pub(super) fn press(&mut self) {
        self.pressed_id = self.selected;
    }

    pub(super) fn release(&mut self, button: PostAction) {
        // A held click cannot be retargeted after the oldest letter
        // expires, or after keyboard navigation changes the selection.
        if !matches!(button, Delete | Go | OfferSave) || self.pressed_id == self.selected {
            self.action = Some(button);
        }
    }
}

const DELETE: usize = 1;
const GO: usize = 2;
const MISSION: usize = 4;
const SAVE: usize = 8;
impl Window {
    pub(super) fn post_buttons(&self, mut add: impl FnMut(Part, Rect, u8, usize)) {
        let button = Part::PostButton;
        add(Part::Info, self.rect(18, 236, 30, 32), 3, 504);
        for (i, icon) in [172, 12, 2, 10, 171].into_iter().enumerate() {
            let x = if i == 0 { 15 } else { 19 + 36 * i as i32 };
            add(button(Filter(i)), self.rect(x, 25, 36, 36), icon, 450 + i);
        }
        if self.page & MISSION != 0 {
            add(button(Mission), self.rect(201, 25, 36, 36), 61, 493);
        }
        for (i, action) in [First, Previous, Next, Last].into_iter().enumerate() {
            let x = 50 + 29 * i as i32;
            add(
                button(action),
                self.rect(x, 240, 28, 24),
                84 + i as u8,
                456 + i,
            );
        }
        if self.page & DELETE != 0 {
            add(button(Delete), self.rect(213, 240, 24, 24), 88, 461);
        }
        if self.page & SAVE != 0 {
            add(button(OfferSave), self.rect(189, 240, 24, 24), 156, 485);
        }
        if self.page & GO != 0 {
            add(button(Go), self.rect(189, 240, 24, 24), 89, 460);
        }
    }
}

impl Interface {
    pub(super) fn refresh_post(&mut self, run: &Replay) {
        let Some(win) = self.desktop.stack.iter_mut().find_map(|p| match p {
            Pane::Settings(w) if w.view == View::Post => Some(w),
            _ => None,
        }) else {
            return;
        };
        let Some(l) = run.logistics() else { return };
        let post = &mut self.desktop.post;
        let mail = l.mailbox();
        // POSTWIN::Update returns an empty filtered view to All on arrival.
        if post.refresh_serial != mail.serial() && post.selected.is_none() {
            post.topic = 0;
        }
        post.refresh_serial = mail.serial();
        let current = post.current(mail).map(|(m, _, _)| m);
        post.selected = current.map(|m| m.id);
        win.page = match current {
            Some(m) if m.at.is_some() => DELETE | GO,
            Some(m) if matches!(m.notice, crate::logistics::mail::Notice::SaveDue { .. }) => {
                DELETE | SAVE
            }
            Some(_) => DELETE,
            None => 0,
        };
        if run
            .campaign()
            .is_some_and(|c| !c.world_mode() && c.chapter() != 0)
        {
            win.page |= MISSION;
        }
    }

    pub(super) fn toggle_post(&mut self, run: &Replay) {
        let reopen = !self
            .desktop
            .stack
            .iter()
            .any(|w| w.settings().is_some_and(|s| s.view == View::Post));
        if reopen {
            self.desktop.post = Post::default();
        }
        self.desktop.toggle(View::Post, &self.art);
        self.refresh_post(run);
    }

    /// The indicator is a high-water mark. A letter arriving after this
    /// command has been stamped must not be acknowledged by accident.
    pub fn read_post(&mut self, run: &Replay) -> Option<Command> {
        if !self.desktop.stack.iter().any(|p| {
            p.settings()
                .is_some_and(|s| s.view == View::Post && !s.folded)
        }) {
            return None;
        }
        let mail = run.logistics()?.mailbox();
        if mail.fresh() && self.desktop.post.acknowledged < mail.serial() {
            self.desktop.post.acknowledged = mail.serial();
            return Some(Command::Manage(Manage::ReadMail(mail.serial())));
        }
        None
    }

    pub(super) fn post_action(
        &mut self,
        action: PostAction,
        run: &Replay,
        camera: &mut Camera,
        paused: bool,
    ) -> Option<Command> {
        let mail = run.logistics()?.mailbox();
        match action {
            Toggle if !paused => self.toggle_post(run),
            Go => self.goto(run, camera, self.desktop.post.current(mail)?.0.at?),
            OfferSave if !paused => self.desktop.request = Some(HostRequest::Files(FileMode::Save)),
            Delete if !paused => {
                let id = self.desktop.post.current(mail)?.0.id;
                return Some(Command::Manage(Manage::DeleteMail(id)));
            }
            Mission => {
                if run
                    .campaign()
                    .and_then(|c| c.briefing())
                    .is_some_and(|(_, hint)| !hint.is_empty())
                {
                    self.desktop.toggle(View::Mission, &self.art);
                }
            }
            _ => self.desktop.post.move_to(action, mail),
        }
        self.refresh_post(run);
        None
    }

    pub fn post_key(
        &mut self,
        key: Key,
        paused: bool,
        run: &Replay,
        camera: &mut Camera,
    ) -> Option<Option<Command>> {
        if self.desktop.modal() {
            return None;
        }
        if matches!(key, Key::N | Key::NumPad4) {
            if !paused {
                self.toggle_post(run);
            }
            return Some(None);
        }
        let window = self.desktop.front()?;
        if window.folded {
            return None;
        }
        if window.view == View::Mission
            && matches!(key, Key::Enter | Key::NumPadEnter | Key::Escape)
        {
            self.dismiss();
            return Some(None);
        }
        if window.view != View::Post {
            return None;
        }
        let action = match key {
            Key::Delete => Delete,
            Key::Enter | Key::NumPadEnter | Key::G => Go,
            Key::RightBracket | Key::NumPadPlus => Next,
            Key::Slash | Key::NumPadMinus => Previous,
            _ => return None,
        };
        Some(self.post_action(action, run, camera, paused))
    }
}
