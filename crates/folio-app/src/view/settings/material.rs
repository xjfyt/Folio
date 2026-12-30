//! 设置页的材质层。系统底衬只在独立窗口下可见，内嵌设置用同一组环境色，
//! 保持遮挡的文稿不可读。分组、搜索框和导航滑块在底衬上逐层合成。

use super::*;
use folio_render::{ColorStop, FillRule, GradientShape, Path, StrokeStyle};

const WHITE: Color = Color::hex(0xffffff);

/// 导航栏保持统一的中性色，允许在相同的参照下比较不同主题。
fn ambient(p: &Palette, base: Color, sidebar: bool) -> Color {
    let (light, weight) = match (p.dark, sidebar) {
        (false, true) => (Color::hex(0x85c4fe), 0.25),
        (true, true) => (Color::hex(0x217cc8), 0.20),
        (false, false) => (p.accent, 0.071),
        (true, false) => (p.accent, 0.095),
    };
    light.mix(base, weight)
}

pub(super) fn backdrop(
    app: &App,
    frame: &mut Frame<'_>,
    layout: &SettingsLayout,
    nav: &Palette,
    native: bool,
) {
    let p = &app.palette;
    let card = layout.card;
    let radius = if app.settings.standalone {
        0.0
    } else {
        RADIUS_CARD
    };
    let r = layout.nav;
    let body = Rect::new(
        r.right(),
        card.y,
        (card.right() - r.right()).max(0.0),
        card.h,
    );
    let reduced = app.reduce_transparency();
    let mut paper = widgets::canvas_bg(p).over(p.frame_bg);
    let mut side = widgets::sidebar_bg(nav).over(nav.frame_bg);
    if !reduced {
        paper = ambient(p, paper, false);
        side = ambient(nav, side, true);
    }
    if native {
        // 先替换两块区域的预乘像素。普通的 alpha 叠加会使每次重绘都更不透明。
        let amount = f32::from(app.sidebar_transparency()) / 100.0;
        let transmission = amount * if p.dark { 0.43 } else { 0.48 };
        frame.clear_rect(body, paper.alpha(1.0 - transmission));
        frame.clear_rect(r, super::super::vibrancy_tint(app, side));
    } else {
        frame.rounded(card, paper, radius);
        frame.rect_corners(r, side, [radius, 0.0, 0.0, radius], card);
    }

    if !reduced {
        // 让漫反射从标题淡入纸面。限制在顶部，滚动时无需重画整窗渐变。
        for (rect, sidebar) in [(r, true), (body, false)] {
            if native && sidebar {
                // 左列的光照交给系统玻璃，包括透明度 100% 时的无色底层。
                continue;
            }
            let top = Rect::new(rect.x, rect.y, rect.w, rect.h.min(184.0));
            let glow = if p.dark {
                Color::hex(0x9acfff).alpha(if sidebar { 0.11 } else { 0.055 })
            } else {
                WHITE.alpha(if sidebar { 0.38 } else { 0.32 })
            };
            let corners = if sidebar {
                [radius, 0.0, 0.0, 0.0]
            } else {
                [0.0, radius, 0.0, 0.0]
            };
            frame.fill_gradient(
                top,
                corners,
                GradientShape::Linear(180.0),
                &[
                    ColorStop::new(glow, 0.0),
                    ColorStop::new(glow.alpha(0.0), 1.0),
                ],
                card,
            );
        }
    }
    let hairline = 1.0 / frame.scale();
    frame.rect(
        Rect::new(r.right() - hairline, r.y, hairline, r.h),
        widgets::hairline(nav),
    );
}

/// 用两条同心轮廓之间的窄环承载反光，沿圆角消退，避免截断亮边的接缝。
fn edge(frame: &mut Frame<'_>, rect: Rect, radius: f32, p: &Palette, clip: Rect) {
    if rect.w < 4.0 || rect.h < 4.0 {
        return;
    }
    let mut rim = Path::new();
    for inset in [0.32_f32, 1.18] {
        rim.rounded_rect(rect.inset(inset, inset), (radius - inset).max(0.0));
    }
    let peak = if p.dark { 0.21 } else { 0.91 };
    let depth = (radius * 1.2 / rect.h).clamp(0.015, 0.48);
    frame.fill_path_gradient(
        &rim,
        FillRule::EvenOdd,
        GradientShape::Linear(180.0),
        &[
            ColorStop::new(WHITE.alpha(peak), 0.0),
            ColorStop::new(WHITE.alpha(peak * 0.11), depth),
            ColorStop::new(WHITE.alpha(peak * 0.06), 1.0 - depth),
            ColorStop::new(WHITE.alpha(peak * 0.52), 1.0),
        ],
        rect,
        clip,
    );
}

fn lift(frame: &mut Frame<'_>, rect: Rect, radius: f32, shade: Color, clip: Rect) {
    frame.within(clip, |frame| {
        // 玻璃会透出下方的阴影。不能使用为不透明卡片准备的矩形覆盖优化。
        frame.shadow(rect, radius, 5.0, 1.8, shade, None);
    });
}

fn group_radius(app: &App) -> f32 {
    app.palette.cpui_theme().card_radius + if app.reduce_transparency() { 0.0 } else { 5.0 }
}

/// 焦点线与卡片同心，内缩避开分隔线，保留卡片的透光和高光。
pub(super) fn row_focus(app: &App, frame: &mut Frame<'_>, row: Rect, clip: Rect) {
    let p = &app.palette;
    let inset = 4.0;
    frame.stroke_rounded(
        row.inset(inset, inset),
        (group_radius(app) - inset).max(0.0),
        StrokeStyle::new(if app.reduce_transparency() { 2.0 } else { 1.6 }),
        p.accent.readable(widgets::card_bg(p), 4.0),
        clip,
    );
}

/// 分组内不再预合成白底。只在小范围添加高光，长列表不会构造整页纹理。
pub(super) fn group(app: &App, frame: &mut Frame<'_>, rect: Rect, clip: Rect) {
    let visible = rect
        .inset(-5.0, -7.0)
        .intersect(clip)
        .intersect(frame.damage_rect());
    if rect.w <= 0.0 || rect.h <= 0.0 || visible.w <= 0.0 || visible.h <= 0.0 {
        return;
    }
    let p = &app.palette;
    if app.reduce_transparency() {
        folio_cpui::widgets::paint_card_surface(frame, p.cpui_theme(), rect, clip);
        return;
    }

    let radius = group_radius(app).min(0.5 * rect.w.min(rect.h));
    let shade = if p.dark {
        Color::hex(0x030918).alpha(0.20)
    } else {
        Color::hex(0x203959).alpha(0.067)
    };
    lift(frame, rect, radius, shade, clip);
    let fill = if p.dark {
        p.text.mix(widgets::card_bg(p), 0.11).alpha(0.56)
    } else {
        widgets::card_bg(p).alpha(0.64)
    };
    frame.rect_clipped(rect, fill, radius, clip);
    let cap = Rect::new(rect.x, rect.y, rect.w, rect.h.min(48.0));
    frame.fill_gradient(
        cap,
        [radius, radius, 0.0, 0.0],
        GradientShape::Linear(180.0),
        &[
            ColorStop::new(WHITE.alpha(if p.dark { 0.049 } else { 0.27 }), 0.0),
            ColorStop::new(WHITE.alpha(0.0), 1.0),
        ],
        clip,
    );
    frame.stroke_rounded(
        rect,
        radius,
        StrokeStyle::new(0.75),
        p.text.alpha(if p.dark { 0.135 } else { 0.082 }),
        clip,
    );
    edge(frame, rect, radius, p, clip);
}

/// 分组和输入表面上复用同一侧的高光。
pub(super) fn field(app: &App, frame: &mut Frame<'_>, rect: Rect, p: &Palette, focused: bool) {
    let radius = rect.h * 0.5;
    let hover = widgets::hovered_rect(app, rect, rect, None);
    let amount = if focused {
        1.0
    } else if hover {
        0.74
    } else {
        0.52
    };
    let tint = if p.dark { 0.13 } else { 0.86 };
    frame.fill_gradient(
        rect,
        radius,
        GradientShape::Linear(176.0),
        &[
            ColorStop::new(WHITE.alpha(tint * (0.47 + amount * 0.53)), 0.0),
            ColorStop::new(WHITE.alpha(tint * (0.16 + amount * 0.64)), 0.64),
            ColorStop::new(WHITE.alpha(tint * (0.48 + amount * 0.46)), 1.0),
        ],
        rect,
    );
    edge(frame, rect, radius, p, rect);
    glass::reflection(app, frame, rect, radius, rect, app.glass_contact(rect));
}

/// 导航指示器独立于文字绘制，切换时只移动玻璃底座，文字和命中区域不动。
pub(super) fn navigation(
    app: &App,
    frame: &mut Frame<'_>,
    rect: Rect,
    p: &Palette,
    clip: Rect,
    contact: crate::app::animation::GlassPress,
) {
    let press = contact.strength;
    if rect.h < 2.0 || rect.w < 2.0 {
        return;
    }
    let rect = rect.inset(press * 2.5, press * 0.9);
    let radius = (rect.h * 0.5).min(rect.w * 0.5);
    if app.reduce_transparency() {
        frame.rect_clipped(rect, p.selected.over(widgets::sidebar_bg(p)), radius, clip);
        frame.stroke_rounded(rect, radius, StrokeStyle::new(1.0), p.accent, clip);
        return;
    }
    let tint = p.accent;
    lift(
        frame,
        rect,
        radius,
        tint.alpha(if p.dark { 0.19 } else { 0.11 }),
        clip,
    );
    let rim = if p.dark {
        tint.alpha(0.59)
    } else {
        Color::hex(0x75bbfa).alpha(0.49)
    };
    let face = if p.dark {
        tint.alpha(0.29)
    } else {
        WHITE.alpha(0.65)
    };
    frame.fill_gradient(
        rect,
        radius,
        GradientShape::Linear(174.0),
        &[
            ColorStop::new(rim, 0.0),
            ColorStop::new(face, 0.29),
            ColorStop::new(tint.alpha(if p.dark { 0.25 } else { 0.085 }), 0.72),
            ColorStop::new(rim, 1.0),
        ],
        clip,
    );
    if press > 0.0 {
        frame.rect_clipped(rect, tint.alpha(0.15 * press), radius, clip);
    }
    frame.stroke_rounded(
        rect,
        radius,
        StrokeStyle::new(0.8),
        tint.alpha(if p.dark { 0.44 } else { 0.24 }),
        clip,
    );
    edge(frame, rect, radius, p, clip);
    glass::reflection(app, frame, rect, radius, clip, contact);
}

/// 透明度滑块沿轨道拉伸，文字及命中区域保持原位。
pub(super) fn slider_thumb(
    app: &App,
    frame: &mut Frame<'_>,
    knob: Rect,
    track: Rect,
    enabled: bool,
    clip: Rect,
) {
    let p = &app.palette;
    if !enabled {
        frame.rect_clipped(knob, p.text_muted, knob.h * 0.5, clip);
        frame.rect_clipped(knob.inset(1.0, 1.0), p.frame_bg, knob.h * 0.5 - 1.0, clip);
        return;
    }
    let pressure = app.glass_press(track);
    let rect = knob.inset(-2.5 - 2.0 * pressure, -0.75 * pressure);
    let radius = rect.h * 0.5;
    lift(frame, rect, radius, Color::hex(0x001a43).alpha(0.22), clip);
    frame.fill_gradient(
        rect,
        radius,
        GradientShape::Linear(169.0),
        &[
            ColorStop::new(WHITE, 0.0),
            ColorStop::new(WHITE.alpha(0.94 - 0.33 * pressure), 0.38),
            ColorStop::new(WHITE.alpha(0.79 - 0.39 * pressure), 0.77),
            ColorStop::new(WHITE, 1.0),
        ],
        clip,
    );
    frame.stroke_rounded(
        rect,
        radius,
        StrokeStyle::new(0.7),
        p.accent.alpha(0.35),
        clip,
    );
    frame.stroke_rounded(
        rect.inset(0.8, 0.8),
        radius - 0.8,
        StrokeStyle::new(1.0),
        WHITE,
        clip,
    );
}
