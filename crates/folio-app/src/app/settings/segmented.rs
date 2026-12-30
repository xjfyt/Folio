//! 设置页分段控件的状态读取与切换分发。

use super::*;
use crate::app::animation::SegmentSlide;

impl App {
    /// 返回分段控件 `setting` 当前选中段的下标（从 0 起）。
    pub(crate) fn segmented_index(&self, setting: Setting) -> usize {
        match setting {
            Setting::Theme => THEME_CHOICES
                .iter()
                .position(|(c, _)| *c == self.theme_choice)
                .unwrap_or(0),
            Setting::ContentWidth => match self
                .config
                .markdown_text_width
                .filter(|_| self.config.markdown_content_width.is_none())
            {
                Some(folio_config::TextWidth::Narrow) => 0,
                Some(folio_config::TextWidth::Standard) => 1,
                Some(folio_config::TextWidth::Wide) => 2,
                Some(folio_config::TextWidth::Full) => 3,
                None => {
                    let w = self.markdown_content_width();
                    if w < 660.0 {
                        0
                    } else if w <= 860.0 {
                        1
                    } else if w < 10_000.0 {
                        2
                    } else {
                        3
                    }
                }
            },
            Setting::LayoutPreset => match self.effective_layout_preset() {
                folio_config::LayoutPreset::Minimal => 0,
                folio_config::LayoutPreset::Document => 1,
                folio_config::LayoutPreset::Workbench => 2,
            },
            Setting::TabBarMode => match self.effective_tab_bar_mode() {
                folio_config::TabBarMode::MultiOnly => 0,
                folio_config::TabBarMode::Always => 1,
            },
            Setting::EditorSurface | Setting::SidebarSurface => {
                let value = if setting == Setting::EditorSurface {
                    self.config.ui_editor_surface
                } else {
                    self.config.ui_sidebar_surface
                };
                folio_config::SurfaceStyle::ALL
                    .iter()
                    .position(|&s| s == value.unwrap_or_default())
                    .unwrap_or(0)
            }
            Setting::TabStyle => folio_config::TabStyle::ALL
                .iter()
                .position(|&s| s == self.effective_tab_style())
                .unwrap_or(0),
            Setting::FileIcons => folio_config::FileIcons::ALL
                .iter()
                .position(|&choice| choice == self.effective_file_icons())
                .unwrap_or(0),
            Setting::IconStyle => folio_config::IconStyle::ALL
                .iter()
                .position(|&s| s == self.effective_icon_style())
                .unwrap_or(0),
            Setting::FilesVisibility => folio_config::FileTreeVisibility::ALL
                .iter()
                .position(|&mode| mode == self.config.files_visibility.unwrap_or_default())
                .unwrap_or_default(),
            Setting::TreeMenuStyle => match self.effective_tree_menu_style() {
                folio_config::TreeMenuStyle::NoteFirst => 0,
                folio_config::TreeMenuStyle::FileExplorer => 1,
            },
            Setting::StatusBarMode => folio_config::StatusBarMode::ALL
                .iter()
                .position(|&m| m == self.status_bar_mode())
                .unwrap_or(2),
            Setting::TextDirection => folio_config::TextDirection::ALL
                .iter()
                .position(|&d| d == self.markdown_text_direction())
                .unwrap_or(0),
            Setting::AutoSave => folio_config::AutoSave::ALL
                .iter()
                .position(|&m| m == self.effective_auto_save())
                .unwrap_or(2),
            Setting::TrashDestination => folio_config::TrashDestination::ALL
                .iter()
                .position(|&d| d == self.trash_destination())
                .unwrap_or(0),
            Setting::DefaultFileExtension => folio_config::DefaultNoteExt::ALL
                .iter()
                .position(|&ext| ext == self.default_file_extension())
                .unwrap_or(0),
            Setting::DefaultFileName => folio_config::DefaultFileName::ALL
                .iter()
                .position(|&mode| mode == self.default_file_name())
                .unwrap_or(0),
            Setting::AutoUpdateLinksOnRename => folio_config::LinkUpdatePolicy::ALL
                .iter()
                .position(|&p| p == self.auto_update_links_policy())
                .unwrap_or(0),
            Setting::DefaultLineEnding => match self.config.default_line_ending.unwrap_or_default()
            {
                folio_config::DefaultEol::Lf => 0,
                folio_config::DefaultEol::CrLf => 1,
            },
            Setting::MarkdownFocus => match self.config.markdown_focus_mode() {
                folio_config::FocusMode::Off => 0,
                folio_config::FocusMode::Sentence => 1,
                folio_config::FocusMode::Paragraph => 2,
            },
            Setting::MarkdownLinkClick => {
                match self.config.markdown_link_click.unwrap_or_default() {
                    folio_config::LinkClickBehavior::Edit => 0,
                    folio_config::LinkClickBehavior::Open => 1,
                }
            }
            Setting::MarkdownFrontMatterView => match self.markdown_front_matter_view() {
                folio_config::FrontMatterView::Properties => 0,
                folio_config::FrontMatterView::Source => 1,
                folio_config::FrontMatterView::Hidden => 2,
            },
            Setting::MarkdownBulletMarker => match self.markdown_bullet_marker() {
                folio_config::BulletMarker::Dash => 0,
                folio_config::BulletMarker::Asterisk => 1,
                folio_config::BulletMarker::Plus => 2,
            },
            Setting::MarkdownMathAlign => match self.markdown_math_align() {
                folio_config::MathAlign::Center => 0,
                folio_config::MathAlign::Left => 1,
            },
            Setting::ImageInsertAction => folio_config::ImageInsertAction::ALL
                .iter()
                .position(|&a| a == self.image_insert_action())
                .unwrap_or(0),
            Setting::ImageRelativePath => folio_config::ImagePathStyle::ALL
                .iter()
                .position(|&s| s == self.image_path_style())
                .unwrap_or(0),
            Setting::ExportPdfPageSize => {
                match self.config.export_pdf_page_size.unwrap_or_default() {
                    folio_config::PdfPageSize::A4 => 0,
                    folio_config::PdfPageSize::Letter => 1,
                    folio_config::PdfPageSize::A5 => 2,
                }
            }
            Setting::ExportSubpagePdfPageSize => match self.export_subpage_preset().pdf_page_size {
                folio_config::PdfPageSize::A4 => 0,
                folio_config::PdfPageSize::Letter => 1,
                folio_config::PdfPageSize::A5 => 2,
            },
            Setting::ExportImageScale => folio_config::ExportImageScale::ALL
                .iter()
                .position(|&s| s == self.export_image_scale())
                .unwrap_or(1),
            Setting::ExportSubpageImageScale => folio_config::ExportImageScale::ALL
                .iter()
                .position(|&s| {
                    s == folio_config::ExportImageScale::from_f32(
                        self.export_subpage_preset().image_scale,
                    )
                })
                .unwrap_or(1),
            Setting::ExportAfterAction => folio_config::ExportAfterAction::ALL
                .iter()
                .position(|&a| a == self.export_after_action())
                .unwrap_or(0),
            Setting::ExportMarkdownFrontMatter => {
                match self.config.export_markdown_front_matter.unwrap_or_default() {
                    folio_config::FrontMatterExport::Keep => 0,
                    folio_config::FrontMatterExport::Strip => 1,
                }
            }
            Setting::ExportSubpageMarkdownFrontMatter => {
                match self.export_subpage_preset().markdown_front_matter {
                    folio_config::FrontMatterExport::Keep => 0,
                    folio_config::FrontMatterExport::Strip => 1,
                }
            }
            Setting::SyncConflictPolicy => folio_config::SyncConflictPolicy::ALL
                .iter()
                .position(|&p| p == self.sync_conflict_policy())
                .unwrap_or(0),
            Setting::SyncFormChannel => self
                .settings
                .sync_subpage()
                .and_then(|sub| {
                    folio_config::sync::SyncChannelKind::ALL
                        .iter()
                        .position(|&c| c == sub.draft.channel)
                })
                .unwrap_or(0),
            Setting::TerminalPosition => usize::from(self.terminal_right()),
            Setting::TerminalTabPosition => {
                usize::from(self.config.terminal_vertical_tabs == Some(true))
            }
            Setting::UpdateChannel => match self.effective_update_channel() {
                folio_config::UpdateChannel::Stable => 0,
                folio_config::UpdateChannel::Beta => 1,
            },
            Setting::SidebarDensity => match self.config.ui_sidebar_density.unwrap_or_default() {
                folio_config::UiDensity::Compact => 0,
                folio_config::UiDensity::Comfortable => 1,
            },
            _ => 0,
        }
    }

    /// 同一控件连续改选时承接当前形状，切换到另一控件则独立起步。
    pub(super) fn slide_setting(&mut self, setting: Setting, from: usize, to: usize) {
        if from == to {
            return;
        }
        self.settings.segment_slide = self
            .motion_clock(
                folio_config::Motion::Highlight,
                crate::app::animation::VIEW_SLIDE,
            )
            .map(|fresh| {
                let running = match &self.settings.segment_slide {
                    Some((s, slide)) if *s == setting => Some(slide),
                    _ => None,
                };
                (setting, SegmentSlide::retarget(from, to, running, fresh))
            });
    }

    /// 切换分段控件 `setting` 到第 `index` 段，并播放滑块过渡动画。
    pub(in crate::app) fn set_segmented_choice(&mut self, setting: Setting, index: usize) {
        let prev = self.segmented_index(setting);
        if setting == Setting::Theme {
            if let Some(&(choice, _)) = THEME_CHOICES.get(index) {
                self.set_theme_choice(choice);
            }
            return;
        }
        self.slide_setting(setting, prev, index);
        match setting {
            Setting::ContentWidth => {
                if let Some(&width) = folio_config::TextWidth::ALL.get(index) {
                    self.set_markdown_text_width(width);
                }
            }
            Setting::LayoutPreset => {
                let presets = [
                    folio_config::LayoutPreset::Minimal,
                    folio_config::LayoutPreset::Document,
                    folio_config::LayoutPreset::Workbench,
                ];
                if let Some(&preset) = presets.get(index) {
                    self.apply_layout_preset(preset);
                }
            }
            Setting::TabBarMode => {
                if let Some(&choice) = folio_config::TabBarMode::ALL.get(index) {
                    self.set_tab_bar_mode(choice);
                }
            }
            Setting::EditorSurface | Setting::SidebarSurface => {
                if let Some(&style) = folio_config::SurfaceStyle::ALL.get(index) {
                    let value = (style != folio_config::SurfaceStyle::Theme).then_some(style);
                    if setting == Setting::EditorSurface {
                        self.config.ui_editor_surface = value;
                    } else {
                        self.config.ui_sidebar_surface = value;
                    }
                    self.save_config();
                    self.relayout();
                    self.request_redraw();
                }
            }
            Setting::TabStyle => {
                if let Some(&choice) = folio_config::TabStyle::ALL.get(index) {
                    self.set_tab_style(choice);
                }
            }
            Setting::FileIcons => self.choose_file_icons(index),
            Setting::IconStyle => {
                if let Some(&choice) = folio_config::IconStyle::ALL.get(index) {
                    self.set_icon_style(choice);
                }
            }
            Setting::FilesVisibility => {
                if let Some(&mode) = folio_config::FileTreeVisibility::ALL.get(index) {
                    self.set_files_visibility(mode);
                }
            }
            Setting::TreeMenuStyle => {
                if let Some(&choice) = folio_config::TreeMenuStyle::ALL.get(index) {
                    self.set_tree_menu_style(choice);
                }
            }
            Setting::StatusBarMode => {
                if let Some(&mode) = folio_config::StatusBarMode::ALL.get(index) {
                    self.set_status_bar_mode(mode);
                }
            }
            Setting::TextDirection => {
                if let Some(&dir) = folio_config::TextDirection::ALL.get(index) {
                    self.set_markdown_text_direction(dir);
                }
            }
            Setting::AutoSave => {
                if let Some(&choice) = folio_config::AutoSave::ALL.get(index) {
                    self.set_auto_save_mode(choice);
                }
            }
            Setting::TrashDestination => {
                if let Some(&choice) = folio_config::TrashDestination::ALL.get(index) {
                    self.set_trash_destination(choice);
                }
            }
            Setting::DefaultFileExtension => {
                if let Some(&choice) = folio_config::DefaultNoteExt::ALL.get(index) {
                    self.set_default_file_extension(choice);
                }
            }
            Setting::DefaultFileName => {
                if let Some(&choice) = folio_config::DefaultFileName::ALL.get(index) {
                    self.set_default_file_name(choice);
                }
            }
            Setting::AutoUpdateLinksOnRename => {
                if let Some(&choice) = folio_config::LinkUpdatePolicy::ALL.get(index) {
                    self.set_auto_update_links_policy(choice);
                }
            }
            Setting::DefaultLineEnding => {
                if let Some(&choice) = folio_config::DefaultEol::ALL.get(index) {
                    self.set_default_line_ending(choice);
                }
            }
            Setting::MarkdownFocus => {
                if let Some(&choice) = folio_config::FocusMode::ALL.get(index) {
                    self.set_markdown_focus_mode(choice);
                }
            }
            Setting::MarkdownLinkClick => {
                if let Some(&choice) = folio_config::LinkClickBehavior::ALL.get(index) {
                    self.set_markdown_link_click(choice);
                }
            }
            Setting::MarkdownFrontMatterView => {
                if let Some(&choice) = folio_config::FrontMatterView::ALL.get(index) {
                    self.set_markdown_front_matter_view(choice);
                }
            }
            Setting::MarkdownBulletMarker => {
                if let Some(&choice) = folio_config::BulletMarker::ALL.get(index) {
                    self.set_markdown_bullet_marker(choice);
                }
            }
            Setting::MarkdownMathAlign => {
                if let Some(&choice) = folio_config::MathAlign::ALL.get(index) {
                    self.set_markdown_math_align(choice);
                }
            }
            Setting::ImageInsertAction => {
                if let Some(&choice) = folio_config::ImageInsertAction::ALL.get(index) {
                    self.set_image_insert_action(choice);
                }
            }
            Setting::ImageRelativePath => {
                if let Some(&choice) = folio_config::ImagePathStyle::ALL.get(index) {
                    self.set_image_path_style(choice);
                }
            }
            Setting::ExportPdfPageSize => {
                if let Some(&choice) = folio_config::PdfPageSize::ALL.get(index) {
                    self.set_export_pdf_page_size(choice);
                }
            }
            Setting::ExportSubpagePdfPageSize => {
                if let Some(&choice) = folio_config::PdfPageSize::ALL.get(index) {
                    self.set_export_subpage_pdf_page_size(choice);
                }
            }
            Setting::ExportImageScale => {
                if let Some(&choice) = folio_config::ExportImageScale::ALL.get(index) {
                    self.set_export_image_scale(choice);
                }
            }
            Setting::ExportSubpageImageScale => {
                if let Some(&choice) = folio_config::ExportImageScale::ALL.get(index) {
                    self.set_export_subpage_image_scale(choice);
                }
            }
            Setting::ExportAfterAction => {
                if let Some(&choice) = folio_config::ExportAfterAction::ALL.get(index) {
                    self.set_export_after_action(choice);
                }
            }
            Setting::ExportMarkdownFrontMatter => {
                if let Some(&choice) = folio_config::FrontMatterExport::ALL.get(index) {
                    self.set_export_markdown_front_matter(choice);
                }
            }
            Setting::ExportSubpageMarkdownFrontMatter => {
                if let Some(&choice) = folio_config::FrontMatterExport::ALL.get(index) {
                    self.set_export_subpage_markdown_front_matter(choice);
                }
            }
            Setting::SyncConflictPolicy => {
                if let Some(&choice) = folio_config::SyncConflictPolicy::ALL.get(index) {
                    self.set_sync_conflict_policy(choice);
                }
            }
            Setting::SyncFormChannel => {
                if let Some(&choice) = folio_config::sync::SyncChannelKind::ALL.get(index) {
                    self.set_sync_form_channel(choice);
                }
            }
            Setting::TerminalPosition => self.set_terminal_position(index == 1),
            Setting::TerminalTabPosition => self.set_terminal_tab_position(index == 1),
            Setting::UpdateChannel => {
                if let Some(&choice) = folio_config::UpdateChannel::ALL.get(index) {
                    self.set_update_channel(choice);
                }
            }
            Setting::SidebarDensity => {
                let density = if index == 1 {
                    folio_config::UiDensity::Comfortable
                } else {
                    folio_config::UiDensity::Compact
                };
                self.config.ui_sidebar_density = Some(density);
                self.save_config();
                self.relayout();
                self.request_redraw();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::snapshot::{blank_app, paint_once};
    use folio_render::Color;

    #[test]
    fn unselected_segment_labels_stay_readable_on_the_glass_track() {
        let scale = 1.25;
        for dark in [false, true] {
            let mut app = blank_app(dark);
            app.settings.standalone = true;
            app.frame
                .renderer
                .as_mut()
                .unwrap()
                .resize_offscreen(804.0, 620.0, scale);
            app.open_settings_page(Some(SettingsPage::Interface));
            let setting = Setting::LayoutPreset;
            for reduced in [false, true] {
                app.set_reduce_transparency(reduced);
                paint_once(&mut app);
                let layout = app.settings_layout();
                let image = app.frame.renderer.as_ref().unwrap().image().unwrap();
                let pixel = |x: usize, y: usize| {
                    Color::hex(image.pixels[y * image.width as usize + x] & 0xffffff)
                };
                for (i, segment) in layout.segment_rects(setting).unwrap().iter().enumerate() {
                    if app.segmented_index(setting) == i {
                        continue;
                    }
                    // 取底槽内边缘的底色和文字最实的笔画，避开圆角和邻段高光。
                    let r = segment.inset(4.0, 4.0);
                    let left = (r.x * scale) as usize;
                    let bg = pixel(left, ((r.y + r.h * 0.5) * scale) as usize);
                    let mut contrast = 1.0_f32;
                    for y in (r.y * scale) as usize..(r.bottom() * scale) as usize {
                        for x in left..(r.right() * scale) as usize {
                            contrast = contrast.max(bg.contrast(pixel(x, y)));
                        }
                    }
                    assert!(
                        contrast >= 4.5,
                        "dark={dark} reduced={reduced} i={i} contrast={contrast}"
                    );
                }
            }
        }
    }
}
