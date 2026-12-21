//! Windows / Linux 菜单栏。文字测量和点击区域共享，宽度不足时先省去助记键后缀。

use super::*;
use crate::app::desktop_menu::spec::MenuSection;

pub(super) fn draw(app: &mut App, frame: &mut Frame<'_>) {
    let bar = app.layout.menu_bar;
    if bar.h <= 0.0 || bar.w <= 0.0 {
        return;
    }
    let p = &app.palette;
    frame.rect(bar, p.editor_bg);
    let mut size = app.fonts.ui_small;
    let titles = MenuSection::ALL.map(MenuSection::title);
    let mut widths = titles.map(|title| frame.measure(FontKind::Ui, size, title).ceil());
    let mut suffixes = MenuSection::ALL.map(|section| {
        if plinth_i18n::locale() == plinth_i18n::Locale::ZhCn {
            format!("({})", section.mnemonic())
        } else {
            String::new()
        }
    });
    let mut extra = suffixes
        .each_ref()
        .map(|s| frame.measure(FontKind::Ui, size, s).ceil());
    let available = (bar.w - 8.0).max(0.0);
    let count = titles.len() as f32;
    let mut total = widths.iter().sum::<f32>() + extra.iter().sum::<f32>();
    if total + count * 8.0 > available {
        suffixes.fill(String::new());
        extra.fill(0.0);
        total = widths.iter().sum::<f32>();
    }
    if total + count * 4.0 > available && total > 0.0 {
        size *= ((available - count * 4.0) / total).clamp(0.5, 1.0);
        widths = titles.map(|title| frame.measure(FontKind::Ui, size, title).ceil());
        total = widths.iter().sum::<f32>();
    }
    let padding = ((available - total) / count).clamp(0.0, 12.0).floor();
    let mut x = 4.0;
    for (i, section) in MenuSection::ALL.into_iter().enumerate() {
        let rect = Rect::new(x, bar.y, widths[i] + extra[i] + padding, bar.h);
        app.hits.menu_sections.push((rect, section));
        let active = app.overlays.menu_button == Some(MenuButton::MenuSection(section));
        if active || app.pointer.hover == Hover::MenuSection(section) {
            frame.rect(
                rect,
                if active {
                    p.accent.alpha(0.16)
                } else {
                    p.hover_fill()
                },
            );
        }
        let start = x + (padding * 0.5).floor();
        let end = label(frame, app, size, (start, rect), titles[i], p.text, rect);
        if extra[i] > 0.0 {
            label(frame, app, size, (end, rect), &suffixes[i], p.text, rect);
        }
        x = rect.right();
    }
}
