# 升级 Folio

[English](../upgrade.md) · [简体中文主页](README.md) · [版本记录](../changelog/zh-CN.md)

Folio 独立发布。请从 [xjfyt/Folio 发布页](https://github.com/xjfyt/Folio/releases)手动下载新版本。这里发布的安装包不启用 Plinth 的自动更新源。比较版本时，请同时确认应用名称和发布仓库。

## 升级前

1. 在「设置 → 关于」记下当前版本，确认系统架构和安装方式。保存文稿并退出所有窗口。
2. 备份笔记目录和需要保留的本机数据。运行 `Folio config path` 可以找到配置文件。草稿和本机历史可能在另一处，详见[本机存储位置](privacy.md#本机存储位置)。这些备份可能含有笔记正文，请妥善保管。
3. 在同一版本的发布页下载对应架构的安装包和 `SHA256SUMS.txt`。确认下载文件的 SHA-256 与清单中对应文件名的值一致。若不一致，请停止安装并重新核对来源和版本。

## 沿用原安装方式

| 原安装方式 | 升级方法 |
| --- | --- |
| Windows 安装版 | 当前用户版使用 `-setup.exe`，所有用户版使用 `.msi`。两者分别升级。默认安装在 `Folio` 目录，升级时保留自定义路径。再次运行同一版本的 MSI 会进入维护模式。 |
| Windows 便携 ZIP | 解压到新目录。在首次启动新版前，复制原有的 `data` 目录到新程序旁，保留原数据。如果目标已有个人数据，先分别备份，避免覆盖。 |
| Windows Scoop | 沿用原来的 Scoop 安装。清单会保留 `data` 目录。 |
| macOS | 选择 Apple 芯片或 Intel 对应的 DMG 或 ZIP，把解压或挂载得到的 `Folio.app` 放回原安装位置。 |
| Linux | DEB 和 RPM 沿用系统包管理器。AppImage 退出后更新对应文件并检查执行权限。使用 tar.gz 时解压到新目录，保持 `Folio` 和 `Folio-pty` 在一起。 |

Windows 安装包未签名。macOS 采用临时签名，未经 Apple 公证。系统提示与预期不符时，请先核对包的来源。

## 升级后

重新打开 Folio，在「设置 → 关于」核对版本。检查最近的工作区、文稿、草稿、历史和偏好设置。Windows 使用 `Folio.exe` 和 `Folio-pty.exe`。旧任务栏快捷方式失效时，可从开始菜单重新固定。

为兼容现有安装，Folio 继续使用部分原有的平台标识、`Plinth` 或 `plinth` 数据目录和工作区中的 `.plinth`。无需重命名这些目录。如果安装过其他使用相同路径的版本，请先确认读取位置，避免同时写入。

如果设置或草稿看似丢失，请先退出，保留原件与备份，核对安装方式和数据目录。向 [Folio 提交问题](https://github.com/xjfyt/Folio/issues/new/choose)时请注明新旧版本、操作系统、架构及安装方式，并隐去个人信息和真实路径。

维护者可查阅[发布手册](../../release/README.md)和[兼容性测试](CONTRIBUTING.md#复现与回归)。[Plinth 历史签名与升级记录](plinth-upgrade-history.md)仅供核对原项目的历史行为。
