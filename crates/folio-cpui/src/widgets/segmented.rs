//! 多段胶囊选择器（Segmented Control）与段槽背景组件。

use std::borrow::Cow;

use folio_render::{Color, FontKind, Frame, Rect};

use super::Theme;
use super::traits::{Disableable, Sizable, Size, UiCtx, Widget};
use crate::layout::TextBasis;
use crate::node::{Node, TextAlign, hstack, text};
use crate::wrap::truncate_end;

/// 在前后两个分段的点击矩形之间插值滑块。输入为缓动进度，点击区域不随绘制动画改变。
pub fn sliding_pill(from: Rect, to: Rect, progress: f32) -> Rect {
    if progress <= 0.0 || from == to {
        return from;
    }
    if progress >= 1.0 {
        return to;
    }
    // 以两侧边缘的较短行程限制伸展，变宽的滑块也不会探出分段外侧。
    let travel = (to.x - from.x).abs().min((to.right() - from.right()).abs());
    let t = progress * progress * (3.0 - 2.0 * progress);
    let wave = 4.0 * t * (1.0 - t);
    let stretch = (travel * 0.24).min(from.w.min(to.w) * 0.19).min(19.0) * wave;
    let squash = (stretch * 0.055).min(0.8);
    Rect::new(
        from.x + (to.x - from.x) * t - stretch * 0.5,
        from.y + (to.y - from.y) * t + squash * 0.5,
        from.w + (to.w - from.w) * t + stretch,
        from.h + (to.h - from.h) * t - squash,
    )
}

/// 声明式多段胶囊选择器 Builder（零 `hovered: Option<usize>` 参数）。
///
/// 未选中段自动通过容器的状态配色 实现背景和文字悬停联动。
pub struct Segmented<'a, A> {
    items: Vec<(Cow<'a, str>, A)>,
    active: usize,
    size: Size,
    disabled: bool,
}

impl<'a, A> Segmented<'a, A> {
    /// 根据固定切片标签与动作工厂创建分段选择器。
    pub fn new(labels: &[&'a str], active: usize, mut make_action: impl FnMut(usize) -> A) -> Self {
        let items = labels
            .iter()
            .enumerate()
            .map(|(i, &label)| (Cow::Borrowed(label), make_action(i)))
            .collect();
        Self {
            items,
            active,
            size: Size::Medium,
            disabled: false,
        }
    }

    /// 创建一个空分段选择器（配合 `.item(label, action)` 逐段追加）。
    pub fn empty(active: usize) -> Self {
        Self {
            items: Vec::new(),
            active,
            size: Size::Medium,
            disabled: false,
        }
    }

    /// 追加一个分段条目。
    pub fn item(mut self, label: impl Into<Cow<'a, str>>, action: A) -> Self {
        self.items.push((label.into(), action));
        self
    }

    /// 设置当前激活段的下标。
    pub fn active(mut self, active: usize) -> Self {
        self.active = active;
        self
    }
}

impl<A> Disableable for Segmented<'_, A> {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<A> Sizable for Segmented<'_, A> {
    fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

impl<'a, A> Widget<'a, A> for Segmented<'a, A> {
    fn build(self, ctx: UiCtx<'_>) -> Node<'a, A> {
        let theme = ctx.theme;
        let h = self.size.control_height(theme);
        let font_size = match self.size {
            Size::Small => ctx.font_small,
            Size::Medium | Size::Large => ctx.font_size,
        };
        let track_tint = theme.controls.secondary.normal.background;
        let track_bg = Theme::over(theme.surface, track_tint);
        let (raised, edge) = theme.segment_colors(track_bg);
        let radius = theme.row_radius;
        let hover = theme.controls.secondary.hover;
        let focus_border = theme.border_focused;

        let mut row = hstack()
            .h(h)
            .p(2.0)
            .gap(2.0)
            .bg(track_tint)
            .rounded(radius + 2.0)
            .items_center();

        for (i, (label, action)) in self.items.into_iter().enumerate() {
            let selected = i == self.active;
            let color = if self.disabled {
                theme.text_dim
            } else if selected {
                theme.text
            } else {
                theme.text_muted
            };
            let cell = hstack()
                .flex_1()
                .h_full()
                .px(8.0)
                .items_center()
                .justify_center()
                .rounded(radius)
                .when(selected, |n| n.bg(raised).border(1.0, edge))
                .when(!self.disabled && !selected, |n| {
                    n.hover(|s| s.colors(hover))
                })
                .when(!self.disabled, |n| {
                    n.focus_visible(move |s| s.border(1.5, focus_border))
                        .hit(action)
                })
                .child(
                    text(label)
                        .text_size(font_size)
                        .line_height(h - 4.0)
                        .color(color)
                        .text_align(TextAlign::Center),
                );
            row = row.child(cell);
        }
        row
    }
}

/// 绘制分段控件底槽 `track` 与凸起当前段 `slot`；`under` 为底槽下面已存在的不透明背景色。
pub fn paint_segment_track(
    frame: &mut Frame<'_>,
    theme: &Theme,
    track: Rect,
    under: Color,
    slot: Option<Rect>,
    clip: Rect,
) {
    if track.w <= 0.0 || track.h <= 0.0 {
        return;
    }
    frame.rect_clipped(
        track,
        theme.controls.secondary.normal.background,
        theme.row_radius + 2.0,
        clip,
    );
    let track_bg = Theme::over(under, theme.controls.secondary.normal.background);
    let (raised, edge) = theme.segment_colors(track_bg);
    if let Some(slot) = slot {
        frame.rect_clipped(slot, edge, theme.row_radius, clip);
        frame.rect_clipped(slot.inset(0.5, 0.5), raised, theme.row_radius - 0.5, clip);
    }
}

/// 在 `track` 与各段矩形 `segs` 上绘制完整的胶囊分段控件（含动画滑块覆写、悬停高亮与截断居中标签）。
#[allow(clippy::too_many_arguments)]
pub fn paint_segmented(
    frame: &mut Frame<'_>,
    theme: &Theme,
    basis: TextBasis,
    track: Rect,
    segs: &[Rect],
    labels: &[&str],
    active: usize,
    hovered_idx: Option<usize>,
    slot_override: Option<Rect>,
    font_size: f32,
    clip: Rect,
) {
    if segs.is_empty() {
        return;
    }
    let slot = slot_override.or_else(|| segs.get(active).copied());
    paint_segment_track(frame, theme, track, theme.surface, slot, clip);
    paint_segment_labels(
        frame,
        theme,
        basis,
        segs,
        labels,
        active,
        hovered_idx,
        font_size,
        clip,
    );
}

/// 只绘制分段标签与悬停态，供宿主自绘底槽和滑块时复用文字排版与截断。
#[allow(clippy::too_many_arguments)]
pub fn paint_segment_labels(
    frame: &mut Frame<'_>,
    theme: &Theme,
    basis: TextBasis,
    segs: &[Rect],
    labels: &[&str],
    active: usize,
    hovered_idx: Option<usize>,
    font_size: f32,
    clip: Rect,
) {
    for (i, (&label_text, &segment)) in labels.iter().zip(segs.iter()).enumerate() {
        let selected = i == active;
        let hovered = hovered_idx == Some(i);
        if hovered && !selected {
            frame.rect_clipped(
                segment,
                theme.controls.secondary.hover.background,
                theme.row_radius,
                clip,
            );
        }
        let color = if selected {
            theme.text
        } else if hovered {
            theme.controls.secondary.hover.foreground
        } else {
            theme.text_muted
        };
        let label = truncate_end(label_text, (segment.w - 8.0).max(0.0), |s| {
            frame.measure(FontKind::Ui, font_size, s)
        });
        let w = frame.measure(FontKind::Ui, font_size, &label);
        let x = (segment.x + (segment.w - w) / 2.0).round();
        let baseline = basis.baseline(segment, font_size);
        frame.text(FontKind::Ui, font_size, x, baseline, &label, color, clip);
    }
}

/// 构造声明式胶囊分段选择器，每段均带独立的点击命中标识。
pub fn segmented<'a, A>(
    theme: &Theme,
    font_size: f32,
    labels: &[&'a str],
    active: usize,
    hovered_idx: Option<usize>,
    mut make_action: impl FnMut(usize) -> A,
) -> Node<'a, A> {
    let track_tint = theme.controls.secondary.normal.background;
    let track_bg = Theme::over(theme.surface, track_tint);
    let (raised, edge) = theme.segment_colors(track_bg);
    let radius = theme.row_radius;

    let mut row = hstack()
        .h(theme.control_height)
        .p(2.0)
        .gap(2.0)
        .bg(track_tint)
        .rounded(radius + 2.0)
        .items_center();

    for (i, &label) in labels.iter().enumerate() {
        let selected = i == active;
        let hovered = hovered_idx == Some(i);
        let color = if selected {
            theme.text
        } else if hovered {
            theme.controls.secondary.hover.foreground
        } else {
            theme.text_muted
        };
        let mut cell = hstack()
            .flex_1()
            .h_full()
            .px(8.0)
            .items_center()
            .justify_center()
            .rounded(radius)
            .hit(make_action(i));
        if selected {
            cell = cell.bg(raised).border(1.0, edge);
        } else if hovered {
            cell = cell.bg(theme.controls.secondary.hover.background);
        }
        cell = cell.child(
            text(Cow::Borrowed(label))
                .text_size(font_size)
                .line_height(theme.control_height - 4.0)
                .color(color)
                .text_align(TextAlign::Center),
        );
        row = row.child(cell);
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sliding_pill_stretches_between_stops_and_reverses_in_place() {
        let a = Rect::new(6.0, 2.0, 53.0, 24.0);
        let b = Rect::new(78.0, 2.0, 66.0, 24.0);
        assert_eq!(sliding_pill(a, b, 0.0), a);
        assert_eq!(sliding_pill(a, b, 1.0), b);
        let middle = sliding_pill(a, b, 0.5);
        assert!(middle.w > (a.w + b.w) * 0.5 && middle.h < a.h);
        for i in 0..=100 {
            let t = i as f32 / 100.0;
            let forward = sliding_pill(a, b, t);
            let back = sliding_pill(b, a, 1.0 - t);
            assert!(forward.x >= a.x && forward.right() <= b.right());
            assert!((forward.x - back.x).abs() < 0.0001);
            assert!((forward.w - back.w).abs() < 0.0001);
            assert!((forward.h - back.h).abs() < 0.0001);
        }
    }
}
