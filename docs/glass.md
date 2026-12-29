# Bookmarks and glass controls

[简体中文](zh-CN/glass.md) · [Folio user guide](../README.md) · [Upgrade guide](upgrade.md)

Bookmarks is the default tab style in the development build. Wide Windows and Linux windows fit the menu, document tabs and window controls on one row. A short underline identifies the active document even with transparency disabled. macOS keeps its system menu and traffic lights.

![Light Folio window with three document tabs and a writing surface](../.github/assets/folio-windows-files.png)

## Working with tabs

- **Switch documents** by clicking a tab or using the list at the right end of the strip. Scroll horizontally to see more tabs. Drag to reorder. If two documents have the same name, Folio shows their parent folders when space permits.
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

## Appearance and accessibility

![Dark Folio window with the menu and active tab on the same row](../.github/assets/folio-windows-files-dark.png)

The title area, active tab, sidebar and pop-up menus share theme colors. The writing surface has its own background. Pop-up menus have an opaque interior for legibility. Both examples are offscreen renders of the client's Windows layout.

| Platform | Material and fallback |
| --- | --- |
| macOS | Where available and allowed by sidebar settings, a native glass view covers the visible sidebar or an exposed top strip. Other configurations retain the existing backdrop or drawn controls. Reduce Transparency or Increase Contrast switches to solid surfaces. |
| Windows | Folio draws gradients, highlights and shadows. Disabling transparency effects or enabling high contrast selects solid surfaces. A native title bar leaves the caption buttons to the system. |
| Linux | Folio draws the same materials. It observes the desktop portal’s high contrast setting where available and recognizes explicit high contrast GTK themes. Otherwise it follows the current theme. |
| Web | The browser build shares the drawing code without desktop window APIs. The host browser supplies its window controls. |

## Maintaining the layout

The [layout code](../crates/folio-app/src/app/lifecycle/bookmark.rs) measures the seven localized menu labels in the current font. Drawing reuses these widths. A wide custom title bar reserves at least 64 logical pixels of continuous drag space before the caption buttons. Each split pane has its own tabs. The [Windows hit test](../crates/folio-app/src/app/input/mouse/window_hit.rs) scales interactive rectangles so that clicking menus, tabs and the new tab button does not start a window drag.

The [material renderer](../crates/folio-app/src/view/glass.rs) clips its work to damaged areas. It draws highlights without sampling document pixels or blurring the entire window every frame. The [macOS backdrop](../crates/folio-app/src/macos/vibrancy.rs) reuses views across frames and checks system capabilities at runtime. Folio maintains the implementation here and builds without a sibling checkout.

```sh
cargo test --locked -p folio-app --lib bookmark_
cargo test --locked -p folio-app --lib view::glass::tests
cargo test --locked -p folio-render --lib empty_clips_stay_empty_when_rounded_outward
cargo xtask test --all
```

Before a release, check Chinese and English menus, keyboard navigation, long titles, unsaved tabs, reordering, scaling, splits, the terminal and sidebar on real devices. On Windows, move the window across displays with different DPI settings, double-click to maximize and resize from an edge. On macOS, check traffic lights, full screen and accessibility changes. On Linux, exercise both native and custom title bars. Record package and upgrade results separately in line with the [release guide](../release/README.md).
