//! Windows / Linux 菜单栏。只显示本地化标题，Alt 助记键由输入层处理。

use super::*;
use crate::app::desktop_menu::spec::MenuSection;

pub(super) fn draw(app: &mut App, frame: &mut Frame<'_>) {
    let bar = app.layout.menu_bar;
    if bar.h <= 0.0 || bar.w <= 0.0 {
        return;
    }
    let p = &app.palette;
    let bookmark = app.bookmark_bar();
    if bookmark {
        let icon = Rect::new(10.0, bar.y + (bar.h - 18.0) * 0.5, 18.0, 18.0);
        workspace::start::draw_app_icon(frame, icon, app.layout.window);
        if app.layout.tabs.y == bar.y {
            frame.rect(
                Rect::new(bar.right() + 7.0, bar.y + (bar.h - 16.0) * 0.5, 1.0, 16.0),
                p.tab_strip_divider(),
            );
        }
    } else {
        frame.rect(bar, p.editor_bg);
    }
    let mut size = app.fonts.ui;
    let titles = MenuSection::ALL.map(MenuSection::title);
    let mut widths = if bookmark {
        app.layout.menu_widths
    } else {
        titles.map(|title| frame.measure(FontKind::Ui, size, title).ceil())
    };
    let inset = if bookmark { 0.0 } else { 4.0 };
    let available = (bar.w - 2.0 * inset).max(0.0);
    let count = titles.len() as f32;
    let mut total = widths.iter().sum::<f32>();
    // 窄窗口优先收紧间距，每侧不足 2 像素时再缩小字号。
    if total + count * 4.0 > available && total > 0.0 {
        size *= ((available - count * 4.0) / total).clamp(0.5, 1.0);
        widths = titles.map(|title| frame.measure(FontKind::Ui, size, title).ceil());
        total = widths.iter().sum::<f32>();
    }
    let padding = ((available - total) / count).clamp(0.0, 20.0).floor();
    let mut x = bar.x + inset;
    for (i, section) in MenuSection::ALL.into_iter().enumerate() {
        let rect = Rect::new(x, bar.y, widths[i] + padding, bar.h);
        app.hits.menu_sections.push((rect, section));
        let active = app.overlays.menu_button == Some(MenuButton::MenuSection(section));
        let hovered = app.pointer.hover == Hover::MenuSection(section);
        let colors = p.controls().ghost.resolve(true, hovered, active);
        if active || hovered {
            // 仅内缩底色，整行仍可点击，横向滑过相邻菜单时没有空隙。
            if bookmark {
                glass::control(
                    app,
                    frame,
                    rect.inset(1.0, (bar.h - 30.0) * 0.5),
                    8.0,
                    active,
                    bar,
                );
            } else {
                frame.rounded(rect.inset(1.0, 2.0), colors.background, RADIUS_ROW);
            }
        }
        let start = x + (padding * 0.5).floor();
        label(
            frame,
            app,
            size,
            (start, rect),
            titles[i],
            colors.foreground,
            rect,
        );
        x = rect.right();
    }
}
