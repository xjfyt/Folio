//! 外观设置的测试：窗口毛玻璃、字体校验与字号切换异常回归。

use super::*;
use folio_theme::font_catalog::FontTag;

#[cfg(target_os = "macos")]
use crate::folio::{Folio, WindowKey};

#[cfg(target_os = "macos")]
fn interface_windows(name: &str) -> (Folio, WindowKey, WindowKey, PathBuf) {
    let path = sample_folder(name).join("config.json");
    let mut folio = Folio::new(None, None);
    let main = folio.add_detached(blank_app(false));
    folio.app(main).store.config_path = Some(path.clone());
    let settings = folio.settings_for_test(main, SettingsPage::Interface);
    let key = settings.link.key.unwrap();
    let side = crate::theme::SETTINGS_W;
    settings.frame.renderer = Some(Renderer::offscreen_with_glyphs(
        side,
        side,
        SCALE,
        settings.palette.frame_bg,
        shared_default_glyphs(),
    ));
    settings.measure_fonts();
    paint_once(settings);
    (folio, main, key, path)
}

#[test]
fn interface_defaults_show_menu_tabs_and_all_motion_without_overriding_choices() {
    use folio_config::{Motion, TabBarMode};
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.window.app_menu = true;
    app.window.controls = true;
    app.editor.new_untitled_note();
    paint(&mut app);

    assert!(app.switch_on(Setting::AppMenuBar));
    assert!(app.layout.menu_bar.h > 0.0);
    assert_eq!(app.segmented_index(Setting::TabBarMode), 1);
    assert_eq!(app.effective_tab_style(), folio_config::TabStyle::Bookmark);
    assert_eq!(app.segmented_index(Setting::TabStyle), 0);
    assert_eq!(app.hits.tabs.len(), 1);
    assert!(app.switch_on(Setting::UiAnimations));
    for effect in Motion::ALL {
        assert!(app.switch_on(Setting::Motion(effect)));
        assert!(app.motion_on(effect));
    }

    app.config.ui_layout_preset = Some(folio_config::LayoutPreset::Workbench);
    assert!(app.tab_strip_shown());
    app.config.ui_persistent_tabs = Some(false);
    assert!(!app.tab_strip_shown());
    app.config.ui_tab_bar_mode = Some(TabBarMode::Always);
    app.set_sidebar(false);
    assert!(app.tab_strip_shown());
    app.config.ui_persistent_tabs = Some(true);
    app.config.ui_tab_bar_mode = Some(TabBarMode::MultiOnly);
    assert!(!app.tab_strip_shown());

    app.config.ui_motion.set(Motion::CaretGlide, Some(false));
    app.config.ui_animations = Some(false);
    assert!(Motion::ALL.into_iter().all(|effect| !app.motion_on(effect)));
    app.config.ui_animations = None;
    assert!(!app.motion_on(Motion::CaretGlide));
    assert!(app.motion_on(Motion::ScrollBounce));
}

#[test]
fn compact_settings_keep_all_three_tab_styles_clickable_and_persistent() {
    use folio_config::TabStyle;

    let path = sample_folder("compact-tab-styles").join("config.json");
    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.store.config_path = Some(path.clone());
    app.settings.standalone = true;
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(620.0, 410.0, SCALE);
    app.relayout();
    app.open_settings_page(Some(SettingsPage::Interface));
    let setting = Setting::TabStyle;
    app.settings_scroll_setting_into_view(setting);
    let layout = app.settings_layout();
    let trigger = layout.row(setting).unwrap().preview.unwrap();
    let segments = layout.segment_rects(setting).unwrap();
    assert_eq!(segments.len(), 3);
    for (index, style) in [
        (1, TabStyle::Joined),
        (2, TabStyle::Pill),
        (0, TabStyle::Bookmark),
    ] {
        let segment = segments[index];
        assert_eq!(segment.intersect(layout.body), segment);
        let overlap = segment.intersect(trigger);
        assert!(overlap.w == 0.0 || overlap.h == 0.0);
        click_part(&mut app, SettingsPart::Segment(setting, index));
        assert_eq!(app.segmented_index(setting), index);
        assert_eq!(app.effective_tab_style(), style);
        let (saved, problems) = Config::load_from(&path);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(saved.ui_tab_style, Some(style));
    }
}

#[cfg(target_os = "macos")]
#[test]
fn motion_preferences_survive_the_master_switch_and_sync_to_the_editor() {
    use folio_config::Motion;
    let (mut folio, main, key, path) = interface_windows("motion-settings");
    let settings = folio.app(key);
    let layout = settings.settings_layout();
    let top = layout.row(Setting::UiAnimations).unwrap().row.y;
    settings.settings.scroll = (top - layout.body.y - 44.0).clamp(0.0, layout.max_scroll());
    paint_once(settings);
    let bounce = Setting::Motion(Motion::ScrollBounce);
    assert!(Setting::found("回弹", settings.settings_modules()).contains(&bounce));
    assert!(settings.switch_on(bounce));
    assert!(settings.switch_on(Setting::Motion(Motion::CaretGlide)));
    assert!(settings.switch_on(Setting::Motion(Motion::Reorder)));
    assert!(settings.switch_on(Setting::Motion(Motion::TableDrag)));

    let table = Setting::Motion(Motion::TableDrag);
    let (x, y) = settings_point(settings, SettingsPart::Preview(table));
    settings.on_mouse_move(x, y);
    settings.dismiss_hover_preview();
    shoot(settings, "motion-settings");
    click_part(settings, SettingsPart::Preview(table));
    settings.settings.preview.as_mut().unwrap().fixed_ms = Some(905);
    shoot(settings, "motion-preview");
    settings.close_writing_preview();
    assert!(settings.switch_on(table));

    click_part(settings, SettingsPart::Switch(table));
    for enabled in [true, false, true] {
        if folio.app(key).animations_on() != enabled {
            click_part(folio.app(key), SettingsPart::Switch(Setting::UiAnimations));
        }
        folio.settle_for_test();
        assert_eq!(folio.app(key).setting_dimmed(bounce), !enabled);
        assert_eq!(folio.app(main).motion_on(Motion::ScrollBounce), enabled);
        assert_eq!(folio.app(main).motion_on(Motion::Reorder), enabled);
        assert!(!folio.app(main).motion_on(Motion::TableDrag));
        let saved = Config::load_from(&path).0.ui_motion;
        assert!(saved.enabled(Motion::ScrollBounce));
        assert!(!saved.enabled(Motion::TableDrag));
    }
    click_part(folio.app(key), SettingsPart::MotionReset);
    folio.settle_for_test();
    assert!(folio.app(main).motion_is_default());
    assert_eq!(Config::load_from(&path).0.ui_animations, None);
}

#[cfg(target_os = "macos")]
#[test]
fn settings_file_icons_are_searchable_persistent_and_synced() {
    use folio_config::FileIcons;
    let (mut folio, main, key, path) = interface_windows("settings-file-icons");
    let settings = folio.app(key);
    let item = Setting::FileIcons;
    let layout = settings.settings_layout();
    assert!(Setting::found("文件图标", settings.settings_modules()).contains(&item));
    assert_eq!(settings.config.ui_file_icons, None);
    assert_eq!(settings.effective_file_icons(), FileIcons::System);
    assert_eq!(settings.segmented_index(item), 1);
    let style = settings.config.ui_icon_style;
    settings.settings.scroll =
        (layout.row(item).unwrap().row.y - layout.body.y - 80.0).clamp(0.0, layout.max_scroll());
    paint_once(settings);
    for (index, choice) in [(0, FileIcons::Plinth), (1, FileIcons::System)] {
        let settings = folio.app(key);
        click_part(settings, SettingsPart::Segment(item, index));
        assert_eq!(settings.effective_file_icons(), choice);
        assert_eq!(settings.config.ui_icon_style, style);
        if choice == FileIcons::System {
            shoot(settings, "settings-file-icons");
        }
        folio.settle_for_test();
        assert_eq!(folio.app(main).effective_file_icons(), choice);
        assert_eq!(Config::load_from(&path).0.ui_file_icons, Some(choice));
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn settings_file_icons_are_hidden_and_ignored_outside_macos() {
    use folio_config::FileIcons;
    let mut settings = blank_app(false);
    settings.settings_show_page(SettingsPage::Interface);
    settings.measure_fonts();
    assert_eq!(settings.effective_file_icons(), FileIcons::Plinth);
    assert!(settings.settings_layout().row(Setting::FileIcons).is_none());
    settings.config.ui_file_icons = Some(FileIcons::System);
    assert_eq!(settings.effective_file_icons(), FileIcons::Plinth);
}

#[cfg(target_os = "macos")]
#[test]
fn settings_vibrancy_switch_is_searchable_persistent_and_synced() {
    let (mut folio, main, key, path) = interface_windows("settings-vibrancy");
    let settings = folio.app(key);
    let item = Setting::SidebarVibrancy;
    let layout = settings.settings_layout();
    assert!(layout.row(item).unwrap().row.bottom() <= layout.body.bottom());
    for query in ["液态玻璃", "毛玻璃"] {
        assert!(Setting::found(query, settings.settings_modules()).contains(&item));
    }
    assert!(settings.wants_sidebar_vibrancy());

    for on in [false, true] {
        let settings = folio.app(key);
        click_part(settings, SettingsPart::Switch(item));
        assert_eq!(settings.wants_sidebar_vibrancy(), on);
        folio.settle_for_test();
        assert_eq!(folio.app(main).sidebar_vibrancy_on(), on);
        assert_eq!(Config::load_from(&path).0.ui_sidebar_vibrancy, Some(on));
    }
}

#[cfg(target_os = "macos")]
#[test]
fn settings_vibrancy_slider_previews_across_windows_then_saves_once() {
    let (mut folio, main, key, path) = interface_windows("glass-slider");
    let settings = folio.app(key);
    let item = Setting::SidebarTransparency;
    assert!(Setting::found("透明度", settings.settings_modules()).contains(&item));
    let layout = settings.settings_layout();
    let row = layout.row(item).unwrap();
    assert!(row.row.bottom() <= layout.body.bottom());
    let slider = crate::layout::SliderParts::new(row.control);
    let track = slider.track;
    let (x, y) = settings_point(settings, SettingsPart::SidebarTransparency);
    let rev = settings.store.config_rev;
    let knob = slider.knob_x(settings.sidebar_transparency());
    click(settings, (knob + 5.0, y));
    assert_eq!(settings.config.ui_sidebar_transparency, None);
    settings.on_mouse_move(x, y);
    settings.on_mouse_down(MouseButton::Left);
    assert_eq!(settings.sidebar_transparency(), 50);

    for (x, expected) in [
        (track.x - 30.0, 0),
        (track.right() + 45.0, 100),
        (track.x + track.w * 0.35, 35),
    ] {
        let settings = folio.app(key);
        settings.on_mouse_move(x, y);
        assert_eq!(settings.sidebar_transparency(), expected);
        assert_eq!(settings.wants_sidebar_vibrancy(), expected != 0);
        assert_eq!(settings.store.config_rev, rev);
        folio.settle_for_test();
        assert_eq!(folio.app(main).sidebar_transparency(), expected);
        assert_eq!(folio.app(main).config.ui_sidebar_transparency, None);
        assert!(!path.exists());
    }

    let settings = folio.app(key);
    settings.on_mouse_up(MouseButton::Left);
    assert_eq!(settings.store.config_rev, rev + 1);
    folio.settle_for_test();
    assert_eq!(folio.app(main).config.ui_sidebar_transparency, Some(35));
    assert_eq!(Config::load_from(&path).0.ui_sidebar_transparency, Some(35));

    let settings = folio.app(key);
    settings.settings_step(true);
    assert_eq!(settings.sidebar_transparency(), 36);
    settings.window.reduce_transparency = true;
    assert!(settings.setting_dimmed(item));
    settings.settings_step(false);
    assert_eq!(settings.sidebar_transparency(), 36);
    settings.window.reduce_transparency = false;
    click_part(settings, SettingsPart::Switch(Setting::SidebarVibrancy));
    assert!(settings.setting_dimmed(item));
    click_part(settings, SettingsPart::SidebarTransparency);
    click_part(settings, SettingsPart::SidebarTransparencyReset);
    assert_eq!(settings.config.ui_sidebar_transparency, Some(36));
    click_part(settings, SettingsPart::Switch(Setting::SidebarVibrancy));
    click_part(settings, SettingsPart::SidebarTransparencyReset);
    assert_eq!(Config::load_from(&path).0.ui_sidebar_transparency, None);
    folio.settle_for_test();
    assert_eq!(folio.app(main).sidebar_transparency(), 88);
}

#[cfg(target_os = "macos")]
#[test]
fn settings_vibrancy_uses_event_position_when_global_cursor_has_moved_away() {
    let (mut folio, _, key, _) = interface_windows("glass-pointer");
    let settings = folio.app(key);
    let (sx, sy) = settings_point(settings, SettingsPart::Switch(Setting::SidebarVibrancy));
    settings.window_cursor_moved(sx, sy, true);
    let (x, y) = settings_point(settings, SettingsPart::SidebarTransparency);
    settings.window_cursor_moved(x, y, false);
    assert!(!settings.cursor_inside());
    settings.on_mouse_down(MouseButton::Left);
    assert_eq!(settings.dragged_sidebar_transparency(), Some(50));
    settings.window_cursor_moved(x + 110.0, y, false);
    settings.on_mouse_up(MouseButton::Left);
    assert!(settings.sidebar_vibrancy_on());
    assert_eq!(settings.config.ui_sidebar_transparency, Some(100));
}

#[cfg(target_os = "macos")]
#[test]
fn settings_vibrancy_cancelled_drag_discards_preview() {
    let (mut folio, main, key, path) = interface_windows("glass-cancel");
    let settings = folio.app(key);
    let (x, y) = settings_point(settings, SettingsPart::SidebarTransparency);
    settings.on_mouse_move(x, y);
    settings.on_mouse_down(MouseButton::Left);
    folio.settle_for_test();
    assert_eq!(folio.app(main).sidebar_transparency(), 50);
    folio.app(key).close_settings();
    folio.settle_for_test();
    assert_eq!(folio.app(main).sidebar_transparency(), 88);
    assert!(!path.exists());
}

#[cfg(target_os = "macos")]
#[test]
fn settings_vibrancy_tints_the_canvas_and_lifts_groups_over_it() {
    use crate::macos::SidebarVibrancy;

    for dark in [false, true] {
        let mut app = blank_app(dark);
        app.settings.standalone = true;
        app.open_settings_page(Some(SettingsPage::Interface));
        let side = crate::theme::SETTINGS_W;
        app.frame
            .renderer
            .as_mut()
            .unwrap()
            .resize_offscreen(side, side, SCALE);
        let mut base = app.palette.base;
        base.editor_bg.a = 0.5;
        app.palette =
            crate::theme::Palette::resolve(base, app.theme_variant(), &app.active_theme.layout);
        assert_eq!(app.sidebar_transparency(), if dark { 78 } else { 88 });
        for (active, value) in [
            (true, None),
            (true, Some(20)),
            (true, Some(100)),
            (false, Some(0)),
        ] {
            app.config.ui_sidebar_transparency = value;
            // 最通透时，键盘选中的第一行也应保留卡片透光。
            app.focus = Focus::Settings;
            app.settings.selected = Setting::LayoutPreset;
            app.settings.keyboard = value == Some(100);
            // 离屏渲染器没有原生窗口，模拟材质挂载后的状态。
            app.window.vibrancy = if active {
                SidebarVibrancy::Simulated
            } else {
                SidebarVibrancy::Off
            };
            if value.is_none() {
                let theme = if dark { "dark" } else { "light" };
                shoot(&mut app, &format!("settings-vibrancy-{theme}"));
            } else {
                paint_once(&mut app);
            }
            let layout = app.settings_layout();
            let nav = layout.nav;
            let image = app.frame.renderer.as_ref().unwrap().image().unwrap();
            let alpha = |x: f32, y: f32| {
                let col = (x * SCALE).round() as usize;
                let row = (y * SCALE).round() as usize;
                image.pixels[row * image.width as usize + col] >> 24
            };
            if !active {
                assert!(image.pixels.iter().all(|p| p >> 24 == 255));
                continue;
            }
            // 从空白处取样，避开文字和控件。内容栏保留足够的磨砂底色，分组再叠一层。
            let group = layout.groups[0];
            let y = group.y + 22.0;
            let left = alpha(nav.x + 3.0, y);
            let base = alpha(nav.right() + 8.0, y);
            let raised = alpha(group.x + 8.0, y);
            let mask = f32::from(100 - app.sidebar_transparency()) / 100.0;
            assert_eq!(left, (mask * 255.0).round() as u32);
            assert!(
                left < base && base < raised && raised < 255,
                "{left} {base} {raised}"
            );
            assert!(base >= 127);
        }
        app.window.vibrancy = SidebarVibrancy::Simulated;
        app.set_reduce_transparency(true);
        app.config.ui_sidebar_transparency = Some(90);
        paint_once(&mut app);
        let image = app.frame.renderer.as_ref().unwrap().image().unwrap();
        assert!(image.pixels.iter().all(|p| p >> 24 == 255));
    }
}

fn interface_surface(dark: bool, scale: f32) -> App {
    let mut app = blank_app(dark);
    app.settings.standalone = true;
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(804.0, 620.0, scale);
    app.open_settings_page(Some(SettingsPage::Interface));
    app
}

#[test]
fn settings_surfaces_keep_their_bounds_and_respond_to_contrast() {
    for dark in [false, true] {
        let mut app = interface_surface(dark, 1.25);
        let theme = if dark { "dark" } else { "light" };
        shoot(&mut app, &format!("settings-interface-{theme}"));
        let layout = app.settings_layout();
        let group = layout.groups[0];
        let sample = |app: &App| {
            let image = app.frame.renderer.as_ref().unwrap().image().unwrap();
            let px = |x: f32, y: f32| {
                image.pixels[(y * 1.25) as usize * image.width as usize + (x * 1.25) as usize]
            };
            let y = group.y + 20.0;
            [
                px(layout.nav.x + 2.0, y),
                px(layout.nav.right() + 8.0, y),
                px(group.x + 8.0, y),
            ]
        };
        let regular = sample(&app);
        app.set_reduce_transparency(true);
        paint_once(&mut app);
        let reduced = sample(&app);
        for (regular, reduced) in regular.into_iter().zip(reduced) {
            assert_eq!(regular >> 24, 255);
            assert_eq!(reduced >> 24, 255);
            assert_ne!(regular, reduced);
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
fn settings_transparency_readout_stays_legible_when_disabled() {
    use crate::layout::SliderParts;
    use folio_render::Color;

    for dark in [false, true] {
        let mut app = interface_surface(dark, SCALE);
        app.config.ui_sidebar_transparency = Some(100);
        for (enabled, reduced) in [(true, false), (false, false), (true, true)] {
            app.config.ui_sidebar_vibrancy = Some(enabled);
            app.set_reduce_transparency(reduced);
            paint_once(&mut app);
            let layout = app.settings_layout();
            let parts = SliderParts::new(layout.row(Setting::SidebarTransparency).unwrap().control);
            let image = app.frame.renderer.as_ref().unwrap().image().unwrap();
            // 避开滑块最右端的阴影，以行内空白为底色，取文字覆盖率最高的笔画。
            let reset_min = if enabled && !reduced { 4.5 } else { 3.0 };
            for (rect, minimum) in [(parts.value, 4.5), (parts.reset, reset_min)] {
                let pixel = |x: usize, y: usize| {
                    Color::hex(image.pixels[y * image.width as usize + x] & 0xffffff)
                };
                let left = ((rect.x + 4.0) * SCALE) as usize;
                let bg = pixel(
                    (rect.right() * SCALE) as usize,
                    ((rect.y + rect.h * 0.5) * SCALE) as usize,
                );
                let mut contrast = 1.0_f32;
                for y in (rect.y * SCALE) as usize..(rect.bottom() * SCALE) as usize {
                    for x in left..(rect.right() * SCALE) as usize {
                        contrast = contrast.max(bg.contrast(pixel(x, y)));
                    }
                }
                assert!(
                    contrast >= minimum,
                    "dark={dark} enabled={enabled} reduced={reduced} {contrast} < {minimum}"
                );
            }
        }
    }
}

#[test]
fn settings_keyboard_focus_ring_stands_out_on_the_same_row() {
    use folio_render::Color;

    for dark in [false, true] {
        let mut app = interface_surface(dark, 1.25);
        app.focus = Focus::Settings;
        app.settings.selected = Setting::LayoutPreset;
        let row = app
            .settings_layout()
            .row(app.settings.selected)
            .unwrap()
            .row;
        // 同一行上沿避开文字和控件，在分数缩放下取轮廓中覆盖率最高的像素。
        let sample = |app: &mut App, keyboard| {
            app.settings.keyboard = keyboard;
            paint_once(app);
            let image = app.frame.renderer.as_ref().unwrap().image().unwrap();
            let x = ((row.x + row.w * 0.32) * 1.25) as usize;
            let y = ((row.y + 2.0) * 1.25) as usize;
            [0, 1, 2, 3, 4, 5]
                .map(|dy| Color::hex(image.pixels[(y + dy) * image.width as usize + x] & 0xffffff))
        };
        for reduced in [false, true] {
            app.set_reduce_transparency(reduced);
            let base = sample(&mut app, false);
            let focus = sample(&mut app, true);
            let theme = if dark { "dark" } else { "light" };
            let mode = if reduced { "solid" } else { "glass" };
            shoot(&mut app, &format!("settings-focus-{theme}-{mode}"));
            let contrast = base
                .into_iter()
                .zip(focus)
                .map(|(bg, fg)| bg.contrast(fg))
                .fold(1.0, f32::max);
            assert!(contrast >= 3.0, "dark={dark} reduced={reduced} {contrast}");
        }
    }
}

#[test]
fn settings_navigation_moves_the_glass_only_and_releases_its_clock() {
    use crate::app::animation::Clock;
    use web_time::Duration;

    let mut app = blank_app(false);
    app.settings.standalone = true;
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(736.0, 560.0, 1.25);
    app.open_settings_page(Some(SettingsPage::Interface));
    let layout = app.settings_layout();
    let pages = layout.pages;
    let target = SettingsPage::Interface;
    let row = pages.iter().find(|p| p.0 == target).unwrap().1;
    let still = |app: &mut App, at| {
        let span = Duration::from_millis(200);
        app.settings.nav_slide = Some((-2.0, Clock::stopped(span, Duration::from_millis(at))));
        app.settle_animations();
        paint_once(app);
        let layout = app.settings_layout();
        assert_eq!(layout.pages, pages);
        assert_eq!(
            layout.part_at(row.x + 2.0, row.y + 1.0),
            Some(SettingsPart::Page(target))
        );
        let image = app.frame.renderer.as_ref().unwrap().image().unwrap();
        image
            .pixels
            .chunks_exact(image.width as usize)
            .flat_map(|r| r[..(layout.nav.right() * 1.25) as usize].iter().copied())
            .collect::<Vec<_>>()
    };
    let start = still(&mut app, 0);
    assert!(app.animating());
    let middle = still(&mut app, 49);
    let end = still(&mut app, 200);
    assert!(start != middle && middle != end && start != end);
    assert!(app.settings.nav_slide.is_none());
    app.config.ui_animations = Some(false);
    click_part(&mut app, SettingsPart::Page(SettingsPage::Appearance));
    assert_eq!(app.settings_layout().page, SettingsPage::Appearance);
    assert!(app.settings.nav_slide.is_none());
}

#[test]
fn settings_font_name_is_checked_and_can_be_abandoned() {
    let dir = search_folder("settings-font");
    let mut app = app_with(&dir, false);
    app.open_settings();
    app.settings_start_editing(Setting::EditorFont);
    assert_eq!(app.focus, Focus::Setting);

    app.edit_field(|f| {
        f.select_all();
        f.insert("绝对不存在的字体 ZZZ")
    });
    app.settings_commit_field();

    // 字体找不到：按 ↩ 提交时停留在输入框并显示错误，配置退回原值。
    assert!(app.settings.editing.is_some());
    assert_eq!(
        app.settings.error,
        Some((
            Setting::EditorFont,
            "未安装字体「绝对不存在的字体 ZZZ」".to_owned()
        ))
    );

    // 字体列表中逐个检查，写明第一个找不到的字体（第一项是系统中已安装的任一字族）。
    if let Some(family) = folio_render::installed_fonts().first() {
        let list = format!("{}, 绝对不存在的字体 ZZZ, 另一个 YYY", family.name);
        app.edit_field(|f| {
            f.select_all();
            f.insert(&list)
        });
        app.settings_commit_field();
        assert!(app.settings.editing.is_some());
        assert_eq!(
            app.settings.error.as_ref().map(|e| e.1.as_str()),
            Some("未安装字体「绝对不存在的字体 ZZZ」")
        );
    }

    // 找得到但画不出字形的字体（例如字形只放在 `hvgl` 表中）同样不能提交：渲染层会静默改用
    // 默认字体，界面字体设成这种字体时所有文字都是空白。
    let font = dir.join("hvgl.ttf");
    let mut data = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    data.extend(b"hvgl");
    data.extend([0, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 0]);
    std::fs::write(&font, data).unwrap();
    let path = font.to_string_lossy().into_owned();
    app.edit_field(|f| {
        f.select_all();
        f.insert(&path)
    });
    app.settings_commit_field();
    assert!(app.settings.editing.is_some());
    assert_eq!(
        app.settings.error,
        Some((
            Setting::EditorFont,
            format!("不支持字体「{path}」的字形格式")
        ))
    );

    // 配置中原本就是用不了的字体（例如手动改了配置文件）：打开设置时外观页的「代码字体」立即写明原因，
    // 换到编辑器页时同样在「字体」行写明原因。
    app.settings_cancel_field();
    app.close_settings();
    app.config.editor_font = Some(path.clone());
    app.open_settings();
    app.settings_show_page(SettingsPage::Appearance);
    assert!(matches!(&app.settings.error, Some((Setting::CodeFont, _))));
    app.settings_show_page(SettingsPage::Editor);
    assert!(matches!(
        &app.settings.error,
        Some((Setting::EditorFont, _))
    ));
    app.close_settings();
    app.config.editor_font = None;
    app.open_settings();
    app.settings_start_editing(Setting::EditorFont);
    app.edit_field(|f| {
        f.select_all();
        f.insert("绝对不存在的字体 ZZZ")
    });

    // Esc 只放弃本次输入，浮层保持打开，焦点回到浮层。
    app.settings_cancel_field();
    assert!(app.settings.open);
    assert!(app.settings.editing.is_none());
    assert_eq!(app.focus, Focus::Settings);
    assert_eq!(app.config.editor_font, None);

    // 输入到一半就关闭浮层：不完整的名称不保留在配置中。
    app.settings_start_editing(Setting::EditorFont);
    app.edit_field(|f| {
        f.select_all();
        f.insert("JetB")
    });
    assert_eq!(app.config.editor_font.as_deref(), Some("JetB"));
    app.close_settings();
    assert_eq!(app.config.editor_font, None);
    assert_eq!(app.focus, Focus::Editor);

    // 再次打开：从第一页的顶部开始。
    app.open_settings();
    assert_eq!(app.settings.selected, Setting::Language);
    assert_eq!(app.settings_layout().page, SettingsPage::General);
    assert_eq!(app.settings.scroll, 0.0);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn adaptive_mix_survives_studio_edits_source_roundtrip_and_installation() {
    use crate::app::settings::theme_studio::{ThemeStudioField, ThemeStudioTab};

    let dir = search_folder("adaptive-studio");
    let mut app = app_with(&dir, false);
    app.open_settings();
    app.settings_show_page(SettingsPage::Appearance);
    app.settings.theme_mixer.seed = 3_u64.wrapping_sub(0x9E37_79B9_7F4A_7C15);
    app.shuffle_theme_mix();
    app.set_theme_choice(ThemeChoice::Dark);
    let preview = app.theme_preview.clone().unwrap();
    let day = preview.variant(false).unwrap();
    app.open_theme_studio();
    assert!(app.settings.theme_studio().unwrap().draft.dark);
    app.theme_studio_set_tab(ThemeStudioTab::Interface);
    for key in [
        "primary_hover",
        "primary_pressed",
        "text_on_accent",
        "hover_text",
        "tab_hover",
        "sidebar_hover",
    ] {
        let index = folio_theme::CHROME_KEYS
            .iter()
            .position(|k| *k == key)
            .unwrap();
        let field = ThemeStudioField::Chrome(index);
        let state = app.settings.theme_studio().unwrap();
        let effective = state.field_effective(field, &preview);
        assert!(folio_theme::parse_color_literal(&effective).is_some());
        app.theme_studio_toggle_picker(field);
        app.theme_studio_picker_apply_swatch(0);
        app.theme_studio_close_picker();
        assert!(
            app.settings
                .theme_studio()
                .unwrap()
                .draft
                .chrome
                .contains_key(key)
        );
        if key == "text_on_accent" {
            // 同色按钮和字色不应绕过可读性校验，清除覆盖后恢复自动推导。
            let studio = app.settings.theme_studio().unwrap();
            assert!(
                studio
                    .diagnostics_errors
                    .iter()
                    .any(|e| e.contains("text_on_accent"))
            );
            app.theme_studio_clear_field(field);
            assert!(
                app.settings
                    .theme_studio()
                    .unwrap()
                    .diagnostics_errors
                    .is_empty()
            );
        }
    }
    app.theme_studio_set_polarity(false);
    app.theme_studio_set_tab(ThemeStudioTab::Source);
    assert!(app.theme_studio_apply_source());
    let draft = &app.settings.theme_studio().unwrap().draft;
    assert!(draft.is_adaptive());
    assert!(!draft.chrome.contains_key("primary_hover"));
    assert_eq!(draft.resolve().unwrap().0.variant(false).unwrap(), day);
    let id = draft.id.clone();
    let source = draft.to_toml();
    let root = dir.join("test-themes");
    crate::theme::install::from_toml(&id, &source, &root).unwrap();
    let (theme, report) = folio_theme::load_dir(&root.join(&id));
    assert!(report.passed(), "{:?}", report.errors);
    let saved = theme.unwrap();
    let draft = draft.clone();
    assert!(app.themes.scan(&root).is_empty());
    app.clear_theme_preview();
    app.activate_saved_draft(&id, &draft);
    assert_eq!(app.configured_theme(false), Some(id.as_str()));
    assert_eq!(app.configured_theme(true), Some(id.as_str()));
    assert_eq!(app.active_theme.meta.id, id);
    assert_eq!(saved.layout, preview.layout);
    assert_eq!(saved.variant(false).unwrap(), day);
    // 旧随机主题仍可原地编辑，重新导出不再写搜索布局开关。
    assert!(!source.contains("compact_search"));
    for value in [true, false] {
        let legacy = source.replace(
            "[layout]\n",
            &format!("[layout]\ncompact_search = {value}\n"),
        );
        assert_ne!(legacy, source);
        std::fs::write(root.join(&id).join("theme.toml"), legacy).unwrap();
        assert!(app.themes.scan(&root).is_empty());
        assert_eq!(
            app.themes.saved_draft(&id, false).unwrap().to_toml(),
            source
        );
    }
    assert!(
        saved
            .variant(true)
            .unwrap()
            .palette
            .interaction
            .primary_hover
            .is_some()
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn theme_studio_layers_locks_presets_field_sync_and_source_roundtrip() {
    let dir = search_folder("theme-studio-roundtrip");
    let mut app = app_with(&dir, false);
    app.open_settings();
    app.settings_show_page(SettingsPage::Appearance);
    app.open_theme_studio();

    // 锁定 Surface 层后重随：底色保持不变，再单层重随 Accent。
    let initial_card = app.settings.theme_studio().unwrap().draft.card.clone();
    let initial_frame = app.settings.theme_studio().unwrap().draft.frame.clone();
    app.theme_studio_toggle_lock(folio_theme::ThemeDimension::Surface);
    app.theme_studio_shuffle();
    assert_eq!(
        app.settings.theme_studio().unwrap().draft.card,
        initial_card
    );
    assert_eq!(
        app.settings.theme_studio().unwrap().draft.frame,
        initial_frame
    );
    let before_accent = app.settings.theme_studio().unwrap().draft.accent.clone();
    app.theme_studio_reroll_layer(folio_theme::ThemeDimension::Accent);
    assert_ne!(
        app.settings.theme_studio().unwrap().draft.accent,
        before_accent
    );

    // 套用内置配色预设与排版风格预设。
    app.theme_studio_apply_builtin(1);
    let expected_card = folio_theme::format_color(
        folio_theme::builtin_themes()[1]
            .variant(false)
            .unwrap()
            .palette
            .editor_bg,
    );
    assert_eq!(
        app.settings.theme_studio().unwrap().draft.card,
        expected_card
    );
    app.theme_studio_apply_style(folio_theme::StylePresetId::Technical);
    assert!(
        app.settings
            .theme_studio()
            .unwrap()
            .draft
            .content_width
            .is_some()
    );

    // 可视化输入框修改颜色并双向同步到 TOML 源码。
    use crate::app::settings::theme_studio::{ThemeStudioField, ThemeStudioTab};
    app.theme_studio_start_field(ThemeStudioField::PaletteAccent);
    assert_eq!(app.focus, Focus::ThemeStudioField);
    app.edit_field(|f| {
        f.select_all();
        f.insert("#2563EB");
        true
    });
    app.theme_studio_commit_field();
    assert_eq!(app.focus, Focus::Settings);
    assert_eq!(app.settings.theme_studio().unwrap().draft.accent, "#2563EB");
    assert!(
        app.settings
            .theme_studio()
            .unwrap()
            .source_editor
            .text()
            .contains("#2563EB")
    );

    // 直接在 TOML 源码编辑器中修改名称并应用回 Studio 草稿与实时预览。
    app.theme_studio_set_tab(ThemeStudioTab::Source);
    let current_name = app.settings.theme_studio().unwrap().draft.name.clone();
    let updated_toml = app
        .settings
        .theme_studio()
        .unwrap()
        .source_editor
        .text()
        .replacen(
            &format!("name = \"{current_name}\""),
            "name = \"Studio Edited\"",
            1,
        );
    app.settings
        .theme_studio_mut()
        .unwrap()
        .source_editor
        .set_text(&updated_toml);
    assert!(app.theme_studio_apply_source());
    assert_eq!(
        app.settings.theme_studio().unwrap().draft.name,
        "Studio Edited"
    );
    assert_eq!(
        app.settings
            .theme_studio()
            .unwrap()
            .preview_theme
            .as_ref()
            .unwrap()
            .meta
            .name,
        "Studio Edited"
    );
    paint(&mut app);

    // 交互式拾色器：打开 UI Token (`top_bar_bg`) 拾色器、拖动调色、切换语义变量与预设色卡。
    use crate::app::settings::theme_studio::StudioColorChannel;
    app.theme_studio_set_tab(ThemeStudioTab::Interface);
    app.theme_studio_toggle_picker(ThemeStudioField::Chrome(0));
    assert!(app.settings.theme_studio().unwrap().color_picker.is_some());
    paint(&mut app);
    let sv_rect = app
        .settings_layout()
        .theme_studio_layout
        .as_ref()
        .and_then(|s| s.picker_channel_rect(StudioColorChannel::Sv))
        .unwrap();
    app.theme_studio_picker_drag(
        StudioColorChannel::Sv,
        sv_rect,
        sv_rect.x + sv_rect.w * 0.75,
        sv_rect.y + sv_rect.h * 0.25,
    );
    app.theme_studio_picker_end_drag();
    let dragged_top_bar = app
        .settings
        .theme_studio()
        .unwrap()
        .draft
        .chrome
        .get("top_bar_bg")
        .cloned()
        .unwrap();
    assert!(dragged_top_bar.starts_with('#'));
    assert!(
        app.settings
            .theme_studio()
            .unwrap()
            .source_editor
            .text()
            .contains(&dragged_top_bar)
    );
    app.theme_studio_picker_apply_semantic(0);
    assert_eq!(
        app.settings
            .theme_studio()
            .unwrap()
            .draft
            .chrome
            .get("top_bar_bg")
            .map(String::as_str),
        Some("$frame")
    );
    app.theme_studio_picker_apply_swatch(0);
    assert_ne!(
        app.settings
            .theme_studio()
            .unwrap()
            .draft
            .chrome
            .get("top_bar_bg")
            .map(String::as_str),
        Some("$frame")
    );
    app.theme_studio_close_picker();

    // 从主题工作室字体槽位下钻至原生字体选择页并无损返回。
    app.theme_studio_set_tab(ThemeStudioTab::Typography);
    app.open_theme_studio_font_subpage(0);
    assert!(app.settings.font_subpage().is_some());
    paint(&mut app);
    if let Some(first_font) = folio_render::installed_fonts()
        .iter()
        .position(|f| f.latin && folio_theme::is_safe_font_family(&f.name))
    {
        let expected_font = folio_render::installed_fonts()[first_font].name.clone();
        app.font_subpage_toggle_family(first_font);
        assert!(app.close_settings_subpage());
        let studio = app.settings.theme_studio().unwrap();
        assert!(studio.draft.ui_font.contains(&expected_font));
        assert!(studio.source_editor.text().contains(&expected_font));
    } else {
        assert!(app.close_settings_subpage());
        assert!(app.settings.theme_studio().is_some());
    }
    paint(&mut app);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn theme_studio_polarity_floating_picker_dismiss_and_input_consistency() {
    use crate::app::settings::theme_studio::{ThemeStudioField, ThemeStudioPart, ThemeStudioTab};
    use crate::layout::theme_studio::StudioRow;

    let maybe_shoot = |app: &mut App, name: &str| {
        if std::env::var_os("PLINTH_SNAPSHOT_DIR").is_some() {
            shoot(app, name);
        } else {
            paint(app);
        }
    };
    let mid = |r: Rect| (r.x + r.w * 0.5, r.y + r.h * 0.5);

    let dir = search_folder("theme-studio-ux");
    let mut app = app_with(&dir, false);
    app.open_settings();
    app.settings_show_page(SettingsPage::Appearance);
    app.open_theme_studio();
    maybe_shoot(&mut app, "01_recipes_light");

    // 1. 还原按钮在无修改时处于禁用态；顶部极性分段开关切换至深色后再点同段保持幂等。
    {
        let studio = app.settings.theme_studio().unwrap();
        assert!(!studio.draft.dark);
        assert_eq!(studio.draft, studio.baseline);
        let layout = app.settings_layout().theme_studio_layout.unwrap();
        let reset_btn = layout
            .action_buttons
            .iter()
            .find(|(part, ..)| *part == ThemeStudioPart::Reset)
            .unwrap();
        assert!(!reset_btn.4);
    }

    let dark_seg = app
        .settings_layout()
        .theme_studio_layout
        .unwrap()
        .polarity_rects[1]
        .1;
    click(&mut app, mid(dark_seg));
    assert!(app.settings.theme_studio().unwrap().draft.dark);
    maybe_shoot(&mut app, "02_recipes_dark");

    // 在深色下做一点改动，再重复点击当前激活的「深色」分段，应保持幂等不清空修改。
    app.theme_studio_start_field(ThemeStudioField::PaletteAccent);
    app.edit_field(|f| {
        f.select_all();
        f.insert("#7C3AED");
        true
    });
    app.theme_studio_commit_field();
    let dark_seg = app
        .settings_layout()
        .theme_studio_layout
        .unwrap()
        .polarity_rects[1]
        .1;
    click(&mut app, mid(dark_seg));
    assert_eq!(app.settings.theme_studio().unwrap().draft.accent, "#7C3AED");

    // 切回浅色后再切到色彩系统标签，对比输入未聚焦与聚焦态。
    let light_seg = app
        .settings_layout()
        .theme_studio_layout
        .unwrap()
        .polarity_rects[0]
        .1;
    click(&mut app, mid(light_seg));
    assert!(!app.settings.theme_studio().unwrap().draft.dark);

    app.theme_studio_set_tab(ThemeStudioTab::Colors);
    maybe_shoot(&mut app, "03_colors_unfocused");

    let field_rect = app
        .settings_layout()
        .theme_studio_layout
        .unwrap()
        .rows
        .iter()
        .find_map(|row| match row {
            StudioRow::ColorField {
                field: ThemeStudioField::PaletteAccent,
                field_rect,
                ..
            } => Some(*field_rect),
            _ => None,
        })
        .unwrap();
    click(&mut app, mid(field_rect));
    assert_eq!(app.focus, Focus::ThemeStudioField);
    maybe_shoot(&mut app, "04_colors_focused");
    app.theme_studio_cancel_field();

    // 2. 点击色块打开悬浮拾色器弹窗：不改变行高布局、内部空白不误关、Esc 仅关弹窗、点击外部关闭。
    let row_y_before: Vec<f32> = app
        .settings_layout()
        .theme_studio_layout
        .unwrap()
        .rows
        .iter()
        .filter_map(|r| match r {
            StudioRow::ColorField { row, .. } => Some(row.y),
            _ => None,
        })
        .collect();

    app.theme_studio_toggle_picker(ThemeStudioField::PaletteAccent);
    maybe_shoot(&mut app, "05_colors_picker_open");

    let ts_layout = app.settings_layout().theme_studio_layout.unwrap();
    let row_y_after: Vec<f32> = ts_layout
        .rows
        .iter()
        .filter_map(|r| match r {
            StudioRow::ColorField { row, .. } => Some(row.y),
            _ => None,
        })
        .collect();
    assert_eq!(row_y_before, row_y_after, "悬浮拾色器不应挤动下方列表行");

    let cp = ts_layout.color_picker.expect("悬浮拾色器已展开");
    assert!(
        ts_layout.full_body.contains(cp.card.x, cp.card.y)
            && cp.card.right() <= ts_layout.full_body.right()
            && cp.card.bottom() <= ts_layout.full_body.bottom()
    );
    // 点弹窗内空白边沿应留在弹窗内。
    click(&mut app, (cp.card.x + 4.0, cp.card.bottom() - 4.0));
    assert!(app.settings.theme_studio().unwrap().color_picker.is_some());

    // Esc 优先关闭悬浮拾色器，而不关闭主题工作室。
    {
        use crate::app::input::keyboard::KeyPress;
        use winit::event::ElementState;
        use winit::keyboard::{Key, KeyLocation, NamedKey, NativeKeyCode, PhysicalKey};
        let esc = KeyPress {
            state: ElementState::Pressed,
            logical_key: Key::Named(NamedKey::Escape),
            physical_key: PhysicalKey::Unidentified(NativeKeyCode::Unidentified),
            location: KeyLocation::Standard,
            text: None,
            repeat: false,
        };
        app.on_key_press(&esc, "", None);
    }
    assert!(app.settings.theme_studio().is_some());
    assert!(app.settings.theme_studio().unwrap().color_picker.is_none());

    // 再次打开后点空白处收起。
    app.theme_studio_toggle_picker(ThemeStudioField::PaletteAccent);
    paint(&mut app);
    let outside = (
        ts_layout.full_body.x + 10.0,
        ts_layout.scroll_body.bottom() - 8.0,
    );
    click(&mut app, outside);
    assert!(app.settings.theme_studio().is_some());
    assert!(app.settings.theme_studio().unwrap().color_picker.is_none());

    // 3. 界面 UI 标签 + 半透明 Token (`popup_border` / `Chrome(12)`) + 底部向上翻转弹窗 + 源码标签。
    app.theme_studio_set_tab(ThemeStudioTab::Interface);
    app.settings.scroll = 460.0;
    app.theme_studio_toggle_picker(ThemeStudioField::Chrome(12));
    maybe_shoot(&mut app, "06_interface_picker_bottom");
    assert!(
        app.settings_layout()
            .theme_studio_layout
            .unwrap()
            .color_picker
            .is_some(),
        "滚到底部的半透明 token 应成功弹出悬浮拾色器"
    );

    app.theme_studio_set_tab(ThemeStudioTab::Typography);
    maybe_shoot(&mut app, "08_typography_tab");

    app.theme_studio_set_tab(ThemeStudioTab::Elements);
    maybe_shoot(&mut app, "09_elements_tab");

    app.theme_studio_set_tab(ThemeStudioTab::Source);
    maybe_shoot(&mut app, "07_source_tab");

    assert!(app.close_theme_studio());
    assert!(app.settings.theme_studio().is_none());
    assert!(app.theme_preview.is_none());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn appearance_typography_accent_and_font_picker_ux() {
    use crate::app::settings::FontFilter;

    let maybe_shoot = |app: &mut App, name: &str| {
        if std::env::var_os("PLINTH_SNAPSHOT_DIR").is_some() {
            shoot(app, name);
        } else {
            paint(app);
        }
    };
    let mid = |r: Rect| (r.x + r.w * 0.5, r.y + r.h * 0.5);

    let dir = search_folder("appearance-ux-v2");
    let mut app = app_with(&dir, false);
    app.open_settings();
    app.settings_show_page(SettingsPage::Appearance);
    // 确保主题预设使用清晰可见的强调色以检查强调色存在感与内联色点
    app.set_accent_color(Some("#3975B1".to_owned()));
    maybe_shoot(&mut app, "v2_01_appearance_light");

    // 1. 验证内容宽度分段控件：[窄 | 标准 | 宽 | 全宽] 与「排版」默认状态恢复按钮
    assert!(app.typography_is_default());
    assert_eq!(app.segmented_index(Setting::ContentWidth), 1);
    assert_eq!(app.markdown_content_width(), 800.0);
    // 上方的主题设置因平台而异，按排版分组的实际位置滚动，让标题和控件都能点击。
    let layout = app.settings_layout();
    app.settings.scroll =
        (layout.typography_reset.unwrap().y - layout.body.y).clamp(0.0, layout.max_scroll());
    maybe_shoot(&mut app, "v2_01b_appearance_typography");
    {
        let layout = app.settings_layout();
        let segs = layout.segment_rects(Setting::ContentWidth).unwrap();
        assert_eq!(segs.len(), 4);
        let narrow = segs[0];
        click(&mut app, mid(narrow));
        assert_eq!(
            app.config.markdown_text_width,
            Some(folio_config::TextWidth::Narrow)
        );
        assert_eq!(
            app.markdown_content_width(),
            crate::app::preview::markdown::laid::NARROW_WIDTH
        );
        click_part(&mut app, SettingsPart::Segment(Setting::ContentWidth, 1));
        assert_eq!(
            app.config.markdown_text_width,
            Some(folio_config::TextWidth::Standard)
        );
    }

    // 2. 验证排版步进器：直接显示带空格单位数值（px/em），支持点击中间数字内联修改与最小/最大边界限制
    assert_eq!(app.setting_value(Setting::MarkdownFontSize).0, "16 px");
    assert_eq!(app.setting_value(Setting::LineHeight).0, "1.6");
    assert_eq!(app.setting_value(Setting::ParagraphSpacing).0, "0.8 em");
    assert_eq!(app.setting_value(Setting::LetterSpacing).0, "0 em");
    let value_rect = StepperParts::new(
        app.settings_layout()
            .row(Setting::MarkdownFontSize)
            .unwrap()
            .control,
    )
    .value;
    click(&mut app, mid(value_rect));
    assert_eq!(app.focus, Focus::Setting);
    assert!(matches!(
        &app.settings.editing,
        Some((Setting::MarkdownFontSize, _))
    ));
    maybe_shoot(&mut app, "v2_03_appearance_stepper_editing");

    app.edit_field(|f| {
        f.select_all();
        f.insert("99");
        true
    });
    app.settings_commit_field();
    assert_eq!(app.config.markdown_font_size, Some(28.0));
    assert!(app.setting_value(Setting::MarkdownFontSize).2);

    app.settings_start_editing(Setting::MarkdownFontSize);
    app.edit_field(|f| {
        f.select_all();
        f.insert("6px");
        true
    });
    app.settings_commit_field();
    assert_eq!(app.config.markdown_font_size, Some(12.0));
    assert!(app.setting_value(Setting::MarkdownFontSize).1);

    app.settings_adjust(Setting::MarkdownFontSize, true);
    assert_eq!(app.config.markdown_font_size, Some(13.0));
    app.settings_adjust(Setting::LineHeight, true);
    assert_eq!(app.setting_value(Setting::LineHeight).0, "1.7");
    assert!(!app.typography_is_default());
    maybe_shoot(&mut app, "v2_01c_appearance_typography_modified");

    // 点击「排版」右侧「恢复默认」后全部排版覆写清空并恢复默认。
    click_part(&mut app, SettingsPart::TypographyReset);
    assert!(app.typography_is_default());
    assert_eq!(app.setting_value(Setting::MarkdownFontSize).0, "16 px");
    assert_eq!(app.setting_value(Setting::LineHeight).0, "1.6");
    assert_eq!(app.markdown_content_width(), 800.0);
    assert_eq!(app.segmented_index(Setting::ContentWidth), 1);

    // 深色模式 + 显式强调色外观预览
    app.settings.scroll = 0.0;
    app.set_theme_choice(ThemeChoice::Dark);
    app.set_accent_color(Some("#B45309".to_owned()));
    maybe_shoot(&mut app, "v2_02_appearance_dark");

    // 3. 字库的推荐、字形和字宽分别独立筛选。
    app.set_theme_choice(ThemeChoice::Light);
    app.set_accent_color(None);
    app.open_font_subpage(Setting::UiFont);
    maybe_shoot(&mut app, "v2_04_font_picker_all");

    app.font_subpage_set_filter(FontFilter::Recommended);
    assert!(!app.filtered_catalog_indices().is_empty());
    maybe_shoot(&mut app, "v2_05_font_picker_recommended");

    app.font_subpage_set_filter(FontFilter::All);
    app.font_subpage_set_filter(FontFilter::Serif);
    maybe_shoot(&mut app, "v2_06_font_picker_serif");

    app.font_subpage_set_filter(FontFilter::All);
    app.font_subpage_set_filter(FontFilter::Monospace);
    maybe_shoot(&mut app, "v2_07_font_picker_mono");

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn accent_changes_refresh_control_colors_and_reuse_unchanged_themes() {
    let mut app = blank_app(false);
    app.config.light_theme = Some("plinth.github".to_owned());
    app.apply_theme(ThemeChoice::Light);
    let before = app.palette.clone();
    let rev = app.theme_rev;
    app.set_accent_color(Some("#8B320F".into()));
    assert!(app.theme_rev > rev);
    assert_ne!(
        app.palette.controls().primary.hover,
        before.controls().primary.hover
    );
    assert_ne!(
        app.palette.popup_ui.controls.primary.pressed,
        before.popup_ui.controls.primary.pressed
    );
    let current = app.palette.clone();
    app.set_accent_color(Some("#8B320F".into()));
    assert!(std::ptr::eq(current.cpui_theme(), app.palette.cpui_theme()));
    app.set_accent_color(None);
    assert_eq!(before.controls(), app.palette.controls());
}

#[test]
fn settings_sidebar_neutral_for_every_adaptive_theme() {
    for (choice, mode) in [(ThemeChoice::Light, "light"), (ThemeChoice::Dark, "dark")] {
        let mut app = blank_app(mode == "dark");
        app.config.ui_animations = Some(false);
        app.settings.standalone = true;
        let side = crate::theme::SETTINGS_W;
        app.frame
            .renderer
            .as_mut()
            .unwrap()
            .resize_offscreen(side, side, SCALE);
        app.open_settings_page(Some(SettingsPage::Appearance));
        let mut baseline = None;
        for theme in folio_theme::builtin_themes() {
            app.config.light_theme = Some(theme.meta.id.clone());
            app.config.dark_theme = app.config.light_theme.clone();
            app.apply_theme(choice);
            let name = theme.meta.id.trim_start_matches("plinth.");
            shoot(&mut app, &format!("settings-{name}-{mode}"));
            let nav = app.settings_layout().nav;
            let split = (nav.right() * SCALE).round() as usize;
            let image = app.frame.renderer.as_ref().unwrap().image().unwrap();
            let pixels: Vec<_> = image
                .pixels
                .chunks_exact(image.width as usize)
                .flat_map(|row| row[..split].iter().copied())
                .collect();
            assert!(!pixels.is_empty());
            let reference = baseline.get_or_insert_with(|| pixels.clone());
            assert_eq!(pixels.len(), reference.len());
            assert_eq!(
                pixels
                    .iter()
                    .zip(reference.iter())
                    .filter(|(a, b)| a != b)
                    .count(),
                0,
                "{name}-{mode}"
            );
        }
    }
}

#[test]
fn builtin_themes_show_english_names_and_keep_chinese_search_aliases() {
    let mut app = blank_app(false);
    for (id, chinese, english) in [
        ("plinth.default", "默认", "Default"),
        ("plinth.github", "尺规", "Compass"),
        ("plinth.newsprint", "活字", "Type"),
        ("plinth.pastel", "云笺", "Cloud"),
        ("plinth.ignorance", "书斋", "Study"),
    ] {
        app.config.light_theme = Some(id.into());
        app.config.dark_theme = Some(id.into());
        assert_eq!(app.theme_dropdown_label(false), english);
        assert_eq!(app.theme_dropdown_label(true), english);
        app.open_theme_picker();
        for query in [chinese, english, id] {
            app.overlays.picker.input.set_text(query);
            app.theme_picker_refresh();
            let picker = &app.overlays.picker;
            let row = &picker.theme_rows()[picker.hits[0]];
            assert_eq!((row.id.as_str(), row.name.as_str()), (id, english));
        }
        app.close_picker();
    }
}

#[test]
fn theme_options_follow_the_active_theme_and_persist_independently() {
    use crate::theme::registry::ThemeRegistry;
    use folio_theme::ThemeOption::{Colorway, Rhythm};

    let path = sample_folder("theme-options").join("config.json");
    let mut app = blank_app(false);
    app.store.config_path = Some(path.clone());
    app.settings.test_theme_tools = true;
    app.config.ui_animations = Some(false);
    app.open_settings_page(Some(SettingsPage::Appearance));
    let colors = Setting::ThemePalette { dark: false };
    let rhythm = Setting::ThemeOption(Rhythm);
    assert_eq!(
        app.settings_layout().colorways[0].unwrap().buttons().len(),
        2
    );
    assert!(!Setting::all(app.settings_modules()).contains(&rhythm));
    let index = |id: &str| {
        ThemeRegistry::builtins()
            .iter()
            .position(|theme| theme.meta.id == id)
            .unwrap()
    };
    let pastel = index("plinth.pastel");
    click_part(&mut app, SettingsPart::Action(Setting::LightTheme));
    shoot(&mut app, "settings-catalog");
    app.run_menu_command(MenuCommand::ThemeBuiltin(pastel));
    assert_eq!(app.active_theme.meta.id, "plinth.pastel");
    assert!(Setting::found(colors.label(), app.settings_modules()).contains(&colors));
    assert!(!Setting::all(app.settings_modules()).contains(&rhythm));
    let original = app.theme_variant().backdrop;
    let rev = app.theme_rev;
    use crate::app::settings::theme_studio::{ThemeStudioField, ThemeStudioTab};
    use crate::layout::settings::themes::ColorwayAction;
    let press = |app: &mut App, action| {
        click_part(app, SettingsPart::Colorway(false, action));
        assert!(app.overlays.context_menu.is_none());
    };
    assert_eq!(
        app.settings_layout().colorways[0].unwrap().buttons().len(),
        5
    );
    press(&mut app, ColorwayAction::Select(1));
    assert_ne!(app.theme_variant().backdrop, original);
    assert!(app.theme_rev > rev);
    assert_eq!(app.config.theme_colorways["plinth.pastel"], "mint");
    for index in [2, 1] {
        press(&mut app, ColorwayAction::Select(index));
        assert_eq!(app.theme_option_index(Colorway), index);
    }
    app.settings.selected = colors;
    app.settings_step(true);
    assert_eq!(app.theme_option_index(Colorway), 2);
    app.settings_step(false);
    app.set_accent_color(Some("#991144".to_owned()));
    press(&mut app, ColorwayAction::ResetAccent);
    assert_eq!(app.config.ui_accent_color, None);
    app.on_mouse_move(0.0, 0.0);
    shoot(&mut app, "pastel-settings");
    let (x, y) = settings_point(
        &app,
        SettingsPart::Colorway(false, ColorwayAction::Customize),
    );
    app.on_mouse_move(x, y);
    shoot(&mut app, "palette-add");
    let mint = app.theme_variant().backdrop;
    press(&mut app, ColorwayAction::Customize);
    let studio = app.settings.theme_studio().unwrap();
    assert_eq!(studio.tab, ThemeStudioTab::Colors);
    assert!(studio.draft.id.starts_with("custom.palette-"));
    assert!(
        studio
            .draft
            .name
            .starts_with(&app.theme_dropdown_label(false))
    );
    assert!(studio.draft.is_adaptive());
    assert_eq!(studio.draft.backdrop, mint);
    assert!(studio.diagnostics_errors.is_empty());
    shoot(&mut app, "pastel-edit");
    app.theme_studio_start_field(ThemeStudioField::BackdropStop(0));
    app.edit_field(|f| {
        f.select_all();
        f.insert("#AABBCC");
        true
    });
    app.theme_studio_commit_field();
    assert_eq!(
        app.theme_variant().backdrop.unwrap().stops[0],
        folio_theme::Rgba::hex(0xAABBCC)
    );
    assert!(app.close_theme_studio());
    assert_eq!(app.theme_variant().backdrop, mint);

    // 同一主题包添加阅读节奏后以新 ID 安装。菜单、持久化和复位均按主题隔离。
    let source = include_str!("../../../../../folio-theme/themes/pastel.toml")
        .replace("plinth.pastel", "demo.reading")
        + "\n[[rhythms]]\nid='relaxed'\nname='Relaxed'\nline_height=1.95\nparagraph_gap=1.3\ncontent_width=624";
    let external = std::sync::Arc::new(
        folio_theme::parse_manifest(&source)
            .and_then(folio_theme::resolve_theme)
            .unwrap(),
    );
    app.themes.set_extension_themes(vec![external.clone()]);
    let custom = app
        .themes
        .custom_entries(false)
        .find(|(_, t)| t.meta.id == "demo.reading")
        .unwrap()
        .0;
    app.select_custom_theme(false, custom);
    assert_eq!(app.theme_dropdown_label(false), external.meta.name);
    assert_eq!(app.theme_option_index(Colorway), 0);
    assert_eq!(app.theme_option_index(Rhythm), 0);
    app.select_theme_option(Colorway, 2, rev);
    assert_eq!(app.theme_option_index(Colorway), 0, "stale menu");
    app.select_theme_option(Colorway, 2, app.theme_rev);
    app.settings_scroll_setting_into_view(rhythm);
    click_part(&mut app, SettingsPart::Action(rhythm));
    app.run_menu_command(MenuCommand::ThemeOption(Rhythm, 1));
    assert_eq!(app.markdown_line_height(), 1.95);
    assert_eq!(app.markdown_content_width(), 624.0);
    app.select_builtin_theme(false, pastel);
    assert_eq!(app.theme_option_index(Colorway), 1);
    app.select_custom_theme(true, custom);
    app.set_theme_choice(ThemeChoice::Dark);
    assert!(app.palette.dark);
    assert_eq!(app.theme_option_index(Colorway), 2);
    assert_eq!(app.markdown_line_height(), 1.95);
    let (config, errors) = Config::load_from(&path);
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(config.theme_colorways["demo.reading"], "sky");
    assert_eq!(config.theme_rhythms["demo.reading"], "relaxed");
    let mut other = blank_app(false);
    other.themes.set_extension_themes(vec![external]);
    other.adopt_config(config);
    assert_eq!(other.active_theme, app.active_theme);
    other.config.markdown_line_height = Some(1.7);
    other.config.markdown_content_width = Some(750);
    other.config.markdown_paragraph_spacing = Some(0.6);
    assert_eq!(other.markdown_line_height(), 1.7);
    assert_eq!(other.markdown_content_width(), 750.0);
    assert_eq!(other.markdown_paragraph_gap(), 0.6);
    app.select_theme_option(Colorway, 0, app.theme_rev);
    assert!(!app.config.theme_colorways.contains_key("demo.reading"));
    assert_eq!(app.theme_option_index(Rhythm), 1);
    app.select_builtin_theme(true, 0);
    assert_eq!(
        app.settings_layout().colorways[1].unwrap().buttons().len(),
        2
    );
    assert!(!Setting::found(rhythm.label(), app.settings_modules()).contains(&rhythm));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn settings_delete_saved_themes_without_selecting_them() {
    use crate::app::{AlertPart, PopupHit};
    use crate::layout::settings::themes::ColorwayAction;
    let dir = sample_folder("palette-management");
    let root = dir.join("themes");
    let mut app = blank_app(false);
    app.store.config_path = Some(dir.join("config.json"));
    app.settings.test_theme_tools = true;
    app.config.ui_animations = Some(false);
    assert!(app.themes.scan(&root).is_empty());
    assert_eq!(app.themes.ensure_directory().unwrap(), root);
    app.open_settings_page(Some(SettingsPage::Appearance));

    app.settings.theme_mixer.seed = 1234;
    click_part(&mut app, SettingsPart::ThemeMixShuffle);
    click_part(&mut app, SettingsPart::ThemeMixSave);
    let mix = app.active_theme.meta.id.clone();
    assert!(mix.starts_with("custom.mix-"));
    let first = app.active_custom_theme_index(false).unwrap();
    click_part(
        &mut app,
        SettingsPart::Colorway(false, ColorwayAction::Customize),
    );
    app.theme_studio_save();
    assert!(app.close_theme_studio());
    let copy = app.active_theme.meta.id.clone();
    assert!(copy.starts_with("custom.palette-"));
    let second = app.active_custom_theme_index(false).unwrap();
    assert_ne!(first, second);
    assert!(root.join(&mix).is_dir());
    assert!(root.join(&copy).is_dir());
    let mid = |r: Rect| (r.x + r.w * 0.5, r.y + r.h * 0.5);
    let delete = |app: &mut App, idx, setting| {
        app.settings_scroll_setting_into_view(setting);
        click_part(app, SettingsPart::Action(setting));
        app.dismiss_notice();
        shoot(
            app,
            if idx == first {
                "saved-themes"
            } else {
                "saved-theme-active"
            },
        );
        let popup = app
            .overlays
            .context_menu
            .as_ref()
            .unwrap()
            .popup
            .as_ref()
            .unwrap();
        let r = popup.levels[0]
            .hits
            .rect_of(&PopupHit::RemoveTheme(idx))
            .unwrap();
        click(app, mid(r));
        assert!(app.overlays.context_menu.is_none());
        assert!(app.overlays.alert.is_some());
        shoot(
            app,
            if idx == first {
                "delete-mix"
            } else {
                "delete-theme"
            },
        );
    };
    let confirm = |app: &mut App| {
        let r = app
            .overlays
            .alert
            .as_ref()
            .unwrap()
            .hits
            .rect_of(&AlertPart::Button(1))
            .unwrap();
        click(app, mid(r));
        assert!(app.overlays.alert.is_none());
    };

    delete(&mut app, first, Setting::LightTheme);
    assert!(app.overlays.alert.as_ref().unwrap().detail.contains(&mix));
    assert!(app.alert_key(
        &winit::keyboard::Key::Named(winit::keyboard::NamedKey::Escape),
        false
    ));
    assert!(root.join(&mix).is_dir());
    assert_eq!(app.active_theme.meta.id, copy);
    delete(&mut app, first, Setting::LightTheme);
    confirm(&mut app);
    assert!(!root.join(&mix).exists());
    assert!(app.themes.find_custom(&mix).is_none());
    assert_eq!(app.active_theme.meta.id, copy);
    assert_eq!(app.configured_theme(true), Some(copy.as_str()));
    app.config
        .theme_colorways
        .insert(copy.clone(), "legacy".into());
    app.config.theme_rhythms.insert(copy.clone(), "wide".into());
    app.config
        .theme_colorways
        .insert("plinth.pastel".into(), "mint".into());
    delete(&mut app, second, Setting::DarkTheme);
    confirm(&mut app);
    assert!(!root.join(&copy).exists());
    assert_eq!(app.active_theme.meta.id, folio_theme::DEFAULT_THEME_ID);
    assert!(app.config.light_theme.is_none() && app.config.dark_theme.is_none());
    assert!(!app.config.theme_colorways.contains_key(&copy));
    assert!(!app.config.theme_rhythms.contains_key(&copy));
    assert_eq!(app.config.theme_colorways["plinth.pastel"], "mint");
}

#[test]
fn font_library_compact_panel_scrolls_without_moving_the_results() {
    let mut app = blank_app(false);
    app.config.ui_animations = Some(false);
    app.settings.standalone = true;
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(660., 420., SCALE);
    app.relayout();
    app.open_settings_page(Some(SettingsPage::Appearance));
    app.open_font_subpage(Setting::BodyFont);
    let layout = |app: &App| app.settings_layout().font_subpage_layout.unwrap();
    let initial = layout(&app);
    let rows = initial.catalog_rows;
    click_part(&mut app, SettingsPart::FontFilters);
    let before = layout(&app).panel.unwrap();
    assert!(before.max_scroll > 0.);
    app.settings_scroll_by(-1000.);
    let after = layout(&app).panel.unwrap();
    assert_eq!(after.offset, after.max_scroll);
    assert_eq!(initial.search, layout(&app).search);
    assert_eq!(initial.sample, layout(&app).sample);
    assert_eq!(before.done, after.done);
    assert_eq!(layout(&app).catalog_rows, rows);
    shoot(&mut app, "font-compact");
    click(&mut app, (after.done.x + 4., after.done.y + 4.));
    click_part(&mut app, SettingsPart::FontSample);
    assert_eq!(app.focus, Focus::FontSample);
    assert!(layout(&app).panel.is_none());
}

#[test]
fn font_library_long_priority_list_and_custom_sample_keep_independent_positions() {
    let mut app = blank_app(false);
    app.config.ui_animations = Some(false);
    app.settings.standalone = true;
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(690., 520., SCALE);
    app.relayout();
    let fonts = folio_render::installed_fonts();
    if fonts.len() < 10 {
        return;
    }
    app.config.markdown_body_font = Some(
        fonts
            .iter()
            .take(8)
            .map(|f| f.name.as_str())
            .collect::<Vec<_>>()
            .join(", "),
    );
    app.open_settings_page(Some(SettingsPage::Appearance));
    app.open_font_subpage(Setting::BodyFont);
    let layout = |app: &App| app.settings_layout().font_subpage_layout.unwrap();
    let first = layout(&app);
    assert_eq!(first.chain_rows.len(), 8);
    assert!(first.chain_max_scroll > 0.);
    let card = first.chain_card;
    let point = (card.x + 15., card.y + 12.);
    app.scroll_target_by(
        app.scroll_target_at(point.0, point.1),
        point,
        false,
        (0., -1000.),
    );
    let end = layout(&app);
    assert_eq!(end.chain_offset, first.chain_max_scroll);
    assert_eq!(end.catalog_rows, first.catalog_rows);
    assert_eq!(end.chain_rows.last().unwrap().row.bottom(), card.bottom());
    assert!(card.bottom() < end.sample.y);
    shoot(&mut app, "font-long");
    click_part(&mut app, SettingsPart::FontFilters);
    let panel = layout(&app).panel.unwrap();
    assert!(
        panel.rect.bottom() < first.filter_toggle.y || panel.rect.y > first.filter_toggle.bottom()
    );
    click_part(&mut app, SettingsPart::FontFilters);
    assert!(layout(&app).panel.is_none());
    app.settings_scroll_by(-480.);
    let top = |app: &App| {
        let layout = layout(app);
        layout
            .catalog_rows
            .iter()
            .find(|(_, r)| r.bottom() > layout.scroll_body.y)
            .unwrap()
            .0
    };
    let anchor = top(&app);
    click_part(&mut app, SettingsPart::FontSample);
    app.edit_field(|field| field.insert("Folio"));
    assert_eq!(top(&app), anchor);
    click_part(&mut app, SettingsPart::FontSampleClear);
    assert_eq!(top(&app), anchor);
    assert_eq!(layout(&app).chain_offset, end.chain_offset);
    click_part(&mut app, SettingsPart::FontChainReset);
    assert!(layout(&app).chain_rows.is_empty());
    assert_eq!(layout(&app).chain_offset, 0.);
}

#[test]
fn font_library_filters_and_sample_are_independent_of_the_fallback_chain() {
    use crate::app::settings::{FontFacet, FontFilter, missing_count};
    use SettingsPart::{FontCatalogFilter as Filter, FontFacet as Facet};
    let mut app = blank_app(false);
    app.config.ui_animations = Some(false);
    app.settings.standalone = true;
    let side = crate::theme::SETTINGS_W;
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(side, side, SCALE);
    app.open_settings_page(Some(SettingsPage::Appearance));
    app.open_font_subpage(Setting::UiFont);
    let original = app.active_font_chain();
    let fonts = folio_render::installed_fonts();
    assert_eq!(app.filtered_catalog_indices().len(), fonts.len());
    shoot(&mut app, "font-library");
    let font_layout = |app: &App| app.settings_layout().font_subpage_layout.unwrap();
    let initial = font_layout(&app);
    use winit::keyboard::{Key, KeyLocation, NamedKey, NativeKeyCode, PhysicalKey};
    let press = |app: &mut App, key| {
        app.on_key_press(
            &crate::app::input::keyboard::KeyPress {
                state: winit::event::ElementState::Pressed,
                logical_key: Key::Named(key),
                physical_key: PhysicalKey::Unidentified(NativeKeyCode::Unidentified),
                location: KeyLocation::Standard,
                text: None,
                repeat: false,
            },
            "",
            None,
        );
    };
    if app.settings_scroll_area().1 > 0.0 {
        press(&mut app, NamedKey::ArrowDown);
        assert!(app.settings.scroll > 0.0);
        press(&mut app, NamedKey::ArrowUp);
        assert_eq!(app.settings.scroll, 0.0);
        press(&mut app, NamedKey::PageDown);
        assert!(app.settings.scroll > 0.0);
        let scrolled = font_layout(&app);
        assert_eq!(initial.search, scrolled.search);
        assert_eq!(initial.sample, scrolled.sample);
        assert_eq!(initial.filter_toggle, scrolled.filter_toggle);
        assert!(scrolled.catalog_rows[0].1.y < initial.catalog_rows[0].1.y);
        assert_eq!(
            scrolled.part_at(scrolled.filter_toggle.x + 4., scrolled.filter_toggle.y + 4.),
            Some(SettingsPart::FontFilters)
        );
        shoot(&mut app, "font-scrolled");
        press(&mut app, NamedKey::PageUp);
        assert_eq!(app.settings.scroll, 0.0);
    }
    press(&mut app, NamedKey::Tab);
    assert_eq!(app.focus, Focus::FontSearch);
    press(&mut app, NamedKey::Tab);
    assert_eq!(app.focus, Focus::FontSample);
    press(&mut app, NamedKey::Enter);
    assert_eq!(app.focus, Focus::Settings);
    assert!(initial.panel.is_none());
    click_part(&mut app, SettingsPart::FontFilters);
    let expanded = font_layout(&app);
    assert!(expanded.panel.is_some());
    let panel = expanded.panel.as_ref().unwrap();
    assert!(panel.rect.y > expanded.filter_toggle.bottom());
    assert!(panel.viewport.bottom() <= panel.done.y);
    assert!(initial.chain_rows.is_empty());
    assert!(
        initial.sample.bottom() < initial.search.y
            && initial.search.bottom() < initial.catalog_card.y
    );
    assert!(
        app.settings
            .font_subpage()
            .unwrap()
            .specimen()
            .contains(crate::layout::product_name())
    );
    let charset = crate::app::settings::FontSubpageState::CHARSET.concat();
    assert!((' '..='~').all(|c| charset.contains(c)));
    assert_eq!(expanded.catalog_rows, initial.catalog_rows);
    assert_eq!(expanded.scroll_body, initial.scroll_body);
    shoot(&mut app, "font-languages");
    click_part(&mut app, Filter(FontFilter::Simplified));
    assert!(
        app.settings
            .font_subpage()
            .unwrap()
            .specimen()
            .contains("简")
    );
    click_part(&mut app, Filter(FontFilter::Serif));
    let subset = app.filtered_catalog_indices();
    assert!(
        subset
            .iter()
            .all(|&i| fonts[i].serif && fonts[i].covers('简'))
    );
    #[cfg(target_os = "macos")]
    assert!(!subset.is_empty());
    app.settings_scroll_by(-900.);
    click_part(&mut app, SettingsPart::FontSample);
    assert_eq!(app.focus, Focus::FontSample);
    let text = "山色有无中 · Chapter 01";
    app.edit_field(|field| field.insert(text));
    assert!(font_layout(&app).panel.is_none());
    shoot(&mut app, "font-custom");
    click_part(&mut app, SettingsPart::FontFilters);
    click_part(&mut app, Filter(FontFilter::Complete));
    let filtered = app.filtered_catalog_indices();
    assert_eq!(
        filtered,
        subset
            .into_iter()
            .filter(|&i| missing_count(&fonts[i], text) == 0)
            .collect::<Vec<_>>()
    );
    shoot(&mut app, "font-comparison");
    app.settings_scroll_by(900.);
    click_part(&mut app, Facet(FontFacet::Shape));
    let filters = &app.settings.font_subpage().unwrap().filters;
    assert!(!filters.active(FontFilter::Serif));
    assert!(filters.active(FontFilter::Simplified) && filters.active(FontFilter::Complete));
    press(&mut app, NamedKey::Escape);
    assert!(font_layout(&app).panel.is_none());
    assert_eq!(app.settings.font_subpage().unwrap().specimen(), text);
    click_part(&mut app, SettingsPart::FontFilters);
    click_part(&mut app, Filter(FontFilter::All));
    assert_eq!(app.settings.font_subpage().unwrap().specimen(), text);
    click_part(&mut app, SettingsPart::FontSampleClear);
    assert!(font_layout(&app).panel.is_none());
    assert!(app.settings.font_subpage().unwrap().show_charset());
    click_part(&mut app, SettingsPart::FontFilters);
    assert_eq!(app.filtered_catalog_indices().len(), fonts.len());
    click_part(&mut app, Filter(FontFilter::Tag(FontTag::Pixel)));
    let done = font_layout(&app).panel.unwrap().done;
    click(&mut app, (done.x + 5., done.y + 5.));
    assert!(font_layout(&app).panel.is_none());
    shoot(&mut app, "font-pixel");
    if let Some((_, row)) = font_layout(&app).catalog_rows.first() {
        app.on_mouse_move(row.x + 12., row.y + 15.);
        shoot(&mut app, "font-hover");
        assert_eq!(app.active_font_chain(), original);
    }
    let pixel = app.filtered_catalog_indices();
    for name in ["Zpix", "Silver", "Departure Mono"] {
        if let Some(i) = folio_render::find_installed_family(name) {
            assert!(pixel.contains(&i));
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    if let Some((_, row)) = font_layout(&app).catalog_rows.first() {
        right_click(&mut app, (row.x + 24.0, row.y + 12.0));
        let pixel_tag = MenuCommand::FontTag(FontTag::Pixel, true);
        assert!(menu_commands(&app).contains(&(pixel_tag, true)));
        assert!(app.menu_checked(pixel_tag));
        press(&mut app, NamedKey::Escape);
        assert_eq!(app.active_font_chain(), original);
    }
    click_part(&mut app, SettingsPart::FontFilters);
    app.settings_scroll_by(-900.);
    click_part(&mut app, Filter(FontFilter::Complete));
    assert!(
        app.filtered_catalog_indices()
            .iter()
            .all(|i| pixel.contains(i))
    );
    shoot(&mut app, "font-pixel-covered");
    click_part(&mut app, Filter(FontFilter::All));
    click_part(&mut app, SettingsPart::FontCatalogSearch);
    app.edit_field(|field| field.insert("__no_such_family_39187__"));
    assert!(app.filtered_catalog_indices().is_empty());
    click_part(&mut app, SettingsPart::FontCatalogSearchClear);
    assert_eq!(app.active_font_chain(), original);
    assert!(app.close_font_subpage());
    for (setting, name) in [
        (Setting::BodyFont, "font-body"),
        (Setting::HeadingFont, "font-heading"),
    ] {
        app.open_font_subpage(setting);
        shoot(&mut app, name);
        assert!(app.close_font_subpage());
    }
    app.apply_theme(ThemeChoice::Dark);
    app.open_font_subpage(Setting::CodeFont);
    assert!(
        app.filtered_catalog_indices()
            .iter()
            .all(|&i| fonts[i].monospace)
    );
    click_part(&mut app, SettingsPart::FontFilters);
    app.settings_scroll_by(-900.);
    click_part(&mut app, Filter(FontFilter::Recommended));
    app.settings_scroll_by(900.);
    click_part(&mut app, Filter(FontFilter::Tag(FontTag::Code)));
    shoot(&mut app, "font-panel-dark");
    let header = font_layout(&app).chain_header;
    click(&mut app, (header.x + 8., header.y - 2.));
    assert!(font_layout(&app).panel.is_none());
    shoot(&mut app, "font-code");
    if let Some((_, row)) = font_layout(&app)
        .catalog_rows
        .iter()
        .find(|(idx, r)| fonts[*idx].matches_name("Departure Mono") && r.y + 12. < side)
    {
        app.on_mouse_move(row.x + 10., row.y + 10.);
        shoot(&mut app, "font-code-hover");
        assert!(app.active_font_chain().is_empty());
    }
    let indices = app.filtered_catalog_indices();
    if let Some(&idx) = indices.first() {
        click_part(&mut app, SettingsPart::FontCatalogRow(idx));
        let selected = font_layout(&app);
        assert_eq!(selected.chain_rows.len(), 1);
        assert!(
            selected.chain_card.bottom() < selected.sample.y && !selected.catalog_rows.is_empty()
        );
        shoot(&mut app, "font-selected");
        if let Some(&second) = indices.get(1) {
            click_part(&mut app, SettingsPart::FontCatalogRow(second));
            assert_eq!(app.active_font_chain_position(&fonts[second].name), Some(0));
            assert_eq!(app.active_font_chain_position(&fonts[idx].name), Some(1));
            let from = settings_point(&app, SettingsPart::FontChainDrag(0));
            let to = settings_point(&app, SettingsPart::FontChainDrag(1));
            let order = app.active_font_chain();
            for cancel in [true, false] {
                app.on_mouse_move(from.0, from.1);
                app.on_mouse_down(MouseButton::Left);
                app.on_mouse_move(to.0, to.1);
                assert_eq!(app.active_font_chain(), order);
                if cancel {
                    press(&mut app, NamedKey::Escape);
                } else {
                    shoot(&mut app, "font-reorder");
                }
                app.on_mouse_up(MouseButton::Left);
                assert!(app.font_chain_drag().is_none());
                if cancel {
                    assert_eq!(app.active_font_chain(), order);
                }
            }
            assert_eq!(app.active_font_chain_position(&fonts[idx].name), Some(0));
            assert_eq!(app.active_font_chain_position(&fonts[second].name), Some(1));
            shoot(&mut app, "font-chain");
            click_part(&mut app, SettingsPart::FontChainRemove(1));
        }
        click_part(&mut app, SettingsPart::FontChainRemove(0));
        assert!(font_layout(&app).chain_rows.is_empty());
        assert!(app.active_font_chain().is_empty());
    }
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn font_library_online_is_browsable_offline() {
    use crate::app::settings::{FontFilter, FontTab};
    use crate::font_library::{Failure, PACKAGES, Status};
    let mut app = blank_app(false);
    app.config.ui_animations = Some(false);
    app.settings.standalone = true;
    let side = crate::theme::SETTINGS_W;
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(side, side, SCALE);
    app.open_settings_page(Some(SettingsPage::Appearance));
    app.open_font_subpage(Setting::UiFont);
    let original = app.active_font_chain();
    click_part(&mut app, SettingsPart::FontFilters);
    click_part(&mut app, SettingsPart::FontTab(FontTab::Online));
    let rows = app.filtered_catalog_indices();
    assert_eq!(rows.len(), PACKAGES.len());
    let layout = app.settings_layout().font_subpage_layout.unwrap();
    let panel = layout.panel.as_ref().unwrap();
    for tab in FontTab::ALL {
        let part = SettingsPart::FontTab(tab);
        let r = panel.chips.iter().find(|(p, _)| *p == part).unwrap().1;
        assert!(r.x > panel.rect.x && r.right() < panel.rect.right());
        assert_eq!(layout.part_at(r.x + 4., r.y + 4.), Some(part));
    }
    click_part(&mut app, SettingsPart::FontFilters);
    let layout = app.settings_layout().font_subpage_layout.unwrap();
    let (first, row) = layout.catalog_rows[0];
    let b = crate::layout::FontSubpageLayout::package_button(row);
    assert_eq!(
        layout.part_at(b.x + 5., b.y + 5.),
        Some(SettingsPart::FontPackageAction(first))
    );
    shoot(&mut app, "font-online");
    {
        let mut library = app.link.shared.font_library.borrow_mut();
        library.transfers.insert(rows[0], Status::Progress(46));
        library
            .transfers
            .insert(rows[1], Status::Failed(Failure::Network));
    }
    shoot(&mut app, "font-online-progress");
    app.font_subpage_set_filter(FontFilter::Tag(FontTag::Pixel));
    assert_eq!(app.filtered_catalog_indices().len(), 2);
    app.font_subpage_set_filter(FontFilter::Monospace);
    assert_eq!(app.filtered_catalog_indices().len(), 1);
    app.font_subpage_set_filter(FontFilter::All);
    assert_eq!(app.settings.font_subpage().unwrap().tab, FontTab::Local);
    app.font_switch_tab(FontTab::Online);
    app.settings
        .font_subpage_mut()
        .unwrap()
        .search
        .set_text("更纱黑体");
    let matches = app.filtered_catalog_indices();
    assert!(
        matches
            .iter()
            .any(|&idx| PACKAGES[idx].family == "Sarasa Mono SC")
    );
    app.font_subpage_submit_custom();
    assert_eq!(app.active_font_chain(), original);
    click_part(&mut app, SettingsPart::FontFilters);
    click_part(&mut app, SettingsPart::FontTab(FontTab::Downloaded));
    assert_eq!(
        app.settings.font_subpage().unwrap().search.text(),
        "更纱黑体"
    );
    click_part(&mut app, SettingsPart::FontCatalogSearchClear);
    assert!(
        app.settings_layout()
            .font_subpage_layout
            .unwrap()
            .panel
            .is_none()
    );
    assert!(app.filtered_catalog_indices().is_empty());
    shoot(&mut app, "font-downloaded-empty");
    let layout = app.settings_layout().font_subpage_layout.unwrap();
    assert!(layout.empty_library);
    let browse = layout.browse.unwrap();
    assert_eq!(
        layout.part_at(browse.x + 2., browse.y + 2.),
        Some(SettingsPart::FontTab(FontTab::Online))
    );
    click_part(&mut app, SettingsPart::FontFilters);
    let layout = app.settings_layout().font_subpage_layout.unwrap();
    let panel = layout.panel.as_ref().unwrap();
    assert_eq!(
        layout.part_at(panel.import.x + 2., panel.import.y + 2.),
        Some(SettingsPart::FontImport)
    );
    click_part(&mut app, SettingsPart::FontTab(FontTab::Online));
    assert_eq!(app.filtered_catalog_indices(), rows);
    click_part(&mut app, SettingsPart::FontTab(FontTab::Local));
    assert_eq!(
        app.filtered_catalog_indices().len(),
        folio_render::installed_fonts().len()
    );
}

#[cfg(target_os = "macos")]
#[test]
fn workspace_surface_choices_sync_between_settings_and_the_writing_window() {
    use folio_config::SurfaceStyle::{Card, Flat};
    let (mut folio, main, key, path) = interface_windows("settings-surfaces");
    let settings = folio.app(key);
    let layout = settings.settings_layout();
    settings.settings.scroll =
        (layout.row(Setting::EditorSurface).unwrap().row.y - layout.body.y - 72.0)
            .clamp(0.0, layout.max_scroll());
    paint_once(settings);
    click_part(settings, SettingsPart::Segment(Setting::EditorSurface, 1));
    click_part(settings, SettingsPart::Segment(Setting::SidebarSurface, 2));
    shoot(settings, "settings-surfaces");
    folio.settle_for_test();
    for config in [&folio.app(main).config, &Config::load_from(&path).0] {
        assert_eq!(config.ui_editor_surface, Some(Flat));
        assert_eq!(config.ui_sidebar_surface, Some(Card));
    }
}

#[cfg(all(target_os = "macos", feature = "experimental-modules"))]
#[test]
fn plugin_file_icons_are_selected_persisted_and_fall_back_when_disabled() {
    use crate::app::file_icons::{FileIcon, IconTarget};
    let (mut folio, _, key, path) = interface_windows("plugin-file-icons");
    let settings = folio.app(key);
    let root = path.parent().unwrap().join("test-packages");
    let pack = root.join("acme.example");
    std::fs::create_dir_all(&pack).unwrap();
    std::fs::write(pack.join("plugin.json"),r#"{"id":"acme.example","name":"Example","version":"1.0.0","winc":">=0.3.0","contributes":{"iconThemes":[{"id":"ink","label":"Ink","path":"theme.json"}]}}"#).unwrap();
    std::fs::write(
        pack.join("theme.json"),
        r#"{"defaults":{"fileExtensions":{"md":"note.svg"}}}"#,
    )
    .unwrap();
    std::fs::write(
        pack.join("note.svg"),
        r#"<svg width="16" height="16"><rect width="16" height="16" fill="red"/></svg>"#,
    )
    .unwrap();
    let legacy = root.join("acme.legacy");
    std::fs::create_dir_all(legacy.join("templates")).unwrap();
    std::fs::write(
        legacy.join("plinth-extension.toml"),
        r#"schema_version = 1
id = "acme.legacy"
version = "1.0.0"
name = "Legacy"
author = "Folio"
description = "Old template pack"
[contributes]
templates = "templates"
"#,
    )
    .unwrap();
    std::fs::write(legacy.join("templates/one.md"), "# Markdown").unwrap();
    let bad = root.join("bad");
    std::fs::create_dir_all(&bad).unwrap();
    std::fs::write(bad.join("plugin.json"), "{").unwrap();
    settings.config.experimental_extensions = Some(true);
    settings.extensions.scan_dir(&root);
    assert_eq!(settings.extensions.entries.len(), 3);
    assert!(
        settings
            .extensions
            .entries
            .iter()
            .any(|e| e.id == "bad" && !e.is_valid())
    );
    assert!(
        settings
            .extensions
            .entries
            .iter()
            .any(|e| e.id == "acme.legacy" && e.is_valid())
    );
    let item = Setting::FileIconThemes;
    settings.settings.cache = None;
    assert!(settings.settings_layout().row(item).is_some());
    settings.settings_scroll_setting_into_view(item);
    paint_once(settings);
    settings.settings_open_menu(item);
    let index = crate::app::file_icons::BUILTIN_FILE_ICONS.len();
    assert!(menu_commands(settings).contains(&(MenuCommand::FileIconTheme(index), true)));
    settings.run_menu_command(MenuCommand::FileIconTheme(index));
    assert_eq!(settings.settings_popup_label(item), "Ink");
    assert_eq!(
        Config::load_from(&path).0.ui_file_icon_theme.as_deref(),
        Some("acme.example:ink")
    );
    let note = IconTarget::File("dir/README.md");
    let FileIcon::Bitmap(custom) = settings.file_icons().resolve(note) else {
        panic!("missing plugin icon");
    };
    assert!(matches!(
        settings.file_icons().resolve(IconTarget::File("note.rs")),
        FileIcon::Glyph(..)
    ));
    settings.extensions.state.set_enabled("acme.example", false);
    settings.extensions.scan_dir(&root);
    assert_eq!(settings.icon_pack_count(), 0);
    assert!(matches!(
        settings.file_icons().resolve(note),
        FileIcon::Bitmap(p) if !std::rc::Rc::ptr_eq(&p, &custom)
    ));
    settings.choose_file_icons(1);
    assert_eq!(Config::load_from(&path).0.ui_file_icon_theme, None);
}

#[test]
fn appearance_uses_only_colorways_supplied_by_each_theme() {
    use crate::layout::settings::themes::ColorwayAction::{Saved, Select};
    use crate::theme::registry::ThemeRegistry;
    let dir = sample_folder("appearance-palette");
    let path = dir.join("config.json");
    let mut app = blank_app(false);
    // 标准版启用性能面板也不能让配色区多出自定义按钮。
    app.config.ui_developer_mode = Some(!cfg!(feature = "experimental-modules"));
    app.panels.sidebar.legacy_chrome = false;
    app.settings.standalone = true;
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(720.0, 748.0, SCALE);
    app.config.ui_animations = Some(false);
    app.store.config_path = Some(path.clone());
    app.relayout();
    app.open_settings_page(Some(SettingsPage::Appearance));
    app.on_mouse_move(0.0, 0.0);
    app.set_theme_choice(ThemeChoice::Light);
    let index = |id: &str| {
        ThemeRegistry::builtins()
            .iter()
            .position(|theme| theme.meta.id == id)
            .unwrap()
    };
    let cloud = index("plinth.pastel");
    let study = index("plinth.ignorance");
    let row = |dark| Setting::ThemePalette { dark };
    let chip = |dark, i| SettingsPart::Colorway(dark, Select(i));
    let hover = |app: &mut App, part| {
        let (x, y) = settings_point(app, part);
        app.on_mouse_move(x, y);
    };
    let layout = app.settings_layout();
    assert!(layout.row(Setting::ThemeStudio).is_none());
    assert_eq!(layout.theme_bar.shuffle.w, 0.0);
    assert!(layout.colorways.iter().all(Option::is_none));
    let segments = layout.segment_rects(Setting::Theme).unwrap();
    assert_eq!(segments.len(), 3);
    assert!(segments[1].x - segments[0].x <= 32.0);
    app.select_builtin_theme(false, index("plinth.github"));
    app.select_builtin_theme(true, index("plinth.newsprint"));
    assert!(!Setting::all(app.settings_modules()).contains(&row(false)));
    assert!(app.settings_layout().colorways.iter().all(Option::is_none));
    shoot(&mut app, "native-fixed");

    app.select_builtin_theme(false, cloud);
    app.select_builtin_theme(true, study);
    let layout = app.settings_layout();
    for (dark, count) in [(false, 4), (true, 8)] {
        let parts = layout.colorways[dark as usize].unwrap();
        assert_eq!(parts.buttons().len(), count);
        for (action, hit) in parts.buttons() {
            assert_eq!(
                layout.part_at(hit.x + hit.w / 2.0, hit.y + hit.h / 2.0),
                Some(SettingsPart::Colorway(dark, action))
            );
        }
    }
    shoot(&mut app, "native-colors");
    let original = app.palette.base;
    let backdrop = app.theme_variant().backdrop;
    let config = app.config.clone();
    hover(&mut app, chip(false, 1));
    assert_ne!(app.theme_variant().backdrop, backdrop);
    assert_eq!(app.palette.text, original.text);
    assert_eq!(app.palette.editor_bg, original.editor_bg);
    assert_eq!(app.config, config);
    shoot(&mut app, "native-hover");
    app.cursor_left();
    assert_eq!(app.palette.base, original);
    assert_eq!(app.theme_variant().backdrop, backdrop);
    hover(&mut app, chip(true, 1));
    assert_eq!(app.palette.base, original);
    shoot(&mut app, "native-inactive");
    click_part(&mut app, chip(true, 1));
    assert_eq!(app.config.theme_colorways["plinth.ignorance"], "pine");
    assert_eq!(app.palette.base, original);
    click_part(&mut app, chip(false, 1));
    app.on_mouse_move(0.0, 0.0);
    assert_eq!(app.config.theme_colorways["plinth.pastel"], "mint");
    let mint = app.theme_variant().backdrop;
    assert_ne!(mint, backdrop);
    assert_eq!(
        Config::load_from(&path).0.theme_colorways,
        app.config.theme_colorways
    );
    app.settings_step(true);
    assert_eq!(app.config.theme_colorways["plinth.pastel"], "sky");
    app.settings_step(false);
    assert_eq!(app.theme_variant().backdrop, mint);
    click_part(&mut app, SettingsPart::Segment(Setting::Theme, 2));
    assert_eq!(
        app.theme_option_index(folio_theme::ThemeOption::Colorway),
        1
    );
    app.frame
        .renderer
        .as_mut()
        .unwrap()
        .resize_offscreen(620.0, 748.0, SCALE);
    app.relayout();
    app.on_mouse_move(0.0, 0.0);
    shoot(&mut app, "native-dark");
    app.select_builtin_theme(true, cloud);
    assert!(app.settings_layout().colorways[1].is_none());
    assert!(!Setting::all(app.settings_modules()).contains(&row(true)));
    click_part(&mut app, chip(false, 3));
    assert_eq!(
        app.theme_option_index(folio_theme::ThemeOption::Colorway),
        3
    );
    app.on_mouse_move(0.0, 0.0);
    shoot(&mut app, "native-shared");
    click_part(&mut app, SettingsPart::Segment(Setting::Theme, 1));
    assert_eq!(
        app.theme_option_index(folio_theme::ThemeOption::Colorway),
        3
    );
    app.select_builtin_theme(true, study);
    assert_eq!(app.config.theme_colorways["plinth.ignorance"], "pine");

    let key = "plinth.pastel.light.background";
    app.config.theme_colors.insert(key.into(), "#FAF7F0".into());
    app.apply_theme(ThemeChoice::Light);
    let saved = app.palette.editor_bg;
    let saved_backdrop = app.theme_variant().backdrop;
    hover(&mut app, chip(false, 0));
    assert_ne!(app.palette.editor_bg, saved);
    assert_eq!(app.config.theme_colors[key], "#FAF7F0");
    app.on_mouse_move(0.0, 0.0);
    assert_eq!(app.palette.editor_bg, saved);
    click_part(&mut app, chip(false, 0));
    assert_eq!(app.palette.base, original);
    assert!(!app.config.theme_colorways.contains_key("plinth.pastel"));
    let restore = SettingsPart::Colorway(false, Saved);
    hover(&mut app, restore);
    assert_eq!(app.theme_variant().backdrop, saved_backdrop);
    assert_eq!(app.palette.editor_bg, saved);
    click_part(&mut app, restore);
    assert_eq!(app.theme_variant().backdrop, saved_backdrop);
    assert_eq!(app.config.theme_colorways["plinth.pastel"], "rose");
    assert_eq!(app.palette.editor_bg, saved);
    assert_eq!(Config::load_from(&path).0.theme_colors[key], "#FAF7F0");
    hover(&mut app, chip(false, 1));
    app.close_settings();
    assert_eq!(app.palette.editor_bg, saved);
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(target_os = "macos")]
#[test]
fn colorway_preview_reaches_the_editor_without_writing_config() {
    use crate::layout::settings::themes::ColorwayAction::Select;
    let (mut folio, main, key, path) = interface_windows("colorway-windows");
    let settings = folio.app(key);
    settings.open_settings_page(Some(SettingsPage::Appearance));
    settings.set_theme_choice(ThemeChoice::Light);
    let cloud = crate::theme::registry::ThemeRegistry::builtins()
        .iter()
        .position(|theme| theme.meta.id == "plinth.pastel")
        .unwrap();
    settings.select_builtin_theme(false, cloud);
    folio.settle_for_test();

    let backdrop = folio.app(main).theme_variant().backdrop;
    let persisted = std::fs::read(&path).unwrap();
    let chip = SettingsPart::Colorway(false, Select(1));
    let (x, y) = settings_point(folio.app(key), chip);
    folio.app(key).on_mouse_move(x, y);
    folio.settle_for_test();
    let mint = folio.app(main).theme_variant().backdrop;
    assert_ne!(mint, backdrop);
    assert_eq!(std::fs::read(&path).unwrap(), persisted);

    folio.app(key).cursor_left();
    folio.settle_for_test();
    assert_eq!(folio.app(main).theme_variant().backdrop, backdrop);
    folio.app(key).on_mouse_move(x, y);
    click_part(folio.app(key), chip);
    folio.settle_for_test();
    assert_eq!(folio.app(main).theme_variant().backdrop, mint);
    assert_eq!(
        Config::load_from(&path).0.theme_colorways["plinth.pastel"],
        "mint"
    );
}
