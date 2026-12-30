# 单行书签与液态玻璃

[English](../glass.md) · [Folio 使用说明](README.md) · [升级指南](upgrade.md)

单行书签是 Folio 开发版的默认标签样式。Windows 和 Linux 的宽窗口把菜单、文档标签和窗口按钮放在同一行。当前文档使用强调色文字和一条短线。背景变暗或关闭透明效果时，这条线仍然可见。macOS 保留系统菜单栏和窗口左上角的红绿灯。

![Folio 的浅色窗口，当前文档为旅行札记](../../.github/assets/folio-windows-files.png)

## 怎样使用

- **切换文档**　点击标签或使用标签栏右侧的下拉列表。标签放不下时可以横向滚动。要找回滚出视野的当前文档，在列表里再选一次它的标题。拖动标签可重新排列。标题相同时，Folio 会在空间允许时附上父目录名。
- **新建与管理标签**　新建、列表和更多操作紧跟最后一个标签。标签多时，这组按钮固定在可用空间右端。拖动工具按钮以外的空白处可以移动窗口。
- **查看修改状态**　未保存的文档显示圆点。鼠标移上去才显示关闭按钮。固定文档沿用图钉标识。
- **保留完整菜单**　在 Windows 和 Linux 中，打开“视图”菜单可切换平铺菜单栏。窗口缩小时整组标签移到下一行。菜单本身也放不下时，左上角出现菜单按钮，拉宽窗口会自动恢复。临时折叠时仍可用 Alt 加菜单助记键。
- **返回上一个位置**　展开平铺菜单和固定侧栏时，前进和后退位于侧栏顶部。没有文字菜单时，空间充足的窗口会在标签前显示这组按钮。看不到箭头时，打开当前文稿的“…”菜单。
- **切换样式**　打开「设置 → 界面与动效 → 标签页与图标 → 标签样式」。可选择单行书签、连体或胶囊。标签栏是否始终显示由另一项设置控制，独立阅读窗口保持精简。

Folio 保留已保存的标签样式。没有手动选择时，明确要求卡片内标签的主题仍使用胶囊。直接编辑配置时，可用以下片段指定单行书签。请把这一项合并到现有的 `ui` 中，保留其他设置。

```json
{
  "ui": {
    "tabStyle": "bookmark"
  }
}
```

## 设置与交互

按 **⌘,**（Windows 和 Linux 用 **Ctrl+,**），选择「界面与动效」。独立设置窗口和应用内设置面板都有分层的搜索框、导航、选项组和滑块。下图为客户端离屏渲染的设置布局，实际窗后颜色随桌面变化。

![设置中的界面与动效页面](../../.github/assets/folio-settings-light.png)

[查看深色设置](../../.github/assets/folio-settings-dark.png)

- **macOS 与 Windows 透明度**　打开「液态玻璃」，拖动「毛玻璃透明度」。新的默认值为浅色 88%、深色 78%，已保存的值优先。选择「恢复默认」可重新跟随主题。数值控制覆盖在系统材质上的底色，100% 仍保留系统模糊。设置正文比导航栏多一层底色，避免背景影响小字阅读。Windows 上优先使用 DWM 的 Acrylic 或 Mica 底衬，较旧版本回退到系统模糊。
- **点击和切换**　短按时控件边缘收紧，反光从点击处散开。标签短线和侧栏选中行一起切换。连续切换分类或点选分段选项时，滑块从当前位置转向新目标，文字和点击区域保持原位。关闭「选中高亮滑动」可停用选中项过渡，关闭动效总开关可停用全部过渡。
- **键盘操作**　用键盘在设置项之间移动时，外框标出当前焦点。按 **⌘P**（Windows 和 Linux 用 **Ctrl+P**）打开「快速打开」，用 **↑** 和 **↓** 选择文档。按 **Enter** 打开，或按 **⌘↩**（Windows 和 Linux 用 **Ctrl+Enter**）在新标签页打开。
- **减少透明度**　全屏、关闭原生玻璃或系统要求降低透明度时，Folio 关闭窗后透色。增强对比度模式下使用实色底面，标签仍有短线标记。

## 外观与辅助功能

![Folio 的深色窗口，菜单、书签与窗控位于同一行](../../.github/assets/folio-windows-files-dark.png)

标题区、当前标签、侧栏和弹出菜单共享主题色。正文保持独立的纸面底色，菜单文字背后使用不透明底面。两张示例图来自 Folio 客户端的离屏渲染，使用 Windows 窗口布局。

| 平台 | 材质与回退 |
| --- | --- |
| macOS | 在支持的系统上，侧栏与书签栏可同时使用原生玻璃。设置窗口的导航栏覆盖一层原生玻璃，右侧选项组叠在半透明底面上。其余情况沿用已有底衬或绘制材质。开启降低透明度或增强对比度后使用实色。 |
| Windows | 支持的系统在侧栏、书签栏与独立设置窗口的导航栏后显示 DWM 的 Acrylic 或 Mica 系统底衬，并叠加绘制的渐变、内沿反光和阴影。较旧版本在相同区域使用系统模糊。系统关闭透明效果、开启高对比度、要求降低透明度或进入全屏时改用实色。选择系统标题栏后由系统管理窗控。 |
| Linux | 使用相同的绘制材质。支持桌面门户的高对比度通知和显式 GTK 高对比度主题。桌面未提供这些信号时采用当前主题。 |
| Web | 书签与菜单控件复用绘制代码，不依赖桌面窗口 API。浏览器拥有自己的窗口按钮。 |

## 维护与验证

[标题区布局](../../crates/folio-app/src/app/lifecycle/bookmark.rs)按当前字体测量七个菜单标题，绘制复用同一组宽度。普通宽窗为系统窗控前的拖动区预留至少 64 个逻辑像素。分屏时每个窗格单独计算标签。Windows 的[窗口命中测试](../../crates/folio-app/src/app/input/mouse/window_hit.rs)使用缩放后的控件矩形，防止菜单、标签或新建按钮被当成拖窗空白。

[材质绘制](../../crates/folio-app/src/view/glass.rs)只处理需要更新的区域。[按压反馈](../../crates/folio-app/src/app/animation/contact.rs)保留一次短按的完整压下过程，长按稳定后停止为按压申请新帧。[设置面板](../../crates/folio-app/src/view/settings/material.rs)每帧重置底色，防止多次滚动叠成实色。高光不采样笔记正文，也无需对整窗逐帧模糊。[macOS 底衬](../../crates/folio-app/src/macos/vibrancy.rs)随窗口复用，系统能力不足时保留基本样式。Folio 在本仓库维护这些代码，构建时无需其他项目的工作目录。

[分段滑块](../../crates/folio-app/src/app/animation/segment.rs)记录上一次绘制的相对位置和宽度，缩放或滚动后仍跟随控件。只有窗口内菜单或快速打开的选中条移动时，Folio 复用下方的静态画面。编辑、滚动或下层动画会让这份缓存失效。

```sh
cargo test --locked -p folio-app --lib -- bookmark_ settings_vibrancy settings_navigation_moves quick_click_keeps document_sidebar_selection
cargo test --locked -p folio-app --lib -- animation::segment moving_menu_highlight writing_quick_open_glides closing_a_tab_does_not_press
cargo test --locked -p folio-cpui --lib
cargo test --locked -p folio-app --lib view::glass::tests
cargo test --locked -p folio-render --lib empty_clips_stay_empty_when_rounded_outward
cargo xtask test --all
```

发布前在实际设备上检查中文和英文菜单、键盘切换、长标题、未保存状态、拖动重排、窗口缩放、分屏、终端与侧栏。Windows 还需核对不同 DPI 之间的跨屏拖动、双击最大化和边缘缩放。macOS 需核对红绿灯、全屏和辅助功能切换。Linux 需同时覆盖原生和自绘标题栏。发布和升级结果分别记录，详见[发布手册](../../release/README.md)。
