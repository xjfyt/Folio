//! Compact file navigation for local writing windows.

use super::*;
use crate::app::workspace::notebook::SidebarTarget;
use folio_i18n::t;

pub(super) fn draw_top_tools(app: &App, frame: &mut Frame<'_>) {
    if crate::view::sidebar_has_custom_surface(app) {
        return;
    }
    let clip = app.layout.sidebar;
    if clip.y < 0.5 {
        let top_bar = Rect::new(clip.x, 0.0, clip.w, TOP_BAR_END);
        if crate::view::sidebar_backdrop_translucent(app) {
            frame.clear_rect_clipped(top_bar, crate::view::sidebar_vibrancy_tint(app), clip);
        } else {
            frame.rect_clipped(top_bar, crate::view::workspace_sidebar_bg(app), 0.0, clip);
        }
    }
}

/// 工作区切换、统一搜索和新建菜单位于侧栏首行。
pub(super) fn draw_workspace_header(app: &App, frame: &mut Frame<'_>) {
    let Some(root) = app.editor.root() else {
        return;
    };
    let p = &app.palette;
    let nav = &app.panels.sidebar.navigation;
    let clip = app.layout.sidebar;
    let folders_open = app.notebook_menu_open(SidebarTarget::FolderMenu);

    let switcher = nav.folder_menu;
    if switcher.w > 0.0 && switcher.h > 0.0 {
        let hovered = app.shell_hovered(switcher, clip);
        if hovered || folders_open {
            glass::control(app, frame, switcher, RADIUS_TAB, folders_open, clip);
        }
        let base_name = app
            .workspaces
            .find_by_path(root)
            .map(|w| w.name.clone())
            .unwrap_or_else(|| folio_editor::display_name(root).into_owned());
        let raw_name = match app.editor.workspace.as_ref() {
            Some(ws) if !ws.extra_folders().is_empty() => {
                ws.alias().map(str::to_owned).unwrap_or_else(|| {
                    t!(
                        "workspace-group-count",
                        name = base_name,
                        count = ws.extra_folders().len()
                    )
                })
            }
            _ => base_name,
        };
        let cy = center(switcher).1;
        let kind_icon = match app.workspace_menu_icon_kind(root) {
            crate::app::WorkspaceMenuIcon::Builtin => (icons::UiIcon::Bookmark, p.accent),
            crate::app::WorkspaceMenuIcon::Cloud => (icons::UiIcon::Cloud, p.accent),
            crate::app::WorkspaceMenuIcon::Local => (icons::UiIcon::Folder, p.text_muted),
        };
        icons::with_emphasized(true, || {
            icons::ui(
                frame,
                kind_icon.0,
                (switcher.x + 12.0, cy),
                14.5,
                kind_icon.1,
                switcher,
            );
        });

        let size = app.fonts.ui;
        let name_x = switcher.x + 25.0;
        let max_w = (switcher.right() - 20.0 - name_x).max(0.0);
        let semibold = folio_render::Faux {
            bold: false,
            italic: false,
            weight: Some(600),
        };
        let label = crate::layout::fit_text(&raw_name, max_w, false, |text| {
            frame.measure_faux(FontKind::Ui, semibold, size, text)
        });
        let name_base = super::super::text::ui_baseline(app, switcher, size);
        let name_end = frame.text_faux(
            FontKind::Ui,
            semibold,
            size,
            name_x,
            name_base,
            &label,
            p.text,
            switcher,
        );
        let chev_color = if hovered || folders_open {
            p.text
        } else {
            p.chrome_icon()
        };
        icons::chevron(
            frame,
            (name_end + 7.0, cy + 0.5),
            5.5,
            crate::icons::Direction::Down,
            chev_color,
            switcher,
        );
    }

    let new_menu = nav.new_menu;
    if new_menu.w > 0.0 && new_menu.h > 0.0 {
        let new_open = app.notebook_menu_open(SidebarTarget::NewMenu);
        let new_hovered = app.shell_hovered(new_menu, clip);
        if new_hovered || new_open {
            glass::control(app, frame, new_menu, new_menu.h * 0.5, new_open, clip);
        }
        let color = if new_open || new_hovered {
            p.text
        } else {
            p.chrome_icon()
        };
        icons::with_emphasized(new_open, || {
            icons::compose_new(frame, center(new_menu), color, new_menu);
        });
    }

    let search = nav.search;
    if search.w > 0.0 && search.h > 0.0 {
        let hovered = app.shell_hovered(search, clip);
        let colors = p.sidebar.row.resolve(false, hovered);
        if hovered {
            glass::control(app, frame, search, search.h * 0.5, false, clip);
        }
        icons::ui(
            frame,
            icons::UiIcon::Search,
            center(search),
            15.0,
            colors.foreground,
            search,
        );
    }
}

/// 绘制写作侧栏分组标题（「置顶 / 最近 / 文档」）：左对齐小号半粗体标题，悬停或已折叠时在文字后显示折叠箭头。
fn draw_section_heading(
    app: &App,
    frame: &mut Frame<'_>,
    row: Rect,
    title: &str,
    max_title_right: f32,
    collapsed: bool,
    hovered: bool,
) {
    let p = &app.palette;
    let clip = app
        .sidebar_card()
        .map_or(app.layout.sidebar, |(rect, _)| rect);
    let text_x = clip.x + 14.0;
    let chevron_space = if collapsed || hovered { 18.0 } else { 0.0 };
    let max_w = (max_title_right - text_x - chevron_space).max(0.0);
    let shown = ellipsize(frame, title, app.fonts.ui_small, max_w);
    let semibold = folio_render::Faux {
        bold: false,
        italic: false,
        weight: Some(600),
    };
    let color = if hovered { p.text_muted } else { p.text_dim };
    let baseline = super::super::text::ui_baseline(app, row, app.fonts.ui_small);
    let end_x = frame.text_faux(
        FontKind::Ui,
        semibold,
        app.fonts.ui_small,
        text_x,
        baseline,
        &shown,
        color,
        row.intersect(clip),
    );
    if collapsed || hovered {
        let dir = if collapsed {
            crate::icons::Direction::Right
        } else {
            crate::icons::Direction::Down
        };
        icons::chevron(
            frame,
            (end_x + 8.0, center(row).1 + 0.5),
            4.8,
            dir,
            color,
            row.intersect(clip),
        );
    }
}

/// 绘制写作侧栏「置顶」可折叠快捷分组及列表行（支持文件夹与笔记）。
pub(super) fn draw_quick_sections(app: &App, frame: &mut Frame<'_>) {
    use crate::app::workspace::notebook::SidebarSection;
    if app.panels.sidebar.view != crate::layout::SidebarView::Files {
        return;
    }
    let p = &app.palette;
    let nav = &app.panels.sidebar.navigation;
    let clip = app.layout.sidebar;
    let side_bg = crate::view::workspace_sidebar_bg(app);
    let active_path = app
        .editor
        .active()
        .filter(|_| !app.tree_open_pending())
        .and_then(|d| d.path.as_deref());
    let selected_tree_dir = (app.focus == crate::app::Focus::Tree)
        .then(|| {
            app.editor
                .workspace
                .as_ref()
                .and_then(|ws| ws.selected_entry())
                .filter(|e| e.kind == folio_editor::EntryKind::Dir)
                .map(|e| e.path.as_path())
        })
        .flatten();
    let active_fill = if crate::view::sidebar_backdrop_translucent(app) {
        p.accent.alpha(if p.dark { 0.24 } else { 0.16 })
    } else {
        over(side_bg, p.accent.alpha(if p.dark { 0.17 } else { 0.11 }))
    };
    let active_text = if p.dark {
        over(p.text, p.accent.alpha(0.35))
    } else {
        over(p.accent, p.text.alpha(0.28))
    };
    let medium = folio_render::Faux {
        bold: false,
        italic: false,
        weight: Some(500),
    };

    for &(head, section) in &nav.sections {
        if head.w <= 0.0 || head.h <= 0.0 || section != SidebarSection::Pinned {
            continue;
        }
        let collapsed = app.panels.sidebar.collapsed_sections[section.index()];
        draw_section_heading(
            app,
            frame,
            head,
            t!("workspace-sidebar-pinned"),
            head.right() - 8.0,
            collapsed,
            app.shell_hovered(head, clip),
        );
        if collapsed {
            continue;
        }
        for (row, path, is_dir) in &nav.pinned_items {
            if row.w <= 0.0 || row.h <= 0.0 {
                continue;
            }
            let active = if *is_dir {
                selected_tree_dir == Some(path.as_path())
            } else {
                active_path == Some(path.as_path())
            };
            let hovered = app.shell_hovered(*row, clip);
            let pill = Rect::new(row.x, row.y + 1.0, row.w, (row.h - 2.0).max(0.0));
            if active {
                glass::sidebar_selection(app, frame, pill, 6.0, active_fill, clip);
            } else if hovered {
                frame.rect_clipped(
                    pill,
                    over(side_bg, p.sidebar.row.hover.background),
                    6.0,
                    clip,
                );
            }
            let cy = center(*row).1;
            let raw = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default();
            if app.file_icons().prefers_icons()
                || (!*is_dir && folio_preview::markdown::is_markdown(path))
            {
                let kind = if *is_dir {
                    EntryKind::Dir
                } else {
                    EntryKind::File
                };
                draw_tree_icon(
                    frame,
                    app,
                    (row.x + 13.0 - icons::FOLDER_WIDTH * 0.5, cy),
                    IconTarget::entry(kind, raw, false),
                    *row,
                );
            } else if *is_dir {
                icons::with_emphasized(true, || {
                    icons::ui(
                        frame,
                        icons::UiIcon::Folder,
                        (row.x + 13.0, cy),
                        13.5,
                        p.accent,
                        *row,
                    );
                });
            } else {
                let icon_color = if active { p.accent } else { p.text_muted };
                icons::with_emphasized(active, || {
                    icons::file(
                        frame,
                        (row.x + 13.0 - icons::FILE_WIDTH * 0.5, (cy - 7.5).round()),
                        crate::icons::FileGlyph::Text,
                        icon_color,
                        *row,
                    );
                });
            }
            let label_cow = if *is_dir {
                folio_editor::display_name(path)
            } else {
                std::borrow::Cow::Borrowed(app.note_display_name(raw))
            };
            let text_x = row.x + 25.0;
            let text_w = (row.right() - 8.0 - text_x).max(0.0);
            let shown = ellipsize(frame, label_cow.as_ref(), app.fonts.ui, text_w);
            if active {
                let base = super::super::text::ui_baseline(app, *row, app.fonts.ui);
                frame.text_faux(
                    FontKind::Ui,
                    medium,
                    app.fonts.ui,
                    text_x,
                    base,
                    &shown,
                    active_text,
                    *row,
                );
            } else {
                ui_text(
                    frame,
                    app,
                    text_x,
                    *row,
                    &shown,
                    if hovered {
                        p.sidebar.row.hover.foreground
                    } else {
                        p.text
                    },
                    *row,
                );
            }
        }
    }
}

pub(super) fn draw_explorer_bar(app: &App, frame: &mut Frame<'_>) {
    use crate::app::workspace::notebook::SidebarSection;
    let p = &app.palette;
    let nav = &app.panels.sidebar.navigation;
    let clip = app.layout.sidebar;
    let exp = nav.explorer_bar;
    if exp.w <= 0.0 || exp.h <= 0.0 {
        return;
    }
    let flat = app.panels.sidebar.file_mode == crate::app::workspace::SidebarFileMode::FlatList;
    let tools_open = app.notebook_menu_open(SidebarTarget::TreeMenu);
    let pointer = app.shell_pointer_in(clip);
    let in_exp = pointer.is_some_and(|(mx, my)| exp.contains(mx, my));
    let show_tools = tools_open
        || in_exp
        || [
            nav.new_folder,
            nav.tree_menu,
            nav.view_mode,
            nav.collapse_all,
        ]
        .into_iter()
        .any(|rect| rect.w > 0.0 && pointer.is_some_and(|(mx, my)| rect.contains(mx, my)));
    let collapsed = app.panels.sidebar.collapsed_sections[SidebarSection::Docs.index()];
    let max_title_right = if show_tools && nav.new_folder.w > 0.0 {
        nav.new_folder.x - 4.0
    } else {
        exp.right() - 10.0
    };
    draw_section_heading(
        app,
        frame,
        exp,
        t!("workspace-sidebar-documents"),
        max_title_right,
        collapsed,
        in_exp,
    );
    if !show_tools {
        return;
    }

    let items = [
        (nav.new_folder, false, icons::UiIcon::FolderPlus),
        (nav.tree_menu, tools_open, icons::UiIcon::SortLines),
        (
            nav.view_mode,
            flat,
            if flat {
                icons::UiIcon::FolderTree
            } else {
                icons::UiIcon::FlatList
            },
        ),
        (
            nav.collapse_all,
            false,
            if app.tree_has_expanded_folders() {
                icons::UiIcon::CollapseRows
            } else {
                icons::UiIcon::ExpandRows
            },
        ),
    ];
    for (rect, pressed, icon) in items {
        if rect.w <= 0.0 {
            continue;
        }
        let hovered = app.shell_hovered(rect, clip);
        draw_button(frame, p, rect, clip, hovered, pressed);
        let color = if pressed {
            p.accent
        } else if hovered {
            p.text
        } else {
            p.text_dim
        };
        icons::with_emphasized(pressed, || {
            icons::ui(frame, icon, center(rect), 15.0, color, rect);
        });
    }
}

pub(super) fn draw_footer(app: &App, frame: &mut Frame<'_>) {
    let opacity = app.sidebar_footer_opacity();
    if opacity <= 0.0 || app.editor.root().is_none() {
        return;
    }
    let p = &app.palette;
    let nav = &app.panels.sidebar.navigation;
    let clip = app.layout.sidebar;
    let footer = nav.footer;
    if footer.w <= 0.0 || footer.h <= 0.0 {
        return;
    }
    let side_bg = crate::view::workspace_sidebar_bg(app);

    if clip.y > 0.5 {
        frame.rect_corners(
            footer,
            side_bg,
            [0.0, 0.0, RADIUS_ISLAND, RADIUS_ISLAND],
            clip,
        );
    } else if crate::view::sidebar_has_custom_surface(app) {
        // 文件列表止于页脚上方，保留窗口底面的连续渐变。
    } else if crate::view::sidebar_backdrop_translucent(app) {
        frame.clear_rect_clipped(footer, crate::view::sidebar_vibrancy_tint(app), clip);
    } else {
        frame.rect_clipped(footer, side_bg, 0.0, clip);
    }
    frame.with_opacity(opacity, |frame| {
        let settings = nav.settings;
        if settings.w > 0.0 && settings.h > 0.0 {
            let hovered = app.shell_hovered(settings, clip);
            draw_button(frame, p, settings, clip, hovered, false);
            let color = if hovered { p.text } else { p.text_muted };
            icons::with_emphasized(app.settings.open, || {
                icons::gear(
                    frame,
                    (settings.x + 12.0, center(settings).1),
                    color,
                    settings,
                );
            });
            let text_x = settings.x + 24.0;
            let text_w = (settings.right() - 8.0 - text_x).max(0.0);
            let label = ellipsize(frame, t!("settings-title"), app.fonts.ui, text_w);
            let base = super::super::text::ui_baseline(app, settings, app.fonts.ui);
            frame.text(
                FontKind::Ui,
                app.fonts.ui,
                text_x,
                base,
                &label,
                color,
                settings,
            );
        }
    });
}

fn document_row(app: &App, frame: &mut Frame<'_>, row: Rect, clip: Rect, selected: bool) {
    let face = row.inset(7.0, 1.5);
    if selected || app.shell_hovered(row, clip) {
        glass::control(app, frame, face, RADIUS_TAB, selected, clip);
    }
    if selected {
        frame.rect_clipped(
            Rect::new(face.x + 2.0, center(face).1 - 7.0, 2.5, 14.0),
            app.palette.accent,
            1.25,
            clip,
        );
    }
}

pub(super) fn draw_document_sidebar(app: &mut App, frame: &mut Frame<'_>) {
    use crate::app::workspace::{notebook::Navigation, tab_names};
    use icons::UiIcon;
    let p = &app.palette;
    let nav = &app.panels.sidebar.navigation;
    let clip = app.layout.sidebar;
    let muted = p.text.alpha(0.72);
    let footer = nav.footer;
    let opacity = app
        .motion
        .module_fx
        .document_footer
        .share(app.document_footer_visible());
    if opacity > 0.0 {
        frame.with_opacity(opacity, |frame| {
            frame.rect_clipped(
                Rect::new(footer.x, footer.y, footer.w, 1.0),
                p.text.alpha(0.09),
                0.0,
                clip,
            );
            let button = nav.choose_folder;
            let label = ellipsize(
                frame,
                t!("workspace-notebook-open-folder"),
                app.fonts.ui_small,
                button.w,
            );
            let x =
                center(button).0 - frame.measure(FontKind::Ui, app.fonts.ui_small, &label) * 0.5;
            let ink = if app.shell_hovered(button, clip) {
                p.text
            } else {
                muted
            };
            ui_text_small(frame, app, x, button, &label, ink, button);
            if nav.document_count == 0 && app.panels.sidebar.browser.is_none() {
                let body = app.layout.tree;
                let label = ellipsize(
                    frame,
                    t!("document-no-folder"),
                    app.fonts.ui,
                    (body.w - 20.0).max(0.0),
                );
                let x = center(body).0 - frame.measure(FontKind::Ui, app.fonts.ui, &label) * 0.5;
                ui_text(frame, app, x, body, &label, muted, body);
            }
        });
    }
    for (button, icon, opacity) in [
        (nav.new_note, UiIcon::Plus, opacity),
        (nav.find_file, UiIcon::Search, opacity),
        (nav.parent_folder, UiIcon::ArrowUp, 1.0),
        (nav.refresh_folder, UiIcon::RefreshCw, 1.0),
        (nav.close_folder, UiIcon::X, 1.0),
    ] {
        if button.w > 0.0 && opacity > 0.0 {
            frame.with_opacity(opacity, |frame| {
                let hover = app.shell_hovered(button, clip);
                if hover || app.glass_press(button) > 0.0 {
                    glass::control(
                        app,
                        frame,
                        button.inset(2.0, 2.0),
                        button.h * 0.5,
                        false,
                        clip,
                    );
                }
                icons::ui(
                    frame,
                    icon,
                    center(button),
                    15.0,
                    if hover { p.text } else { muted },
                    button,
                );
            });
        }
    }

    let tree = app.layout.tree;
    let rows = app.tree_rows();
    let Some(folder) = app.panels.sidebar.browser.as_ref() else {
        let tabs = app.editor.tabs();
        // 选中底片先于整列图标和文字绘制。使用内容坐标插值，滚动时保持与文件名对齐。
        let mut pill = app.motion.sidebar_pill.get();
        if let Some(&(row, _)) = nav
            .open_tabs
            .iter()
            .find(|(_, i)| Some(*i) == app.editor.active)
        {
            let key = (1_u64 << 61) | (nav.document_count as u64);
            let active = pill.step_row(
                key,
                rows.view.content_y(row.y),
                row,
                app.motion_on(folio_config::Motion::Highlight),
            );
            document_row(app, frame, active, tree, true);
        } else {
            pill.reset();
        }
        app.motion.sidebar_pill.set(pill);
        let selected_ink = p.accent.readable(workspace_sidebar_bg(app), 4.5);
        for &(row, index) in &nav.open_tabs {
            let Some(doc) = tabs.get(index) else { continue };
            let hovered = app.shell_hovered(row, tree);
            let selected = app.editor.active == Some(index);
            if hovered && !selected {
                document_row(app, frame, row, tree, false);
            }
            let y = center(row).1;
            let icon = tab_names::tab_icon_name(doc);
            if folio_preview::markdown::is_markdown(std::path::Path::new(&icon)) {
                draw_file_icon(
                    frame,
                    app,
                    (row.x + 23.0 - icons::FILE_WIDTH * 0.5, y),
                    &icon,
                    row,
                );
            } else {
                icons::ui(frame, UiIcon::FileText, (row.x + 23.0, y), 16.0, muted, row);
            }
            let mut name = tab_names::document_title(doc);
            if let Some(folder) = tab_names::tab_folder(tabs, index) {
                name.push_str("  ·  ");
                name.push_str(&folder);
            }
            let close = Navigation::close_button(row);
            let right = if hovered || doc.is_dirty() {
                close.x
            } else {
                row.right() - 12.0
            };
            let x = row.x + 34.0;
            let label = ellipsize(frame, &name, app.fonts.ui, (right - x).max(0.0));
            let color = if selected && !app.reduce_transparency() {
                selected_ink
            } else {
                p.text
            };
            ui_text(frame, app, x, row, &label, color, row);
            if hovered {
                let hot = app.shell_hovered(close, row);
                draw_button(frame, p, close.inset(1.0, 4.0), row, hot, false);
                icons::ui(
                    frame,
                    UiIcon::X,
                    center(close),
                    13.0,
                    if hot { p.text } else { muted },
                    row,
                );
            } else if doc.is_dirty() {
                frame.rect_clipped(
                    Rect::new(center(close).0 - 3.0, y - 3.0, 6.0, 6.0),
                    muted,
                    3.0,
                    row,
                );
            }
        }
        draw_viewport_scrollbar(app, frame, ScrollArea::Tree, 0, rows.view);
        return;
    };

    app.motion.sidebar_pill.get_mut().reset();
    let open = nav.open_folder;
    let title = folio_editor::display_name(&folder.path);
    icons::ui(
        frame,
        UiIcon::Folder,
        (open.x + 23.0, center(open).1),
        15.0,
        muted,
        open,
    );
    let label = ellipsize(frame, &title, app.fonts.ui, (open.w - 38.0).max(0.0));
    ui_text(frame, app, open.x + 34.0, open, &label, muted, open);
    let active = app.editor.active().and_then(|doc| doc.path.as_ref());
    if folder.entries.is_empty() {
        let label = Rect::new(tree.x, tree.y, tree.w, rows.height);
        ui_text_small(
            frame,
            app,
            tree.x + 18.0,
            label,
            t!("browser-empty"),
            p.text_dim,
            tree,
        );
    }
    for i in rows.visible() {
        let Some(entry) = folder.entries.get(i) else {
            continue;
        };
        let (row, clip) = rows.row(i);
        document_row(app, frame, row, clip, active == Some(&entry.path));
        let name = folio_editor::display_name(&entry.path);
        let y = center(row).1;
        // Leave room for the filename even when a deeply nested branch is open.
        let indent = (entry.depth as f32 * 16.0).min((row.w - 110.0).max(0.0));
        let x = row.x + indent + 38.0;
        if entry.directory {
            let direction = if entry.expanded {
                icons::Direction::Down
            } else {
                icons::Direction::Right
            };
            icons::chevron(frame, (x - 14.0, y), 6.0, direction, muted, clip);
            icons::folder(frame, (x - 7.5, y - 6.0), entry.expanded, muted, clip);
        } else if folio_preview::markdown::is_markdown(&entry.path) {
            draw_file_icon(frame, app, (x - icons::FILE_WIDTH * 0.5, y), &name, clip);
        } else {
            icons::ui(frame, UiIcon::FileText, (x, y), 15.0, muted, clip);
        }
        let label = ellipsize(
            frame,
            &name,
            app.fonts.ui,
            (row.right() - x - 24.0).max(0.0),
        );
        ui_text(frame, app, x + 11.0, row, &label, p.text, clip);
    }
    draw_viewport_scrollbar(app, frame, ScrollArea::Tree, 0, rows.view);
}
