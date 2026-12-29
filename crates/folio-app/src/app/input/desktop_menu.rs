//! Availability and dispatch for desktop application menus (macOS menu bar and Windows/Linux app menu).

pub(crate) mod spec;
pub(crate) use spec::DesktopMenuState;

use folio_config::ThemeChoice;
use folio_editor::PreviewMode;

use crate::app::{App, Focus};
use crate::keymap::{Action, Module};

use super::context_menu::{MenuButton, MenuCommand, MenuEntry, MenuTarget, menu_below};
use spec::{DesktopEntry, MenuSection};

impl App {
    pub(crate) fn desktop_menu_state(&self, action: Action) -> DesktopMenuState {
        use Action::*;

        let doc = self.editor.active();
        let field = self.focus.is_field();
        let accepts_copy = field
            || self.focus.in_terminal()
            || self.focus == Focus::Tree && self.editor.workspace.is_some()
            || self.focus == Focus::Editor && doc.is_some();
        let writable_text =
            doc.is_some_and(|doc| doc.edits_text() && doc.text_editable() && !doc.is_locked());
        let modal = self.settings.open || self.overlays.form_dialog.is_some();
        let hidden = !action.available_in_build()
            || match action.module() {
                Some(Module::Terminal) => !self.terminal_enabled(),
                None => action == EnableTerminal && self.terminal_enabled(),
            };
        let enabled = !hidden
            && self.overlays.alert.is_none()
            && self.action_available(action)
            && match action {
                Undo | Redo | Cut | Copy | Paste | SelectAll if modal => field,
                _ if modal => false,
                ShowOutline => self.outline_view_available(),
                MarkdownTableInsertRowAbove
                | MarkdownTableInsertRowBelow
                | MarkdownTableInsertColLeft
                | MarkdownTableInsertColRight
                | MarkdownTableDeleteRow
                | MarkdownTableDeleteCol
                | MarkdownTableDelete => {
                    self.focus == Focus::Editor
                        && self.markdown_live()
                        && self.live_leaf().is_some_and(|l| l.table)
                }
                MarkdownOpenLink | MarkdownCopyLinkAddress => {
                    self.focus == Focus::Editor
                        && self.markdown_writing()
                        && self.markdown_link_at_caret().is_some()
                }
                action if action.markdown_only() => {
                    self.focus == Focus::Editor && self.markdown_writing()
                }
                CheckSpellingNow => self.focus == Focus::Editor && self.spell_checkable_document(),
                NewNoteFromSelection => {
                    self.focus == Focus::Editor && doc.is_some_and(|d| !d.selection.is_empty())
                }
                ConvertFullHalfWidth => self.focus == Focus::Editor && writable_text,
                DuplicateFile => {
                    !cfg!(target_arch = "wasm32")
                        && (self.shortcut_target().is_some() || doc.is_some())
                }
                MoveFile => {
                    !cfg!(target_arch = "wasm32")
                        && (self.shortcut_target().is_some()
                            || doc.is_some_and(|d| d.path.is_some()))
                }
                ExportLastSettings => {
                    !cfg!(target_arch = "wasm32")
                        && doc.is_some()
                        && self.tasks.last_export_format.is_some()
                }
                Copy | SelectAll => accepts_copy,
                Paste => {
                    field
                        || self.focus.in_terminal()
                        || self.focus == Focus::Tree && self.editor.workspace.is_some()
                        || self.focus == Focus::Editor
                            && (writable_text || self.editable_diff_active())
                }
                Undo | Redo => {
                    field
                        || self.focus == Focus::Editor
                            && (writable_text || self.editable_diff_active())
                }
                Cut => {
                    field
                        || self.focus == Focus::Tree && self.editor.workspace.is_some()
                        || self.focus == Focus::Editor
                            && (writable_text || self.editable_diff_active())
                }
                ImportAuto | ImportNotion | ImportFeishu | ImportDocx | ImportMarkdownFolder => {
                    !cfg!(target_arch = "wasm32")
                }
                SyncWorkspace => !cfg!(target_arch = "wasm32") && self.editor.root().is_some(),
                CleanUnusedImages => {
                    !cfg!(target_arch = "wasm32")
                        && (self.editor.root().is_some() || doc.is_some_and(|d| d.path.is_some()))
                }
                Save | SaveAs | SaveAll | ExportPdf | ExportHtml | ExportImage | ExportMarkdown
                | ExportDocx | ExportEpub | ExportLatex | ExportRtf | MarkdownCopyPlain
                | MarkdownCopyHtml | MarkdownCopyRich | CloseTab => doc.is_some(),
                Print => !cfg!(target_arch = "wasm32") && doc.is_some(),
                ClearRecent => !self.state.recent.is_empty() || !self.state.recent_files.is_empty(),
                LocalHistory => {
                    !cfg!(target_arch = "wasm32") && doc.is_some_and(|d| d.path.is_some())
                }
                SaveWithEncoding => doc.is_some_and(|d| d.encoding.writable()),
                ReopenWithEncoding => doc.is_some_and(|d| d.path.is_some()),
                ReloadAll => self.editor.documents.iter().any(|d| d.path.is_some()),
                MoveTabToWindow => doc.is_some_and(|d| !d.is_pending() && !self.saving(d.id)),
                RenameFile | DeleteFile => self.shortcut_target().is_some(),
                ReopenClosed => !self.history.closed.is_empty(),
                CloseFolder => self.editor.root().is_some(),
                RevealActiveFile | CopyActivePath | CopyRelativePath | CopyReference => {
                    doc.is_some_and(|doc| doc.path.is_some())
                }
                OpenInTerminal => {
                    self.editor.root().is_some() || doc.is_some_and(|d| d.path.is_some())
                }
                PreviousTab | NextTab => self.editor.tab_count() > 1,
                SplitRight | SplitDown => doc.is_some(),
                Unsplit => self.editor.panes.is_split(),
                ToggleDiffLayout => doc.is_some_and(|doc| doc.diff.is_some()),
                Find if self.focus.in_terminal() => self.terminal.tab().is_some(),
                FindNext | FindPrevious if self.focus.in_terminal() => self.terminal.find.is_some(),
                Find | FindNext | FindPrevious | GoToLine | GoToSymbol | GoBack | GoForward
                | ToggleFold | FoldAll | UnfoldAll => doc.is_some(),
                Replace => !self.focus.in_terminal() && doc.is_some(),
                FindInFiles | ReplaceInFiles => self.editor.root().is_some(),
                ToggleReadOnly => doc.is_some(),
                ChangeEndOfLine => writable_text,
                ToggleComment
                | IndentLines
                | OutdentLines
                | MoveLinesUp
                | MoveLinesDown
                | TransformToUppercase
                | TransformToLowercase
                | TransformToTitlecase
                | SortLinesAscending
                | SortLinesDescending
                | TrimTrailingWhitespace => self.focus == Focus::Editor && writable_text,
                _ => true,
            };
        let checked = match action {
            ThemeAuto => self.theme_choice == ThemeChoice::Auto,
            ThemeLight => self.theme_choice == ThemeChoice::Light,
            ThemeDark => self.theme_choice == ThemeChoice::Dark,
            ToggleSidebar => self.panels.sidebar.visible,
            ToggleHiddenFiles => self.switch_on(crate::layout::Setting::ShowHiddenFiles),
            ShowOutline => self.sidebar_outline_selected(),
            ToggleStatusBar => self.status_bar_shown(),
            ToggleTerminalPanel => self.terminal.open,
            ToggleLineNumbers => self.config.line_numbers.unwrap_or(true),
            ToggleWordWrap => self.config.word_wrap.unwrap_or(false),
            ToggleStickyScroll => self.config.sticky_scroll.unwrap_or(true),
            ToggleMinimap => self.config.minimap.unwrap_or(false),
            ToggleDiffLayout => self.config.diff_inline.unwrap_or(false),
            ToggleReadOnly => doc.is_some_and(|doc| doc.is_locked()),
            MarkdownSourceMode => doc.is_some_and(|doc| doc.preview_mode() == PreviewMode::Source),
            ToggleHideMarkdownSyntax => self.markdown_hide_syntax(),
            MarkdownFocusMode => self.config.markdown_focus_mode().is_on(),
            MarkdownFocusParagraph => {
                self.config.markdown_focus_mode() == folio_config::FocusMode::Paragraph
            }
            MarkdownFocusSentence => {
                self.config.markdown_focus_mode() == folio_config::FocusMode::Sentence
            }
            MarkdownTypewriterMode => self.config.markdown_typewriter.unwrap_or(false),
            ToggleAutoPair => self.switch_on(crate::layout::Setting::MarkdownAutoPair),
            ToggleAutoPairCjk => self.switch_on(crate::layout::Setting::AutoPairCjk),
            ToggleAutoSpaceCjk => self.switch_on(crate::layout::Setting::AutoSpaceCjk),
            ToggleCjkShortcuts => self.switch_on(crate::layout::Setting::CjkShortcuts),
            ToggleSmartQuotes => self.smart_quotes(),
            ToggleSmartDashes => self.smart_dashes(),
            ToggleTextReplacements => self.text_replacements(),
            ToggleInsertFinalNewline => self.switch_on(crate::layout::Setting::FileSwitch(
                crate::layout::FileSwitch::InsertFinalNewline,
            )),
            ToggleSpellCheck => self.switch_on(crate::layout::Setting::SpellCheck),
            ToggleAutoCorrectSpelling => self.spell_auto_correct(),
            MarkdownPreserveLineBreaks => self.markdown_preserve_line_breaks(),
            AlwaysOnTop => self.window.always_on_top,
            _ => false,
        };
        DesktopMenuState {
            enabled,
            checked,
            hidden,
        }
    }

    pub(in crate::app) fn run_desktop_menu_action(&mut self, action: Action) {
        use Action::*;

        if !self.desktop_menu_state(action).enabled {
            return;
        }
        if self.focus.is_field() && self.run_field_edit_action(action) {
            return;
        }
        if self.focus.in_terminal() {
            match action {
                Find => return self.open_terminal_find(),
                FindNext => return self.terminal_find_step(false),
                FindPrevious => return self.terminal_find_step(true),
                _ => {}
            }
        }
        self.run_action(action);
    }

    /// 打开或收起非 macOS 桌面端左上角主菜单（`☰` / 单按 `Alt`）。
    pub(in crate::app) fn toggle_app_menu(&mut self) {
        if matches!(
            self.overlays.menu_button,
            Some(MenuButton::AppMenu | MenuButton::MenuSection(_))
        ) {
            self.dismiss_popup();
            return;
        }
        if self.layout.menu_bar.w > 0.0 && !self.hits.menu_sections.is_empty() {
            self.open_menu_section(MenuSection::File);
            return;
        }
        self.dismiss_popup();
        let button = self.layout.app_menu_button;
        let at = if button.w > 0.0 && button.h > 0.0 {
            menu_below(button)
        } else {
            (crate::theme::ISLAND_MARGIN + 8.0, crate::theme::TOP_BAR_END)
        };
        self.open_button_menu(MenuButton::AppMenu, MenuTarget::AppMenu, at);
    }

    pub(in crate::app) fn open_menu_section(&mut self, section: MenuSection) {
        let button =
            if let Some(&(r, _)) = self.hits.menu_sections.iter().find(|(_, s)| *s == section) {
                r
            } else if self.folded_menu_sections() {
                self.layout.app_menu_button
            } else {
                return;
            };
        self.dismiss_popup();
        self.open_button_menu(
            MenuButton::MenuSection(section),
            MenuTarget::AppMenu,
            (button.x, button.bottom()),
        );
    }

    // 宽度不足导致的临时折叠仍支持 Alt + 字母。
    fn folded_menu_sections(&self) -> bool {
        self.bookmark_bar() && self.menu_bar_enabled() && self.layout.app_menu_button.w > 0.0
    }

    pub(in crate::app) fn menu_mnemonic(&mut self, base: &str) -> bool {
        if (self.layout.menu_bar.w <= 0.0 && !self.folded_menu_sections())
            || self.settings.open
            || self.overlays.form_dialog.is_some()
            || self.overlays.alert.is_some()
            || self.overlays.picker.open
            || self.focus.in_terminal()
            || (self.popup().is_some()
                && !matches!(self.overlays.menu_button, Some(MenuButton::MenuSection(_))))
        {
            return false;
        }
        let mut chars = base.chars();
        let Some(key) = chars.next().filter(|_| chars.next().is_none()) else {
            return false;
        };
        let Some(section) = MenuSection::ALL
            .into_iter()
            .find(|s| s.mnemonic().eq_ignore_ascii_case(&key))
        else {
            return false;
        };
        self.open_menu_section(section);
        true
    }

    pub(in crate::app) fn step_menu_section(&mut self, section: MenuSection, forward: bool) {
        let sections = MenuSection::ALL;
        if let Some(i) = sections.iter().position(|s| *s == section) {
            let next = if forward {
                i + 1
            } else {
                i + sections.len() - 1
            };
            self.open_menu_section(sections[next % sections.len()]);
        }
    }

    fn section_entries(&self, section: MenuSection) -> Vec<MenuEntry> {
        let mut entries = self.desktop_popup_section(&section.entries());
        let enabled = self.overlays.alert.is_none()
            && !self.settings.open
            && self.overlays.form_dialog.is_none();
        match section {
            MenuSection::View => {
                entries.insert(0, MenuEntry::Item(MenuCommand::ToggleMenuBar, enabled));
                entries.insert(1, MenuEntry::Separator);
                entries.push(MenuEntry::Separator);
                entries.push(MenuEntry::Item(
                    MenuCommand::DesktopAction(Action::ShowCommands),
                    self.desktop_menu_state(Action::ShowCommands).enabled,
                ));
            }
            MenuSection::File => {
                entries.push(MenuEntry::Separator);
                for action in [Action::Settings, Action::Quit] {
                    entries.push(MenuEntry::Item(
                        MenuCommand::DesktopAction(action),
                        self.desktop_menu_state(action).enabled,
                    ));
                }
            }
            MenuSection::Help => {
                entries.push(MenuEntry::Separator);
                entries.push(MenuEntry::Item(MenuCommand::CheckForUpdates, enabled));
            }
            _ => {}
        }
        entries
    }

    /// 平铺和收起菜单共享同一份命令结构，收起时再附上常用快捷入口。
    pub(in crate::app) fn app_menu_entries(&self) -> Vec<MenuEntry> {
        if let Some(MenuButton::MenuSection(section)) = self.overlays.menu_button {
            return self.section_entries(section);
        }
        let mut entries: Vec<MenuEntry> = MenuSection::ALL
            .into_iter()
            .filter_map(|section| {
                let children = self.section_entries(section);
                (!children.is_empty())
                    .then(|| MenuEntry::Submenu(section.title().to_owned(), None, children))
            })
            .collect();
        entries.push(MenuEntry::Separator);
        for action in [
            Action::ShowCommands,
            Action::QuickOpen,
            Action::Settings,
            Action::Quit,
        ] {
            entries.push(MenuEntry::Item(
                MenuCommand::DesktopAction(action),
                self.desktop_menu_state(action).enabled,
            ));
        }
        entries
    }

    fn desktop_popup_section(&self, raw: &[DesktopEntry]) -> Vec<MenuEntry> {
        let mut items = Vec::new();
        for entry in raw {
            match entry {
                DesktopEntry::Command(action) => {
                    let state = self.desktop_menu_state(*action);
                    if !state.hidden {
                        items.push(MenuEntry::Item(
                            MenuCommand::DesktopAction(*action),
                            state.enabled,
                        ));
                    }
                }
                DesktopEntry::Group(title, icon, actions) => {
                    let children: Vec<MenuEntry> = actions
                        .iter()
                        .filter_map(|&action| {
                            let state = self.desktop_menu_state(action);
                            (!state.hidden).then_some(MenuEntry::Item(
                                MenuCommand::DesktopAction(action),
                                state.enabled,
                            ))
                        })
                        .collect();
                    if !children.is_empty() {
                        items.push(MenuEntry::Submenu((*title).to_owned(), *icon, children));
                    }
                }
                DesktopEntry::Submenu(title, icon, raw_children) => {
                    let children = self.desktop_popup_section(raw_children);
                    if !children.is_empty() {
                        items.push(MenuEntry::Submenu((*title).to_owned(), *icon, children));
                    }
                }
                DesktopEntry::Link(label, url) => {
                    items.push(MenuEntry::Item(MenuCommand::OpenLink(label, url), true));
                }
                DesktopEntry::ToggleFullscreen => {
                    let enabled = self.overlays.alert.is_none()
                        && !self.settings.open
                        && self.overlays.form_dialog.is_none();
                    items.push(MenuEntry::Item(MenuCommand::ToggleFullscreen, enabled));
                }
                DesktopEntry::Divider => {
                    if items.last().is_some_and(|e| *e != MenuEntry::Separator) {
                        items.push(MenuEntry::Separator);
                    }
                }
            }
        }
        if items.last() == Some(&MenuEntry::Separator) {
            items.pop();
        }
        items
    }
}
