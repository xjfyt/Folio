# Folio brand assets · 品牌素材

![Folio](folio.svg)

The Folio wordmark pairs the original Xi symbol with outlined lettering. The orange dot on the **i** echoes the drop above Xi. The SVG switches lettering color with the viewer’s appearance and requires no fonts.

Folio 横标沿用小隙（Xi）图形，字母 **i** 上的橙色水滴与小隙头顶的水滴呼应。文字使用矢量轮廓，随系统明暗切换颜色，无需安装字体。

| Use · 用途 | SVG |
| --- | --- |
| Folio wordmark · 自适应横标 | [Folio](folio.svg) |
| Xi without lettering · 独立图形 | [Color · 透明彩色](mark.svg) · [Single color · 单色](mono.svg) (`currentColor`) |
| App and installer · 应用与安装包 | [App icon · 应用图标](../../../crates/folio-app/assets/icon.svg) |

## Desktop icons · 桌面图标

Run from the repository root after changing the app icon. The Windows executable embeds the tracked ICO. Packaging generates the PNGs. A wordmark change alone needs no icon rebuild.

修改应用图标后，从仓库根目录运行下列命令。Windows 可执行文件嵌入随源码提交的 ICO，打包时生成 PNG。只更新横标时无需重新生成图标。

```sh
cargo xtask icons target/brand
cp target/brand/folio.ico crates/folio-app/assets/folio.ico
cargo test --locked -p xtask icons::tests
```

On macOS, run `cargo xtask macos-icon target/brand/Folio.icns` to inspect the Dock icon. Keep the 920 px tile centered on the 1024 px canvas.

macOS 可用 `cargo xtask macos-icon target/brand/Folio.icns` 检查程序坞图标。保留 1024 像素画布和居中的 920 像素底板。

## Upstream artwork · 上游素材

Xi comes from [Plinth](https://github.com/DEEIX-AI/plinth). The original Plinth wordmarks use Fredoka at weight 610 and width 99. See [NOTICE](../../../NOTICE) for credits.

小隙图形来自上游 Plinth。原版横标采用 Fredoka，字重 610、宽度 99。完整署名见 [NOTICE](../../../NOTICE)。

[Plinth · Adaptive · 自适应](plinth.svg) · [On light · 浅底深字](plinth-on-light.svg) · [On dark · 深底浅字](plinth-on-dark.svg)
