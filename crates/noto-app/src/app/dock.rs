//! 编辑区下方和右侧的辅助栏：停靠面板的展开、最大化、位置和动画，以及标题行的按钮。
//!
//! 辅助栏只放辅助标签（大纲、搜索、书签等，见 [`crate::app::AuxTab`]）。两侧各有一个停靠面板：
//! 默认面板在编辑区下方，另一侧在右侧；标签所在的一侧见 [`App::aux_tab_dock`]。

use super::animation::{Clock, SIDEBAR_ANIMATION};
use super::*;
use cpui_render::Rect;
use crate::theme::{TAB_HEIGHT, TOP_BAR, TOP_BAR_END};

/// 面板在下面时的默认高度（逻辑像素，含标签栏）。
pub(crate) const DEFAULT_HEIGHT: f32 = 242.0;
/// 面板在下面时的最矮高度（逻辑像素，含标签栏）：标签栏加几行。
pub(crate) const MIN_HEIGHT: f32 = 96.0;
/// 在下面拖高面板时给编辑区至少留的高度（逻辑像素）。
pub(crate) const EDITOR_MIN: f32 = 120.0;
/// 面板在编辑区右边时的默认宽度（逻辑像素，取自调参）。
pub(crate) const DEFAULT_WIDTH: f32 = 480.0;
/// 面板在编辑区右边时的最窄宽度（逻辑像素）：再窄时一行放不下几个字。
pub(crate) const MIN_WIDTH: f32 = 280.0;
/// 面板在右边时至少给编辑区留的宽度（逻辑像素，取自调参）。
pub(crate) const EDITOR_MIN_WIDTH: f32 = 360.0;
/// 面板在下面时标签栏的高度（逻辑像素）：`TAB_HEIGHT` 上下各留 5。
const HEADER: f32 = TAB_HEIGHT + 10.0;

/// 停靠面板相对于默认位置的归属。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dock {
    /// 停靠在默认位置（编辑区下方）的面板。
    #[default]
    Primary,
    /// 停靠在默认位置另一侧（编辑区右侧）的面板。
    Other,
}

impl Dock {
    /// 两个停靠面板，按默认面板在前的顺序排列。
    pub(crate) const ALL: [Self; 2] = [Self::Primary, Self::Other];

    /// 返回另一侧的停靠面板。
    pub(crate) fn opposite(self) -> Self {
        match self {
            Self::Primary => Self::Other,
            Self::Other => Self::Primary,
        }
    }
}

/// 一个停靠面板的展开状态、最大化状态及其动画。
#[derive(Default)]
pub(crate) struct DockState {
    /// 面板开着。
    pub open: bool,
    /// 最大化：面板铺满编辑区一栏，编辑区和另一侧面板不占地方。随现场保存。
    pub maximized: bool,
    /// 出现、收起的动画。
    pub motion: Option<PanelMotion>,
    /// 最大化、还原的过渡：面板在平常的大小和整栏之间伸缩。
    pub grow: Option<Clock>,
}

impl DockState {
    /// 面板铺满编辑区一栏的程度：0 是平常的大小，1 是铺满。最大化、还原时随时钟过渡。
    pub(in crate::app) fn fill(&self) -> f32 {
        match self.grow {
            Some(clock) if self.maximized => clock.progress(),
            Some(clock) => 1.0 - clock.progress(),
            None if self.maximized => 1.0,
            None => 0.0,
        }
    }
}

/// 面板出现、收起、换位置的动画（见 [`App::dock_shown`]）。
///
/// 动画里面板一直是原来的大小，只是滑出、滑进窗口边上（下面的滑到状态栏后面，右边的滑出
/// 窗口）。
#[derive(Clone, Copy)]
pub(crate) struct PanelMotion {
    /// 开始时露出的比例。
    from: f32,
    /// 动画的时钟。
    pub clock: Clock,
}

/// 两个停靠面板的状态。
#[derive(Default)]
pub(crate) struct Docks {
    /// 默认位置（编辑区下方）的停靠面板状态。
    pub primary: DockState,
    /// 另一侧（编辑区右侧）的停靠面板状态。
    pub other: DockState,
    /// 面板在编辑区下面时的高度（逻辑像素，含标签栏）。0 表示还没打开过，用默认值。
    pub height: f32,
    /// 面板在编辑区右边时的宽度（逻辑像素）。0 表示还没拖过，用默认值。
    pub width: f32,
    /// 测试里没有窗口、没有时钟：设置后面板的动画都停在这一时刻。
    #[cfg(test)]
    pub frozen: Option<Duration>,
}

impl Docks {
    /// 读取指定面板的展开、最大化和动画状态。
    pub(crate) fn dock(&self, dock: Dock) -> &DockState {
        match dock {
            Dock::Primary => &self.primary,
            Dock::Other => &self.other,
        }
    }

    /// 返回指定面板状态的可变引用。
    pub(in crate::app) fn dock_mut(&mut self, dock: Dock) -> &mut DockState {
        match dock {
            Dock::Primary => &mut self.primary,
            Dock::Other => &mut self.other,
        }
    }

    /// 正在最大化、还原或以最大尺寸滑出的面板暂时独占编辑区一栏。
    pub(in crate::app) fn fullscreen_dock(&self) -> Option<Dock> {
        Dock::ALL.into_iter().find(|&dock| {
            let state = self.dock(dock);
            (state.open || state.motion.is_some()) && (state.maximized || state.grow.is_some())
        })
    }

    /// 面板是否展开且未被占满编辑区一栏的另一侧面板隐藏。
    pub(crate) fn dock_visible(&self, dock: Dock) -> bool {
        self.dock(dock).open && self.fullscreen_dock().is_none_or(|full| full == dock)
    }
}

/// 面板标签栏上的按钮和辅助标签，绘制时记下位置，点击和悬停时按它判定目标。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PanelHit {
    /// 辅助标签：大纲或结果标签（见 [`crate::app::AuxTab`]）。
    AuxTab(crate::app::AuxTab),
    /// 辅助标签的关闭按钮：大纲放回文件树下方，结果标签关掉。
    AuxClose(crate::app::AuxTab),
    /// 显示「搜索」标签时的「在对话框中打开」。
    SearchDialog,
    /// 显示大纲标签时的「全部展开」「全部折叠」。
    OutlineFold,
    /// 把面板挪到编辑区右边，或者挪回下面；显示辅助标签时把辅助标签整体移到另一个面板。
    Position,
    /// 最大化面板，或者还原。
    Maximize,
    /// 收起标签栏所在的停靠面板。
    Hide,
}

/// 面板标签栏的高度（逻辑像素）：`card` 从顶栏那一行开始时（面板在右边）用 `TOP_BAR`，
/// 使面板标签和文件标签排在同一行；面板在下面时用 `HEADER`。
pub(crate) fn header_height(card: Rect) -> f32 {
    if card.y < TOP_BAR_END {
        TOP_BAR
    } else {
        HEADER
    }
}

/// 第一个标签离面板左边的距离（逻辑像素），与标签上下的留白相同。
pub(crate) fn tab_inset(card: Rect) -> f32 {
    (header_height(card) - TAB_HEIGHT) / 2.0
}

impl App {
    /// 指定面板的停靠位置是否在编辑区右边。
    pub(crate) fn dock_right(&self, dock: Dock) -> bool {
        dock == Dock::Other
    }

    /// 返回指定停靠面板的卡片，包含标签栏。未排入布局时为空矩形。
    pub(crate) fn dock_card(&self, dock: Dock) -> Rect {
        match dock {
            Dock::Primary => self.layout.dock,
            Dock::Other => self.layout.other_dock,
        }
    }

    /// 返回卡片包含逻辑坐标 `(x, y)` 的停靠面板，未命中时为 `None`。
    pub(crate) fn dock_at(&self, x: f32, y: f32) -> Option<Dock> {
        Dock::ALL
            .into_iter()
            .find(|&dock| self.dock_card(dock).contains(x, y))
    }

    /// 面板露出的比例（0 到 1）。
    pub(in crate::app) fn dock_shown(&self, dock: Dock) -> (f32, bool) {
        let right = self.dock_right(dock);
        let state = self.docks.dock(dock);
        let target = if state.open { 1.0 } else { 0.0 };
        let Some(motion) = state.motion else {
            return (target, right);
        };
        (motion.clock.between(motion.from, target), right)
    }

    fn panel_clock(&mut self, duration: Duration) -> Option<Clock> {
        #[cfg(test)]
        if let Some(at) = self.docks.frozen {
            return Some(Clock::frozen(at, duration));
        }
        self.clock(duration)
    }

    /// 显示或收起默认面板，带动画。收起时，面板内的焦点回到编辑区。
    #[cfg(test)]
    pub(in crate::app) fn set_primary_dock_open(&mut self, open: bool) {
        self.set_dock_open(Dock::Primary, open);
    }

    /// 显示或收起指定面板，带动画。收起时，面板内的焦点回到编辑区。
    ///
    /// 只改面板，不关标签。
    pub(in crate::app) fn set_dock_open(&mut self, dock: Dock, open: bool) {
        if open == self.docks.dock(dock).open {
            return;
        }
        let from = self.dock_shown(dock).0;
        let aux_focus = self.focus_in_docked_search()
            || (self.focus == Focus::Outline && self.outline_docked());
        if !open && self.shown_aux_tab_in(dock).is_some() && aux_focus {
            self.focus = Focus::Editor;
        }
        self.docks.dock_mut(dock).open = open;
        self.docks.dock_mut(dock).motion =
            self.panel_clock(SIDEBAR_ANIMATION)
                .map(|clock| PanelMotion { from, clock });
    }

    /// 面板 `dock` 里有东西可显示：辅助标签。
    pub(in crate::app) fn dock_in_use(&self, dock: Dock) -> bool {
        self.has_aux_tabs_in(dock)
    }

    /// 收起空了的面板（见 [`Self::dock_in_use`]），清掉开着和最大化的记录，存下来也是收着；
    /// `animate` 为假时直接收好，不播动画。最后一个标签离开面板时和恢复现场之后调用。
    pub(in crate::app) fn collapse_empty_docks(&mut self, animate: bool) {
        for dock in Dock::ALL {
            if self.dock_in_use(dock) {
                continue;
            }
            self.set_dock_open(dock, false);
            let state = self.docks.dock_mut(dock);
            state.maximized = false;
            state.grow = None;
            if !animate {
                state.motion = None;
            }
        }
    }

    /// 收起面板 `dock`（标题行的「收起」按钮）。
    pub(in crate::app) fn collapse_dock(&mut self, dock: Dock) {
        self.set_dock_open(dock, false);
        self.reset_blink();
        self.relayout();
        self.request_redraw();
    }

    /// 打开面板时让出被另一面板占用的编辑区一栏。
    pub(in crate::app) fn reveal_dock(&mut self, dock: Dock) {
        if self.docks.fullscreen_dock() == Some(dock.opposite()) {
            let other = self.docks.dock_mut(dock.opposite());
            other.maximized = false;
            other.grow = None;
        }
    }

    /// 最大化或还原面板 `dock`（标题行的按钮）。
    pub(in crate::app) fn toggle_dock_maximized(&mut self, dock: Dock) {
        let maximized = !self.docks.dock(dock).maximized;
        self.set_dock_maximized(dock, maximized);
        if maximized {
            self.focus_maximized_dock(dock);
        }
        self.reset_blink();
        self.relayout();
        self.request_redraw();
    }

    /// 最大化面板 `dock` 后焦点放进其中显示的辅助标签。
    pub(in crate::app) fn focus_maximized_dock(&mut self, dock: Dock) {
        match self.shown_aux_tab_in(dock) {
            Some(crate::app::AuxTab::Result(_)) => self.focus = Focus::SearchDock,
            Some(crate::app::AuxTab::Outline) => self.focus = Focus::Outline,
            None => {}
        }
    }

    /// 设置最大化状态并开始过渡：面板在平常大小和整栏之间伸缩，方向由 `maximized` 决定。
    pub(in crate::app) fn set_dock_maximized(&mut self, dock: Dock, maximized: bool) {
        if maximized {
            self.reveal_dock(dock);
        }
        if self.docks.dock(dock).maximized != maximized {
            let grow = match self.docks.dock(dock).grow.filter(|clock| !clock.done()) {
                Some(clock) => Some(clock.reversed()),
                None => self.panel_clock(SIDEBAR_ANIMATION),
            };
            let state = self.docks.dock_mut(dock);
            state.maximized = maximized;
            state.grow = grow;
        }
    }

    /// 要在编辑区里打开或切换文件：面板最大化着时先还原，让出编辑区。
    pub(in crate::app) fn make_room_for_editor(&mut self) {
        if let Some(dock) = self.docks.fullscreen_dock() {
            self.set_dock_maximized(dock, false);
        }
    }
}
