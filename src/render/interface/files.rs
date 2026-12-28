//! Gold SAVEWIN. Coordinates are relative to the frame, including the title.
use super::{Point, Rect, Resolution};

pub const SLOT_COUNT: usize = 10;
pub const AUTO_SLOT: usize = SLOT_COUNT;
pub const ENTRY_COUNT: usize = SLOT_COUNT + 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileMode {
    Save,
    Load,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Interval {
    #[default]
    Off,
    Minutes15,
    Minutes30,
    Minutes60,
    Minutes120,
}

impl Interval {
    pub const ALL: [Self; 5] = [
        Self::Off,
        Self::Minutes15,
        Self::Minutes30,
        Self::Minutes60,
        Self::Minutes120,
    ];

    pub fn minutes(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::Minutes15 => 15,
            Self::Minutes30 => 30,
            Self::Minutes60 => 60,
            Self::Minutes120 => 120,
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub enum FileEntry {
    #[default]
    Empty,
    // Gold glyph codes, including the map name from the WLD header.
    Saved(Vec<u8>),
    Damaged,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileAction {
    Use(usize),
    SetInterval(Interval),
    Cancel,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Part {
    Row(usize),
    Interval(Interval),
    Cancel,
    Close,
    Roll,
    Title,
}

pub struct FileDialog {
    size: Resolution,
    pub mode: FileMode,
    pub interval: Interval,
    pub entries: [FileEntry; ENTRY_COUNT],
    pub message: String,
    pub waiting: bool,
    pub(super) area: Rect,
    pub(super) pressed: Option<Part>,
    pub(super) focus: Option<usize>,
    drag: Option<Point>,
    // On release CONTROL::Event returns to passive until the next entry.
    released: Option<Part>,
}

impl FileMode {
    fn height(self) -> i32 {
        if self == Self::Save {
            340
        } else {
            320
        }
    }
}

impl FileDialog {
    pub fn new(mode: FileMode, entries: [FileEntry; ENTRY_COUNT], interval: Interval) -> Self {
        let h = mode.height();
        let size = Resolution::default();
        Self {
            mode,
            entries,
            interval,
            message: String::new(),
            waiting: false,
            size,
            area: Rect((size.w - 250) / 2, (size.h - h) / 2, 250, h),
            pressed: None,
            drag: None,
            focus: None,
            released: None,
        }
    }

    pub(super) fn on_screen(mut self, size: Resolution) -> Self {
        self.size = size;
        self.area.0 = (size.w - self.area.2) / 2;
        self.area.1 = (size.h - self.area.3) / 2;
        self
    }
    pub(super) fn folded(&self) -> bool {
        self.area.3 == 32
    }
    pub(super) fn rows(&self) -> usize {
        if self.mode == FileMode::Save {
            SLOT_COUNT
        } else {
            ENTRY_COUNT
        }
    }

    pub fn enabled(&self, i: usize) -> bool {
        i < self.rows()
            && (self.mode == FileMode::Save || !matches!(self.entries[i], FileEntry::Empty))
    }

    pub fn focused(&self) -> Option<usize> {
        self.focus
    }

    pub fn select(&mut self, i: usize) {
        self.focus = None;
        if !self.folded() && self.enabled(i) {
            self.focus = Some(i);
            self.message.clear();
        }
    }

    pub fn navigate(&mut self, up: bool) {
        let n = self.rows();
        let mut i = self.focus.unwrap_or(if up { 0 } else { n - 1 });
        for _ in 0..n {
            i = if up { (i + n - 1) % n } else { (i + 1) % n };
            if self.enabled(i) {
                self.select(i);
                break;
            }
        }
    }

    pub(super) fn rect(&self, part: Part) -> Rect {
        let rect = |x, y, w, h| self.area.offset(x, y, w, h);
        match part {
            Part::Row(i) => rect(16, 22 + 22 * i as i32, 218, 20),
            Part::Cancel => rect(
                20,
                if self.mode == FileMode::Save {
                    255
                } else {
                    275
                },
                210,
                20,
            ),
            Part::Interval(rate) => rect(25 + 40 * rate as i32, 300, 40, 20),
            Part::Title => rect(36, 1, 179, 20),
            Part::Close => rect(1, 1, 16, 16),
            Part::Roll => rect(233, 1, 16, 16),
        }
    }

    fn hit(&self, p: Point) -> Option<Part> {
        let over = |part: &Part| self.rect(*part).contains(p);
        let frame = [Part::Close, Part::Roll, Part::Title]
            .into_iter()
            .find(over);
        if frame.is_some() || self.folded() {
            return frame;
        }
        (0..self.rows())
            .filter(|&i| self.enabled(i))
            .map(Part::Row)
            .chain([Part::Cancel])
            .chain(
                Interval::ALL
                    .into_iter()
                    .filter(|_| self.mode == FileMode::Save)
                    .map(Part::Interval),
            )
            .find(over)
    }

    pub(super) fn state(&self, part: Part, mouse: Option<Point>) -> (bool, bool) {
        let over = mouse.is_some_and(|p| self.rect(part).contains(p));
        if let Some(held) = self.pressed {
            return (
                held == part && (over || part == Part::Title),
                held == part && !over,
            );
        }
        if let Some(i) = self.focus {
            return (false, part == Part::Row(i));
        }
        (false, over && self.released != Some(part))
    }

    pub(super) fn cancel_press(&mut self) {
        self.pressed = None;
        self.drag = None;
        self.released = None;
    }

    pub(super) fn input(
        &mut self,
        mouse: Option<Point>,
        moved: bool,
        down: bool,
        was_down: bool,
        cancel: bool,
    ) -> Option<FileAction> {
        if cancel && mouse.is_some_and(|p| self.area.contains(p)) {
            return Some(FileAction::Cancel);
        }
        if moved || (down && !was_down) {
            self.focus = None;
        }
        let hit = mouse.and_then(|p| self.hit(p));
        if hit != self.released {
            self.released = None;
        }
        if down && !was_down {
            self.pressed = hit;
            self.message.clear();
            if hit == Some(Part::Title) {
                self.drag = mouse.map(|(x, y)| (x - self.area.0, y - self.area.1));
            }
        }
        if let (Some((dx, dy)), Some((x, y))) = (self.drag, mouse) {
            self.area.0 = (x - dx).clamp(0, self.size.w - self.area.2);
            self.area.1 = (y - dy).clamp(0, self.size.h - self.area.3);
        }
        if down || !was_down {
            return None;
        }
        self.drag = None;
        let part = self.pressed.take()?;
        if hit != Some(part) {
            return None;
        }
        self.released = hit;
        match part {
            Part::Row(i) => Some(FileAction::Use(i)),
            Part::Cancel | Part::Close => Some(FileAction::Cancel),
            Part::Interval(rate) => Some(FileAction::SetInterval(rate)),
            Part::Roll => {
                self.area.3 = if self.folded() {
                    self.mode.height()
                } else {
                    32
                };
                self.area.1 = self.area.1.min(self.size.h - self.area.3);
                None
            }
            Part::Title => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn click(dialog: &mut FileDialog, part: Part) -> Option<FileAction> {
        let p = Some(dialog.rect(part).center());
        assert_eq!(dialog.input(p, true, true, false, false), None);
        dialog.input(p, false, false, true, false)
    }

    #[test]
    fn ten_direct_buttons_and_a_load_only_eleventh_entry() {
        let entries = std::array::from_fn(|_| FileEntry::Empty);
        let mut d = FileDialog::new(FileMode::Save, entries, Interval::Off);
        assert!(matches!(d.area, Rect(387, 214, 250, 340)));
        assert_eq!(d.focused(), None);
        for i in 0..10 {
            let Rect(x, y, w, h) = d.rect(Part::Row(i));
            assert_eq!((x, y, w, h), (403, 236 + 22 * i as i32, 218, 20));
            assert_eq!(click(&mut d, Part::Row(i)), Some(FileAction::Use(i)));
        }
        assert!(!d.enabled(AUTO_SLOT));
        for rate in Interval::ALL {
            assert_eq!(
                click(&mut d, Part::Interval(rate)),
                Some(FileAction::SetInterval(rate))
            );
        }
        assert_eq!(click(&mut d, Part::Cancel), Some(FileAction::Cancel));
        let mut load = FileDialog::new(FileMode::Load, d.entries, Interval::Off);
        assert!(matches!(load.area, Rect(387, 224, 250, 320)));
        for i in 0..ENTRY_COUNT {
            assert_eq!(click(&mut load, Part::Row(i)), None);
        }
        load.entries[AUTO_SLOT] = FileEntry::Saved(Vec::new());
        assert_eq!(
            click(&mut load, Part::Row(AUTO_SLOT)),
            Some(FileAction::Use(10))
        );
        assert_eq!(click(&mut load, Part::Cancel), Some(FileAction::Cancel));
    }

    #[test]
    fn right_press_dismisses_without_accepting_held_row_or_stray_release() {
        let mut d = FileDialog::new(FileMode::Save, Default::default(), Interval::Off);
        let a = Some(d.rect(Part::Row(2)).center());
        let b = Some(d.rect(Part::Row(3)).center());
        assert_eq!(d.input(a, true, true, false, false), None);
        assert_eq!(d.input(b, true, false, true, false), None);
        assert_eq!(d.input(a, true, false, true, false), None);
        assert_eq!(d.input(Some((10, 20)), true, false, false, true), None);
        assert_eq!(d.input(a, true, true, false, false), None);
        assert_eq!(
            d.input(a, false, true, true, true),
            Some(FileAction::Cancel)
        );
    }

    #[test]
    fn dragging_and_rolling_are_local_and_cancel_does_not_use_a_slot() {
        let mut d = FileDialog::new(FileMode::Save, Default::default(), Interval::Off);
        let (x, y) = d.rect(Part::Title).center();
        d.input(Some((x, y)), true, true, false, false);
        d.input(Some((x - 20, y + 7)), true, false, true, false);
        assert_eq!((d.area.0, d.area.1), (367, 221));
        assert_eq!(click(&mut d, Part::Roll), None);
        assert!(d.folded());
        assert_eq!(click(&mut d, Part::Row(0)), None);
        d.navigate(false);
        assert_eq!(d.focused(), None);
        assert_eq!(click(&mut d, Part::Roll), None);
        assert!(!d.folded());
        assert_eq!(click(&mut d, Part::Close), Some(FileAction::Cancel));
    }
}
