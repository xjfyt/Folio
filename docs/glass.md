# Bookmarks and glass controls

[简体中文](zh-CN/glass.md) · [Folio user guide](../README.md) · [Upgrade guide](upgrade.md)

Bookmarks is the default tab style in the development build. Wide Windows and Linux windows fit the menu, document tabs and window controls on one row. An accent color and short underline identify the active document even with transparency disabled. macOS keeps its system menu and traffic lights.

![Light Folio window with three document tabs and a writing surface](../.github/assets/folio-windows-files.png)

## Working with tabs

- **Switch documents** by clicking a tab or using the list at the right end of the strip. Scroll horizontally to see more tabs. If the active tab scrolls out of view, select it again in the list to bring it back. Drag to reorder. If two documents have the same name, Folio shows their parent folders when space permits.
- **Add and manage tabs** with the controls just after the last document. When the tabs overflow, the controls stay at the right edge of the available space. Drag the empty area to move the window.
- **Check unsaved changes** by looking for a dot. Hover to reveal the close button. Pinned documents retain their pin.
- **Keep the menu visible** with the menu bar option in View on Windows and Linux. When space runs short, tabs move together to a second row. If the menu itself no longer fits, it folds into a button. The full menu returns when you widen the window. Alt shortcuts keep working during automatic folding.
- **Go back or forward** with the arrows above the sidebar when both the menu and sidebar are open. With no menu row, the arrows fit beside the tabs in wide windows. If the arrows are hidden, use the document’s “…” menu.
- **Change styles** in Settings → Interface & Motion → Tabs & Icons → Tab Style. Choose Bookmarks, Joined or Pills. A separate setting determines when the tab strip appears. Standalone reading windows retain their compact layout.

Folio honors an explicit style choice. Without one, a theme that requests tabs inside the editor card still uses pills. To select Bookmarks in your configuration file, merge this key into the existing `ui` object and keep your other settings.

```json
{
  "ui": {
    "tabStyle": "bookmark"
  }
}
```

## Settings and feedback

Press **⌘,** on macOS or **Ctrl+,** on Windows and Linux. Select **Interface & Motion**. Both the separate settings window and the in-app panel use layered search, navigation, groups and controls. The screenshot shows an offscreen render. On a Mac, the desktop behind the window also affects its colors.

![Interface and Motion in the light theme](../.github/assets/folio-settings-light.png)

[View settings in the dark theme](../.github/assets/folio-settings-dark.png)

- **Transparency on macOS and Windows** — Turn on **Liquid Glass** and drag **Glass Transparency**. The defaults are 88% for light themes and 78% for dark themes. Folio keeps saved values. Choose **Reset** to follow the current theme. The slider controls how much of the system material shows through. System blur remains at 100%. A stronger tint behind settings keeps smaller text legible. On Windows, Folio uses DWM's Acrylic or Mica backdrop where available, falling back to system blur on older builds.
- **Clicking and switching** — A press compresses the control and lights the contact point. The tab underline and sidebar selection move with the document. If you switch categories or select another segment mid-transition, the highlight moves to the new selection from its current position. Labels and hit areas stay in place. Turn off **Selection highlight** to remove selection transitions or disable animations to stop all motion.
- **Keyboard navigation** — An outline marks the focused settings row. In Quick Open (**⌘P** on macOS, **Ctrl+P** on Windows and Linux), use **↑** and **↓** to select a document. Press **Enter** to open it or **⌘↩** (**Ctrl+Enter** on Windows and Linux) to open it in a new tab.
- **Reducing transparency** — Full screen, turning off native glass or using Reduce Transparency disables the window backdrop. High contrast uses solid surfaces and keeps the tab underline.

## Appearance and accessibility

![Dark Folio window with the menu and active tab on the same row](../.github/assets/folio-windows-files-dark.png)

The title area, active tab, sidebar and pop-up menus share theme colors. The writing surface has its own background. Pop-up menus have an opaque interior for legibility. Both examples are offscreen renders of the client's Windows layout.

| Platform | Material and fallback |
| --- | --- |
| macOS | Supported systems can display native glass behind the sidebar and bookmarks at the same time. Settings uses native glass behind navigation and a translucent background beneath option groups. Other configurations retain the existing backdrop or drawn controls. Reduce Transparency or Increase Contrast switches to solid surfaces. |
| Windows | Supported systems show DWM's Acrylic or Mica backdrop behind the sidebar, bookmarks and standalone settings navigation, layered with drawn gradients, highlights and shadows. Older builds use DWM blur behind the same regions. Disabling transparency effects, high contrast, Reduce Transparency or full screen selects solid surfaces. A native title bar leaves the caption buttons to the system. |
| Linux | Folio draws the same materials. It observes the desktop portal’s high contrast setting where available and recognizes explicit high contrast GTK themes. Otherwise it follows the current theme. |
| Web | The browser build shares the drawing code without desktop window APIs. The host browser supplies its window controls. |

## Maintaining the layout

The [layout code](../crates/folio-app/src/app/lifecycle/bookmark.rs) measures the seven localized menu labels in the current font. Drawing reuses these widths. A wide custom title bar reserves at least 64 logical pixels of continuous drag space before the caption buttons. Each split pane has its own tabs. The [Windows hit test](../crates/folio-app/src/app/input/mouse/window_hit.rs) scales interactive rectangles so that clicking menus, tabs and the new tab button does not start a window drag.

The [material renderer](../crates/folio-app/src/view/glass.rs) clips its work to damaged areas. [Press feedback](../crates/folio-app/src/app/animation/contact.rs) completes the downstroke even for quick taps and stops scheduling animation frames once a held press settles. The [settings panel](../crates/folio-app/src/view/settings/material.rs) clears its background to prevent opacity accumulating during scrolling. Folio draws highlights without sampling document pixels or blurring the entire window every frame. The [macOS backdrop](../crates/folio-app/src/macos/vibrancy.rs) reuses views across frames and checks system capabilities at runtime. Folio maintains the implementation here and builds without a sibling checkout.

The [segmented control](../crates/folio-app/src/app/animation/segment.rs) records the last rendered position and size relative to its track so it follows scrolling and zoom changes. When only the selection highlight in an in-app menu or Quick Open moves, Folio reuses the static background. Edits, scrolling in the editor and animation underneath the overlay invalidate that snapshot.

```sh
cargo test --locked -p folio-app --lib -- bookmark_ settings_vibrancy settings_navigation_moves quick_click_keeps document_sidebar_selection
cargo test --locked -p folio-app --lib -- animation::segment moving_menu_highlight writing_quick_open_glides closing_a_tab_does_not_press
cargo test --locked -p folio-cpui --lib
cargo test --locked -p folio-app --lib view::glass::tests
cargo test --locked -p folio-render --lib empty_clips_stay_empty_when_rounded_outward
cargo xtask test --all
```

Before a release, check Chinese and English menus, keyboard navigation, long titles, unsaved tabs, reordering, scaling, splits, the terminal and sidebar on real devices. On Windows, move the window across displays with different DPI settings, double-click to maximize and resize from an edge. On macOS, check traffic lights, full screen and accessibility changes. On Linux, exercise both native and custom title bars. Record package and upgrade results separately in line with the [release guide](../release/README.md).
