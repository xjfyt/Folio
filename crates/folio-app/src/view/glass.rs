//! Folio 的窗口材质。按主题合成环境色、边缘反光和阴影，原生底衬只参与最底层。
//! 不读取编辑器像素。菜单所在层保持不透明，滚动页面时不会透出字形。

use super::*;
use folio_render::{ColorStop, GradientShape, StrokeStyle};

const WHITE: Color = Color::hex(0xffffff);

/// 文件树、页脚、行渐隐和卡片外露区域共用同一底色。保留主题明确指定的背景。
pub(super) fn sidebar_tint(app: &App, base: Color) -> Color {
    let p = &app.palette;
    if app.reduce_transparency() {
        return base.over(p.frame_bg);
    }
    let variant = app.theme_variant();
    if !app.writing_workspace()
        || variant.use_sidebar_bg
        || variant.backdrop.is_some()
        || p.top_bar_bg != p.frame_bg
        || base.a < 1.0
    {
        return base;
    }
    if app.active_theme.meta.id == folio_theme::DEFAULT_THEME_ID
        && p.accent == variant.palette.accent
    {
        // 默认主题的环境光偏向天蓝；自定义强调色与其他主题使用自己的色相。
        let sky = if p.dark {
            Color::hex(0x005aae)
        } else {
            Color::hex(0x7fcbff)
        };
        sky.mix(base, 0.19)
    } else {
        p.accent.mix(base, if p.dark { 0.105 } else { 0.08 })
    }
}

/// 仅照亮文件列表上方的固定工具区。滚动边缘、固定文件夹和页脚沿用同一个底色。
pub(super) fn sidebar_header(app: &App, frame: &mut Frame<'_>) {
    let side = app.layout.sidebar;
    let top = side.intersect(frame.damage_rect());
    if top.w <= 0.0
        || top.h <= 0.0
        || app.reduce_transparency()
        || app.panels.sidebar.peek
        || sidebar_has_custom_surface(app)
        || sidebar_backdrop_translucent(app)
        || app.theme_variant().use_sidebar_bg
    {
        return;
    }
    let end = if app.document_sidebar() {
        // 文件和大纲切换时列表的位置会变，分段控件的环境光位置应保持不变。
        app.document_sidebar_body().y
    } else if app.layout.tree.h > 0.0 {
        app.layout.tree.y
    } else {
        side.bottom()
    };
    let height = (end - side.y).clamp(0.0, 92.0);
    let header = Rect::new(side.x, side.y, side.w, height);
    if height <= 0.0 || top.y >= header.bottom() {
        return;
    }
    let p = &app.palette;
    let light = if p.dark {
        p.accent.alpha(0.064)
    } else {
        WHITE.alpha(0.38)
    };
    frame.fill_gradient(
        header,
        0.0,
        GradientShape::Linear(180.0),
        &[
            ColorStop::new(light.alpha(0.0), 0.0),
            ColorStop::new(light, 0.4),
            ColorStop::new(light.alpha(0.0), 1.0),
        ],
        side,
    );
}

/// 在同一窗口坐标系中采样，标签与菜单即使分段绘制也不会各自重启渐变。
pub(super) fn title_bar(app: &App, frame: &mut Frame<'_>, rect: Rect) {
    let p = &app.palette;
    let visible = rect.intersect(frame.damage_rect());
    if visible.w <= 0.0 || visible.h <= 0.0 {
        return;
    }
    if app.reduce_transparency() {
        frame.rect(rect, p.secondary_bg().over(p.frame_bg));
        return;
    }
    let card = app.layout.card;
    let area = Rect::new(frame.bounds().x, rect.y, frame.bounds().w, rect.h);
    if card.w > 0.0
        && rect.bottom() <= card.y
        && (app.sidebar_vibrancy_active() || app.theme_variant().backdrop.is_some())
    {
        // 原生底衬已经合成了环境色，只在上下沿叠加反光，保留标题区的透明度。
        let depth = 8.0_f32.min(area.h);
        let strip = Rect::new(area.x, area.bottom() - depth, area.w, depth);
        frame.fill_gradient(
            strip,
            0.0,
            GradientShape::Linear(180.0),
            &[
                ColorStop::new(p.accent.alpha(0.0), 0.0),
                ColorStop::new(p.accent.alpha(if p.dark { 0.085 } else { 0.06 }), 0.83),
                ColorStop::new(WHITE.alpha(if p.dark { 0.10 } else { 0.36 }), 1.0),
            ],
            rect,
        );
    } else {
        let base = sidebar_tint(app, p.secondary_bg()).over(p.frame_bg);
        let glow = if p.dark { p.accent } else { WHITE };
        frame.fill_gradient(
            area,
            0.0,
            GradientShape::Linear(177.0),
            &[
                ColorStop::new(glow.mix(base, if p.dark { 0.07 } else { 0.48 }), 0.0),
                ColorStop::new(glow.mix(base, if p.dark { 0.03 } else { 0.22 }), 0.21),
                ColorStop::new(base, 0.62),
                ColorStop::new(p.accent.mix(base, 0.05), 1.0),
            ],
            rect,
        );
    }
    frame.rect_clipped(
        Rect::new(rect.x, rect.y, rect.w, 1.0),
        WHITE.alpha(if p.dark { 0.065 } else { 0.52 }),
        0.0,
        rect,
    );
}

/// 只光栅化上、下沿的小段轮廓，内收的高光不会覆盖相邻控件或改变点击范围。
fn glint(frame: &mut Frame<'_>, rect: Rect, radius: f32, dark: bool, clip: Rect) {
    if rect.w < 6.0 || rect.h < 6.0 {
        return;
    }
    let depth = (radius * 0.68).clamp(1.0, rect.h * 0.42);
    let light = if dark { 0.15 } else { 0.82 };
    let top = Rect::new(rect.x, rect.y, rect.w, depth);
    let bottom = Rect::new(rect.x, rect.bottom() - depth, rect.w, depth);
    let inner = rect.inset(1.0, 1.0);
    let curve = (radius - 1.0).max(0.0);
    frame.stroke_rounded(
        inner,
        curve,
        StrokeStyle::new(1.0),
        WHITE.alpha(light),
        clip.intersect(top),
    );
    frame.stroke_rounded(
        inner,
        curve,
        StrokeStyle::new(0.85),
        Color::hex(0xdaf0ff).alpha(light * 0.55),
        clip.intersect(bottom),
    );
}

/// 选中项和按下的按钮带轻微反光。指针经过时只绘制一层浅色，不引入额外动画时钟。
pub(super) fn control(
    app: &App,
    frame: &mut Frame<'_>,
    rect: Rect,
    radius: f32,
    active: bool,
    clip: Rect,
) {
    let visible = rect.intersect(clip).intersect(frame.damage_rect());
    if visible.w <= 0.0 || visible.h <= 0.0 {
        return;
    }
    let p = &app.palette;
    let radius = radius.clamp(0.0, rect.h.min(rect.w) * 0.5);
    if app.reduce_transparency() {
        let edge = if active { p.accent } else { p.text_muted };
        frame.rect_clipped(rect, edge.alpha(1.0), radius, clip);
        let fill = if active { p.selected } else { p.group_bg };
        frame.rect_clipped(
            rect.inset(1.0, 1.0),
            fill.over(p.frame_bg),
            (radius - 1.0).max(0.0),
            clip,
        );
    } else if active {
        let tint = if p.dark { p.accent } else { WHITE };
        let strength = if p.dark { 0.21 } else { 0.66 };
        frame.fill_gradient(
            rect,
            radius,
            GradientShape::Linear(169.0),
            &[
                ColorStop::new(tint.alpha(strength), 0.0),
                ColorStop::new(tint.alpha(strength * 0.64), 0.39),
                ColorStop::new(tint.alpha(strength * 0.48), 0.78),
                ColorStop::new(tint.alpha(strength * 0.86), 1.0),
            ],
            clip,
        );
        glint(frame, rect, radius, p.dark, clip);
    } else {
        frame.rect_clipped(
            rect,
            p.accent.alpha(if p.dark { 0.13 } else { 0.09 }),
            radius,
            clip,
        );
    }
}

/// 保持主题定义的选中条、字体与阴影。默认行在原底色上增加反光。
pub(super) fn sidebar_selection(
    app: &App,
    frame: &mut Frame<'_>,
    rect: Rect,
    radius: f32,
    fill: Color,
    clip: Rect,
) {
    if app.reduce_transparency() {
        frame.rect_clipped(rect, fill.over(workspace_sidebar_bg(app)), radius, clip);
        return;
    }
    frame.rect_clipped(rect, fill, radius, clip);
    let variant = app.theme_variant();
    if variant.tree_selected_bg.is_some()
        || variant.legacy_tree_selection(&app.active_theme.layout)
        || radius <= 0.0
    {
        return;
    }
    let visible = rect.intersect(clip).intersect(frame.damage_rect());
    if visible.w > 0.0 && visible.h > 0.0 {
        glint(frame, rect, radius, app.palette.dark, clip);
    }
}

/// 使用原有菜单的边界和阴影范围，叠加接触阴影。主体预合成到菜单底色，保持文字可读。
pub(super) fn menu(app: &App, frame: &mut Frame<'_>, rect: Rect, radius: f32) {
    let p = &app.palette;
    let base = p.popup_bg.over(p.editor_surface());
    let covered = frame.covered(rect, radius);
    if app.reduce_transparency() {
        frame.rect_except(
            rect.inset(-1.0, -1.0),
            p.text_muted.alpha(1.0),
            radius + 1.0,
            covered,
        );
        frame.rounded(rect, base, radius);
        return;
    }
    frame.shadow(
        rect,
        radius,
        3.0,
        0.9,
        p.shadow.alpha(p.shadow.a * 0.36),
        Some(covered),
    );
    draw_card_frame(frame, p, rect, radius);
    let light = if p.dark {
        p.accent.mix(base, 0.065)
    } else {
        WHITE.mix(base, 0.28)
    };
    frame.fill_gradient(
        rect,
        radius,
        GradientShape::Linear(166.0),
        &[
            ColorStop::new(light, 0.0),
            ColorStop::new(base, 0.21),
            ColorStop::new(base, 0.62),
            ColorStop::new(p.accent.mix(base, 0.045), 1.0),
        ],
        rect,
    );
    glint(frame, rect, radius, p.dark, rect);
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use folio_render::Renderer;

    fn sample() -> App {
        App::new(
            Default::default(),
            None,
            crate::bench::Bench::off(),
            Default::default(),
        )
    }

    #[test]
    fn title_and_controls_stay_in_their_clip_at_fractional_scale() {
        let mut app = sample();
        let mut renderer = Renderer::offscreen(160.0, 64.0, 1.25, WHITE, None, None).unwrap();
        let bar = Rect::new(0.0, 0.0, 160.0, 44.0);
        let left = Rect::new(0.0, 0.0, 80.0, 44.0);
        let right = Rect::new(80.0, 0.0, 80.0, 44.0);
        for dark in [false, true] {
            app.palette = Palette::for_dark(dark).clone();
            renderer.draw(|frame| title_bar(&app, frame, bar));
            let whole = renderer.image().unwrap().pixels.clone();
            renderer.draw(|frame| {
                title_bar(&app, frame, left);
                title_bar(&app, frame, right);
            });
            assert!(renderer.image().unwrap().pixels == whole);
            renderer.draw(|frame| {
                title_bar(&app, frame, bar);
                control(
                    &app,
                    frame,
                    Rect::new(60.0, 16.0, 64.0, 40.0),
                    7.0,
                    true,
                    left,
                );
            });
            let image = renderer.image().unwrap();
            let width = image.width as usize;
            let mut count = 0;
            for (i, (a, b)) in image.pixels.iter().zip(&whole).enumerate() {
                if a != b {
                    assert!(i % width < 100 && i / width < 55);
                    count += 1;
                }
            }
            assert!(count > 0);
        }
    }

    #[test]
    fn popup_text_surface_is_opaque_and_reduced_mode_is_flat() {
        let mut app = sample();
        let mut renderer = Renderer::offscreen(192.0, 112.0, 1.0, WHITE, None, None).unwrap();
        let card = Rect::new(16.0, 16.0, 160.0, 80.0);
        for dark in [false, true] {
            app.palette = Palette::for_dark(dark).clone();
            for reduced in [false, true] {
                app.set_reduce_transparency(reduced);
                let mut interior = |bg| {
                    renderer.draw(|frame| {
                        frame.rect(frame.bounds(), bg);
                        menu(&app, frame, card, 10.0);
                    });
                    let image = renderer.image().unwrap();
                    image
                        .pixels
                        .chunks_exact(image.width as usize)
                        .skip(22)
                        .take(68)
                        .flat_map(|row| row[28..164].iter().copied())
                        .collect::<Vec<_>>()
                };
                let pixels = interior(WHITE);
                assert!(pixels == interior(Color::hex(0)));
                assert!(pixels.iter().all(|p| p >> 24 == 255));
                assert_eq!(pixels.iter().all(|p| *p == pixels[0]), reduced);
            }
        }
    }
}
