//! Window pictures are keyed by the live control, independent of IO numbers.
//! The two atlases both use 24-pixel cells in eight columns.
use super::super::{context::Shared, mail::PostAction, options::Control};
use super::*;
use crate::assets::visual::{construction::Control as Tool, hud::Role};
use crate::logistics::{Job, Material, Policy, PriorityGroup, StockItem};

// Supplied windows.json order. Cell 31 is the unused alternate victory.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
enum Glyph {
    Keyboard,
    Manual,
    Load,
    Save,
    Songbird,
    Horn,
    Reset,
    Ledger,
    Food,
    ToolBundle,
    Arms,
    Demolish,
    ExportMode,
    StopMode,
    ApplyPage,
    Expedition,
    Land,
    Buildings,
    Population,
    Goods,
    Strength,
    Coins,
    Productivity,
    Victories,
    LowerRank,
    HigherRank,
    Defence,
    Attack,
    Interior,
    Middle,
    Frontier,
    Minus = 32,
    Plus,
    MinusMark,
    PlusMark,
    Mute,
    Info,
    First,
    Up,
    Down,
    Last,
    Left,
    Right,
    Confirm,
    Cancel,
    PageUp,
    PageDown,
}

use Glyph::*;

impl Glyph {
    // Cut out the original padded bitmap, including the transparent pixels
    // around its ink. The illustrations use the entire 24-pixel cell.
    fn side(self) -> i32 {
        match self {
            Minus | Plus | PageUp | PageDown => 17,
            MinusMark | PlusMark => 11,
            Mute | Info | Confirm | Cancel => 21,
            First | Up | Down | Last => 15,
            Left | Right => 13,
            _ => 24,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Picture {
    Window(Glyph),
    Stock(StockItem),
    Reuse(Role),
    Activity(Tool),
}

use Picture::*;

fn ware(m: Material) -> Picture {
    Stock(StockItem::Ware(m))
}

fn product(group: usize) -> Picture {
    use Material::*;
    [
        ware(Log),
        ware(Board),
        ware(Stone),
        Window(Food),
        ware(Water),
        ware(Beer),
        ware(Coal),
        ware(Ore),
        ware(Gold),
        ware(Iron),
        ware(Coin),
        Window(ToolBundle),
        Window(Arms),
        ware(Boat),
    ][group]
}

fn distribution(group: PriorityGroup) -> Picture {
    match group {
        PriorityGroup::Food => Window(Food),
        PriorityGroup::Grain => ware(Material::Grain),
        PriorityGroup::Iron => ware(Material::Iron),
        PriorityGroup::Coal => ware(Material::Coal),
        PriorityGroup::Boards => ware(Material::Board),
        PriorityGroup::Water => ware(Material::Water),
        PriorityGroup::Tools => Window(ToolBundle),
    }
}

fn military(row: usize, up: bool) -> Picture {
    match row {
        0 => Stock(StockItem::Worker(if up {
            Job::Private
        } else {
            Job::Helper
        })),
        1 => Window(if up { HigherRank } else { LowerRank }),
        _ => Window([Defence, Attack, Interior, Middle, Frontier][row - 2]),
    }
}

fn sign(up: bool) -> Glyph {
    if up {
        Plus
    } else {
        Minus
    }
}

fn control(action: Control, audio: AudioSettings) -> Option<(Picture, Option<Glyph>)> {
    let glyph = match action {
        Control::Open(View::Document(0)) => Keyboard,
        Control::Open(View::Document(1)) => Manual,
        Control::Files(FileMode::Load) => Load,
        Control::Files(FileMode::Save) => Save,
        Control::Effects => return Some((Window(Songbird), (!audio.effects).then_some(Mute))),
        Control::Music => return Some((Window(Horn), (audio.track == 0).then_some(Mute))),
        Control::Volume { up, .. } => {
            if up {
                Right
            } else {
                Left
            }
        }
        Control::Scroll(-12) => PageUp,
        Control::Scroll(-2) => Up,
        Control::Scroll(2) => Down,
        Control::Scroll(12) => PageDown,
        Control::Confirm => Confirm,
        Control::Cancel => Cancel,
        _ => return None,
    };
    Some((Window(glyph), None))
}

fn settings_picture(
    view: View,
    part: Part,
    order: Option<&[u8]>,
    audio: AudioSettings,
) -> Option<(Picture, Option<Glyph>)> {
    let picture = match part {
        Part::Control(action) => return control(action, audio),
        Part::Info => Window(Info),
        Part::Reset => Window(Reset),
        Part::InventoryPage => Window(Ledger),
        Part::ClearGraph => Reuse(Role::Bin),
        Part::Metric(i) => Window(
            [
                Land,
                Buildings,
                Population,
                Goods,
                Strength,
                Coins,
                Productivity,
                Victories,
            ][i],
        ),
        Part::Product(i) => product(i),
        Part::Tab(i) if view == View::Transport => product(usize::from(order?[i])),
        Part::Tab(i) if view == View::Goods => distribution(PriorityGroup::GOODS[i]),
        Part::Shift(i) => Window([First, Up, Down, Last][usize::from(i)]),
        Part::Step(row, up) => {
            let base = match view {
                View::Military => military(row, up),
                View::Tools => ware(Material::TOOLS[row]),
                View::Goods => return Some((Window(sign(up)), None)),
                _ => return None,
            };
            return Some((base, Some(if up { PlusMark } else { MinusMark })));
        }
        Part::PostButton(PostAction::OfferSave) => Window(Save),
        _ => return None,
    };
    Some((picture, None))
}

// Activity numbers overlap both other windows and each other. In
// particular 52 is a road tab but places a flag on the action row.
fn activity_picture(page: Page, icon: Icon, action: &Action) -> Option<Picture> {
    use crate::logistics::campaign::Order;
    use Action::{Issue, Page as Open};
    use Icon::{Io, Tab};
    let tool = match (icon, action) {
        (Tab(0, _), Open(Page::Build(_))) => return Some(Reuse(Role::Aid)),
        (Tab(49, _), Open(Page::Build(Size::Small))) => Tool::Small,
        (Tab(50, _), Open(Page::Build(Size::Medium))) => Tool::Medium,
        (Tab(51, _), Open(Page::Build(Size::Large))) => Tool::Large,
        (Tab(58, _), Open(Page::Build(Size::Mine))) => Tool::Mine,
        (Tab(27, _), Open(Page::Place)) => Tool::Flag,
        (Tab(52, _), Open(Page::Roads)) => Tool::Trail,
        (Tab(1, _), Open(Page::Dig)) => Tool::RemoveRoad,
        (Tab(18, _), Open(Page::Display)) | (Io(90), Action::Observe) => Tool::Compass,
        (
            Io(id @ (52 | 76)),
            Issue(Command::Build {
                edit: Edit::Place(_) | Edit::Finish,
                ..
            }),
        ) => {
            if id == 76 {
                Tool::Landing
            } else {
                Tool::Flag
            }
        }
        (
            Io(47),
            Issue(Command::Build {
                edit: Edit::Begin(_, Kind::Land),
                ..
            }),
        ) => Tool::Trail,
        (
            Io(77),
            Issue(Command::Build {
                edit: Edit::Begin(_, Kind::Water),
                ..
            }),
        ) => Tool::Boat,
        (
            Io(92),
            Issue(Command::Build {
                edit: Edit::Cancel, ..
            }),
        ) => Tool::Cancel,
        (
            Io(14),
            Issue(Command::Build {
                edit: Edit::RemoveRoad(_),
                ..
            }),
        ) => Tool::RemoveRoad,
        (Io(100), _) if page == Page::Roads => Tool::RemoveFlag,
        (Io(2), Issue(Command::Campaign(Order::Survey(_)))) => {
            return Some(Stock(StockItem::Worker(Job::Geologist)))
        }
        (Io(78), Issue(Command::Campaign(Order::Scout(_)))) => {
            return Some(Stock(StockItem::Worker(Job::Scout)))
        }
        _ => return None,
    };
    Some(Activity(tool))
}

fn shared_picture(shared: Shared) -> Picture {
    match shared {
        Shared::Go => Reuse(Role::Go),
        Shared::Help => Window(Info),
        Shared::Demolish => Window(Demolish),
        Shared::Page => Window(Ledger),
        Shared::Export => Window(ExportMode),
        Shared::Stop => Window(StopMode),
        Shared::Apply => Window(ApplyPage),
        Shared::Expedition => Window(Expedition),
        Shared::ProductionEnabled | Shared::ProductionStopped => Window(Productivity),
        Shared::ShipMode => Window(Expedition),
        Shared::BoatMode => ware(Material::Boat),
        Shared::Confirm => Window(Confirm),
        Shared::Cancel => Window(Cancel),
        Shared::Decrease => Window(Minus),
        Shared::Increase => Window(Plus),
        Shared::Weak => Window(LowerRank),
        Shared::Strong => Window(HigherRank),
    }
}

impl Desk<'_> {
    pub(super) fn window_icons(&self) -> bool {
        self.skin().is_some()
            && self
                .ui
                .art
                .theme
                .hud
                .as_ref()
                .is_some_and(|h| h.window_icons(24).is_some())
    }

    // Only the face belongs to the logical layer. Fit the source and its
    // mark in logical pixels, then sample each at the final pixel density.
    fn picture(&mut self, picture: Picture, r: Rect) {
        let hud = self.ui.art.theme.hud.as_ref().unwrap();
        let size = self.stock_size();
        let area = self.ui.layout.physical(r);
        let out = area.2.min(area.3).max(1) as usize;
        let (role, cell, side) = match picture {
            Window(glyph) => (
                hud.window_icons(size).unwrap(),
                glyph as usize,
                glyph.side(),
            ),
            Stock(item) => (hud.stock(size).unwrap(), skin::stock_index(item), 24),
            Reuse(role) => return self.illustration(role, r),
            Activity(key) => (
                Role::Activity(key, out.div_ceil(32).min(3)),
                key as usize,
                32,
            ),
        };
        let image = self.atlas_cell(role, cell, side as usize, out, false);
        self.detail(role, image, area);
    }

    fn draw_picture(&mut self, base: Picture, overlay: Option<Glyph>, r: Rect, down: bool) {
        let y = i32::from(down);
        if let Some(mark @ (MinusMark | PlusMark)) = overlay {
            // 26 x 26, with both images inside the bevel even when held.
            self.picture(base, r.offset(2, 2 + y, 18, 18));
            self.picture(Window(mark), r.offset(13, 13 + y, 11, 11));
            return;
        }
        let center = |side: i32| {
            let w = side.min(r.2 - 4).min(r.3 - 4);
            r.offset((r.2 - w + 1) / 2, (r.3 - w + 1) / 2 + y, w, w)
        };
        let side = match base {
            Window(g) if g.side() < 24 => g.side(),
            _ => 32,
        };
        self.picture(base, center(side));
        if overlay == Some(Mute) {
            self.picture(Window(Mute), center(Mute.side()));
        }
    }

    pub(super) fn activity_icon(
        &mut self,
        page: Page,
        icon: Icon,
        action: &Action,
        r: Rect,
        down: bool,
    ) -> bool {
        if self.ui.construction().is_none() {
            return false;
        }
        let Some(picture) = activity_picture(page, icon, action) else {
            return false;
        };
        if matches!(picture, Stock(_)) && !self.stock_art() {
            return false;
        }
        self.draw_picture(picture, None, r, down);
        true
    }

    pub(super) fn settings_icon(
        &mut self,
        view: View,
        part: Part,
        order: Option<&[u8]>,
        r: Rect,
        down: bool,
    ) -> bool {
        if !self.window_icons() {
            return false;
        }
        let Some((base, overlay)) = settings_picture(view, part, order, self.ui.audio()) else {
            return false;
        };
        self.draw_picture(base, overlay, r, down);
        true
    }

    pub(super) fn shared_icon(&mut self, shared: Shared, r: Rect, down: bool) {
        self.draw_picture(shared_picture(shared), None, r, down);
        if shared == Shared::ProductionStopped {
            self.stop_mark(r, down);
        }
    }

    pub(super) fn coin_delivery_icon(&mut self, on: bool, r: Rect, down: bool) {
        self.draw_picture(ware(Material::Coin), None, r, down);
        if !on {
            self.stop_mark(r, down);
        }
    }

    // Only the mark is shared with inventory. Its policy is unrelated.
    fn stop_mark(&mut self, r: Rect, down: bool) {
        let (x, y) = r.center();
        self.stock_badge(Policy::Stop, (x, y + i32::from(down)));
    }

    pub(super) fn step_symbol(&mut self, up: bool, r: Rect, down: bool) {
        self.draw_picture(Window(sign(up)), None, r, down);
    }

    pub(super) fn arrow_symbol(&mut self, next: bool, r: Rect, down: bool) {
        self.draw_picture(Window(if next { Right } else { Left }), None, r, down);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipyard_mode_and_production_have_independent_pictures() {
        for (key, id, picture) in [
            (Shared::ShipMode, 200, Window(Expedition)),
            (Shared::BoatMode, 201, ware(Material::Boat)),
            (Shared::ProductionEnabled, 178, Window(Productivity)),
            (Shared::ProductionStopped, 179, Window(Productivity)),
        ] {
            assert_eq!(key as u8, id);
            assert!(shared_picture(key) == picture);
        }
    }

    #[test]
    fn documents_and_audio_follow_the_control_and_host_state() {
        let mut audio = AudioSettings {
            music_volume: 0,
            fx_volume: 0,
            ..Default::default()
        };
        for (index, key) in [Keyboard, Manual].into_iter().enumerate() {
            assert!(
                control(Control::Open(View::Document(index)), audio) == Some((Window(key), None))
            );
        }
        for effects in [false, true] {
            for track in [0, 1, 14] {
                audio.effects = effects;
                audio.track = track;
                assert!(
                    control(Control::Effects, audio)
                        == Some((Window(Songbird), (!effects).then_some(Mute)))
                );
                assert!(
                    control(Control::Music, audio)
                        == Some((Window(Horn), (track == 0).then_some(Mute)))
                );
            }
        }
        for (delta, key) in [(-12, PageUp), (-2, Up), (2, Down), (12, PageDown)] {
            assert!(control(Control::Scroll(delta), audio) == Some((Window(key), None)));
        }
    }

    #[test]
    fn step_pairs_use_live_row_identity_and_separate_marks() {
        let step = |view, i, up| {
            settings_picture(view, Part::Step(i, up), None, AudioSettings::default()).unwrap()
        };
        for up in [false, true] {
            let mark = Some(if up { PlusMark } else { MinusMark });
            assert!(step(View::Goods, 0, up) == (Window(sign(up)), None));
            for (i, &m) in Material::TOOLS.iter().enumerate() {
                assert!(step(View::Tools, i, up) == (ware(m), mark));
            }
            for (i, key) in [
                Stock(StockItem::Worker(if up {
                    Job::Private
                } else {
                    Job::Helper
                })),
                Window(if up { HigherRank } else { LowerRank }),
                Window(Defence),
                Window(Attack),
                Window(Interior),
                Window(Middle),
                Window(Frontier),
            ]
            .into_iter()
            .enumerate()
            {
                assert!(step(View::Military, i, up) == (key, mark));
            }
        }
    }

    #[test]
    fn transport_uses_the_same_goods_as_merchandise_after_a_move() {
        let mut order = std::array::from_fn::<_, 14, _>(|i| i as u8);
        let audio = AudioSettings::default();
        for _ in 0..14 {
            for (position, &group) in order.iter().enumerate() {
                let key = usize::from(group);
                let transport =
                    settings_picture(View::Transport, Part::Tab(position), Some(&order), audio)
                        .unwrap();
                let chart =
                    settings_picture(View::Production, Part::Product(key), None, audio).unwrap();
                assert!(transport == chart);
                match key {
                    3 => assert!(transport.0 == Window(Food)),
                    11 => assert!(transport.0 == Window(ToolBundle)),
                    12 => assert!(transport.0 == Window(Arms)),
                    _ => {
                        let material = match key {
                            0..=2 => key,
                            4..=10 => key + 5,
                            13 => 30,
                            _ => unreachable!(),
                        };
                        assert!(transport.0 == ware(Material::ALL[material]));
                    }
                }
            }
            order.rotate_right(1);
        }
        assert!(distribution(PriorityGroup::Boards) == ware(Material::Board));
        assert_eq!(Victories as usize, 23);
        assert_eq!(Minus as usize, 32);
        assert_eq!(PageDown as usize, 47);
    }
}
