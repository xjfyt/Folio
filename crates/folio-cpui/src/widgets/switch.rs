//! 滑动开关（Toggle Switch）及开关行组件。

use std::borrow::Cow;

use folio_render::{Color, ColorStop, Frame, GradientShape, Rect, StrokeStyle, rounded_outline};

use super::Theme;
use super::traits::{Disableable, Selectable, UiCtx, Widget};
use crate::node::{Node, custom, hstack, spacer, text};

/// 声明式滑动开关 Builder（零 `hovered: bool` 参数，自动解析悬停与键盘焦点态）。
pub struct Switch<A> {
    on: bool,
    progress: Option<f32>,
    glass: Option<f32>,
    width: f32,
    height: f32,
    disabled: bool,
    action: A,
}

impl<A> Switch<A> {
    /// 创建一个默认尺寸（34 × 20）的滑动开关。
    pub fn new(on: bool, action: A) -> Self {
        Self {
            on,
            progress: None,
            glass: None,
            width: 34.0,
            height: 20.0,
            disabled: false,
            action,
        }
    }

    /// 设置开关过渡动画进度（`0.0..=1.0`）。
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = Some(progress);
        self
    }

    /// 启用玻璃滑钮，传入按下程度（`0..=1`）。保留宿主控制的动画时钟与命中范围。
    pub fn glass(mut self, pressure: f32) -> Self {
        self.glass = Some(pressure.clamp(0.0, 1.0));
        self
    }

    /// 设置开关轨道宽度（逻辑像素）。
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// 设置开关轨道高度（逻辑像素）。
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl<A> Disableable for Switch<A> {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<A> Selectable for Switch<A> {
    fn selected(mut self, selected: bool) -> Self {
        self.on = selected;
        self
    }
}

impl<'a, A> Widget<'a, A> for Switch<A> {
    fn build(self, ctx: UiCtx<'_>) -> Node<'a, A> {
        let theme = *ctx.theme;
        let t = self
            .progress
            .unwrap_or(if self.on { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0);
        let radius = self.height / 2.0;
        let disabled = self.disabled;
        let track_base = if t <= 0.0 {
            theme.switch_off
        } else {
            let fill = if disabled {
                theme.accent_fill.alpha(theme.accent_fill.a * t * 0.45)
            } else {
                theme.accent_fill.alpha(theme.accent_fill.a * t)
            };
            Theme::over(theme.switch_off, fill)
        };
        let tint = if theme.dark {
            Color::hex(0xFFFFFF).alpha(0.08)
        } else {
            Color::hex(0x000000).alpha(0.05)
        };
        let track_hover = Theme::over(track_base, tint);

        let knob_layer = custom((self.width, self.height), move |frame, track, clip| {
            if track.w <= 0.0 || track.h <= 0.0 {
                return;
            }
            if let Some(press) = self.glass
                && !disabled
            {
                paint_glass_knob(frame, &theme, track, clip, t, press);
                return;
            }
            if t < 1.0 {
                let outline = rounded_outline(
                    track.x + 0.5,
                    track.y + 0.5,
                    (track.w - 1.0).max(0.0),
                    (track.h - 1.0).max(0.0),
                    (radius - 0.5).max(0.0),
                );
                frame.stroke(&outline, 1.0, theme.surface_border, clip);
            }
            let knob = (track.h - 4.0).max(0.0);
            let left = track.x + 2.0;
            let x = left + (track.right() - 2.0 - knob - left) * t;
            let knob_rect = Rect::new(x, track.y + 2.0, knob, knob);
            if !theme.dark && !disabled {
                let shadow = Rect::new(knob_rect.x, knob_rect.y + 0.5, knob_rect.w, knob_rect.h);
                frame.rect_clipped(shadow, Color::hex(0x000000).alpha(0.08), knob / 2.0, clip);
            }
            let knob_color = if !disabled {
                theme.switch_knob
            } else {
                theme.switch_knob.alpha(0.6)
            };
            frame.rect_clipped(knob_rect, knob_color, knob_rect.h / 2.0, clip);
        });

        hstack()
            .w(self.width)
            .h(self.height)
            .flex_shrink(0.0)
            .bg(track_base)
            .rounded(radius)
            .when(!disabled, |n| {
                n.hover(move |s| s.bg(track_hover))
                    .focus_visible(|s| s.border(1.5, theme.border_focused))
                    .hit(self.action)
            })
            .child(knob_layer)
    }
}

/// 拖动途中滑钮略微伸展，两端始终留出同样的内距。反向切换沿原路径返回。
fn knob_bounds(track: Rect, t: f32, press: f32) -> Rect {
    let inset = 2.0_f32.min(track.h * 0.2).min(track.w * 0.2);
    let inside = track.inset(inset, inset);
    let diameter = inside.h.min(inside.w);
    let travel = inside.w - diameter;
    let stretch = 4.0 * t * (1.0 - t);
    // 先把圆钮沿移动方向舒展，再把余下行程分配到两边，避免滑出轨道。
    let width = diameter + (diameter * (0.13 + 0.26 * stretch + 0.16 * press)).min(travel * 0.65);
    let height = diameter * (1.0 - 0.055 * stretch - 0.045 * press);
    Rect::new(
        inside.x + (inside.w - width) * t,
        track.y + (track.h - height) * 0.5,
        width,
        height,
    )
}

fn paint_glass_knob(
    frame: &mut Frame<'_>,
    theme: &Theme,
    track: Rect,
    clip: Rect,
    t: f32,
    press: f32,
) {
    let knob = knob_bounds(track, t, press);
    let r = knob.h * 0.5;
    let white = Color::hex(0xffffff);
    let shade = Color::hex(0x092339);
    let track_radius = track.h * 0.5;
    frame.fill_gradient(
        track,
        track_radius,
        GradientShape::Linear(178.0),
        &[
            ColorStop::new(shade.alpha(0.13), 0.0),
            ColorStop::new(shade.alpha(0.0), 0.38),
            ColorStop::new(white.alpha(0.0), 0.68),
            ColorStop::new(white.alpha(0.23), 1.0),
        ],
        clip,
    );
    let shadow = Rect::new(knob.x - 0.5, knob.y + 0.7, knob.w + 1.0, knob.h + 0.7);
    frame.rect_clipped(shadow, shade.alpha(0.18 - 0.07 * press), r + 0.5, clip);
    let tint = theme.switch_knob;
    frame.fill_gradient(
        knob,
        r,
        GradientShape::Linear(165.0),
        &[
            ColorStop::new(tint, 0.0),
            ColorStop::new(tint.alpha(tint.a * (0.91 - 0.08 * press)), 0.55),
            ColorStop::new(tint, 1.0),
        ],
        clip,
    );
    if r > 1.0 {
        frame.stroke_rounded(
            knob.inset(0.5, 0.5),
            r - 0.5,
            StrokeStyle::new(0.9),
            white.alpha(0.63),
            clip,
        );
    }
}

/// 开关组件渲染状态（支持离散状态及平滑滑动过渡进度）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwitchState {
    /// 逻辑开关是否打开。
    pub on: bool,
    /// 可选动画进度（`0.0..=1.0`）；为 `None` 时直接取 `0.0` 或 `1.0`。
    pub progress: Option<f32>,
    /// 指针是否悬停。
    pub hovered: bool,
    /// 是否启用交互。
    pub enabled: bool,
}

impl SwitchState {
    /// 创建常规无动画、已启用的开关状态。
    pub const fn new(on: bool) -> Self {
        Self {
            on,
            progress: None,
            hovered: false,
            enabled: true,
        }
    }

    fn effective_progress(self) -> f32 {
        self.progress
            .unwrap_or(if self.on { 1.0 } else { 0.0 })
            .clamp(0.0, 1.0)
    }
}

/// 在 `track` 矩形内直接绘制开关轨道、状态填充、悬停遮罩与圆形滑块。
pub fn paint_switch(
    frame: &mut Frame<'_>,
    theme: &Theme,
    track: Rect,
    state: SwitchState,
    clip: Rect,
) {
    if track.w <= 0.0 || track.h <= 0.0 {
        return;
    }
    let t = state.effective_progress();
    let radius = track.h / 2.0;
    frame.rect_clipped(track, theme.switch_off, radius, clip);
    if t < 1.0 {
        let outline = rounded_outline(
            track.x + 0.5,
            track.y + 0.5,
            (track.w - 1.0).max(0.0),
            (track.h - 1.0).max(0.0),
            (radius - 0.5).max(0.0),
        );
        frame.stroke(&outline, 1.0, theme.surface_border, clip);
    }
    if t > 0.0 {
        let fill = if state.enabled {
            theme.accent_fill.alpha(theme.accent_fill.a * t)
        } else {
            theme.accent_fill.alpha(theme.accent_fill.a * t * 0.45)
        };
        frame.rect_clipped(track, fill, radius, clip);
    }
    if state.hovered && state.enabled {
        let tint = if theme.dark {
            Color::hex(0xFFFFFF).alpha(0.08)
        } else {
            Color::hex(0x000000).alpha(0.05)
        };
        frame.rect_clipped(track, tint, radius, clip);
    }
    let knob = (track.h - 4.0).max(0.0);
    let left = track.x + 2.0;
    let x = left + (track.right() - 2.0 - knob - left) * t;
    let knob_rect = Rect::new(x, track.y + 2.0, knob, knob);
    if !theme.dark && state.enabled {
        let shadow = Rect::new(knob_rect.x, knob_rect.y + 0.5, knob_rect.w, knob_rect.h);
        frame.rect_clipped(shadow, Color::hex(0x000000).alpha(0.08), knob / 2.0, clip);
    }
    let knob_color = if state.enabled {
        theme.switch_knob
    } else {
        theme.switch_knob.alpha(0.6)
    };
    frame.rect_clipped(knob_rect, knob_color, knob_rect.h / 2.0, clip);
}

/// 构造声明式开关节点（按给定宽高绘制并绑定点击命中标识 `action`）。
pub fn switch<'a, A>(
    theme: &Theme,
    width: f32,
    height: f32,
    state: SwitchState,
    action: A,
) -> Node<'a, A> {
    let theme = *theme;
    custom((width, height), move |frame, rect, clip| {
        paint_switch(frame, &theme, rect, state, clip);
    })
    .flex_shrink(0.0)
    .hit(action)
}

/// 构造「左侧标签 + 右侧开关」整行声明式控件节点。
pub fn switch_row<'a, A>(
    theme: &Theme,
    font_size: f32,
    label: impl Into<Cow<'a, str>>,
    state: SwitchState,
    action: A,
) -> Node<'a, A> {
    let color = if state.enabled {
        theme.title_color()
    } else {
        theme.text_dim
    };
    hstack()
        .w_full()
        .min_h(theme.control_height)
        .items_center()
        .gap(12.0)
        .child(text(label).min_w(0.0).text_size(font_size).color(color))
        .child(spacer())
        .child(switch(theme, 34.0, 20.0, state, action))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glass_knob_elongates_on_press_and_during_travel_but_stays_inside() {
        for width in [10., 20., 34., 42.] {
            let track = Rect::new(12.5, 2.3, width, 20.);
            let start = knob_bounds(track, 0., 0.);
            let pressed = knob_bounds(track, 0., 1.);
            let middle = knob_bounds(track, 0.5, 0.);
            let end = knob_bounds(track, 1., 0.);
            assert!((track.right() - end.right() - (start.x - track.x)).abs() < 0.0001);
            if width > track.h {
                assert!(pressed.w > start.w && middle.w > start.w);
                assert!(pressed.h < start.h && middle.h < start.h);
            }
            for i in 0..=20 {
                let knob = knob_bounds(track, i as f32 * 0.05, 1.0);
                assert!(knob.x > track.x && knob.right() < track.right());
                assert!(knob.y > track.y && knob.bottom() < track.bottom());
            }
        }
    }
}
