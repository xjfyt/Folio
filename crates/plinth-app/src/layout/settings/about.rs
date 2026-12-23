//! 「关于」页的几何与内容：产品信息、版本号与各链接。

use plinth_i18n::t;

use super::Setting;
use crate::layout::SETTINGS_GLYPH_PAD;
use plinth_render::Rect;

/// 链接文字与其后外链箭头之间的距离，加上箭头的宽度（逻辑像素）。
pub const LINK_ICON_W: f32 = 6.0 + 9.0;

/// UI display name. Storage and platform IDs retain their existing identifiers.
pub fn product_name() -> &'static str {
    t!("product-name")
}

/// 让桌面菜单与设置页使用同一语言的官网入口。
pub fn website_url() -> &'static str {
    env!("CARGO_PKG_HOMEPAGE")
}

pub fn documentation_url() -> &'static str {
    guide_for(plinth_i18n::locale())
}

fn guide_for(locale: plinth_i18n::Locale) -> &'static str {
    match locale {
        plinth_i18n::Locale::ZhCn => concat!(
            env!("CARGO_PKG_REPOSITORY"),
            "/blob/HEAD/docs/zh-CN/README.md"
        ),
        plinth_i18n::Locale::EnUs => concat!(env!("CARGO_PKG_REPOSITORY"), "/blob/HEAD/README.md"),
    }
}

pub fn about_value(setting: Setting) -> Option<String> {
    let text = match setting {
        Setting::Version => return Some(display_version(plinth_version::VERSION)),
        Setting::ReleaseNotes => t!("settings-release-notes-view"),
        Setting::Website => website_url().trim_start_matches("https://"),
        Setting::Documentation => t!("settings-documentation-open"),
        _ => return None,
    };
    Some(text.to_owned())
}

pub fn about_link(setting: Setting) -> Option<String> {
    Some(match setting {
        Setting::Website => website_url().to_owned(),
        Setting::Documentation => documentation_url().to_owned(),
        _ => return None,
    })
}

/// 返回链接实际占的区域：右缘与控件 `control` 对齐，宽为内容宽 `content` 加左右内边距，不超过
/// 控件；悬停底色和点击范围都取这一块。
pub fn value_area(control: Rect, content: f32) -> Rect {
    let w = (content + 10.0 + SETTINGS_GLYPH_PAD).min(control.w);
    Rect::new(control.right() - w, control.y, w, control.h)
}

fn display_version(version: &str) -> String {
    match version.split_once("-beta.") {
        Some((base, number)) => format!("v{base} Beta {number}"),
        None => format!("v{version}"),
    }
}

/// 描述当前运行的构建，避免将 Intel 兼容版本误标成 Apple Silicon 版本。
pub fn platform_label() -> String {
    platform(std::env::consts::OS, std::env::consts::ARCH)
}

fn platform(os: &str, arch: &str) -> String {
    let system = match os {
        "macos" => "macOS",
        "windows" => "Windows",
        "linux" => "Linux",
        _ if arch == "wasm32" => return "Web".to_owned(),
        other => other,
    };
    let cpu = match (os, arch) {
        ("macos", "aarch64") => "Apple Silicon",
        ("macos", "x86_64") => "Intel",
        (_, "aarch64") => "ARM64",
        (_, "x86_64") => "x64",
        (_, other) => other,
    };
    format!("{system} · {cpu}")
}

/// 复制和诊断信息保留可直接查找发布记录的原始版本号。
pub fn version_label() -> String {
    format!("v{} · {}", plinth_version::VERSION, platform_label())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folio_project_links() {
        assert_eq!(
            about_value(Setting::Website).as_deref(),
            Some("github.com/xjfyt/Folio")
        );
        assert_eq!(
            guide_for(plinth_i18n::Locale::ZhCn),
            "https://github.com/xjfyt/Folio/blob/HEAD/docs/zh-CN/README.md"
        );
        assert_eq!(
            guide_for(plinth_i18n::Locale::EnUs),
            "https://github.com/xjfyt/Folio/blob/HEAD/README.md"
        );
        assert_eq!(
            crate::release_notes::RELEASES,
            "https://github.com/xjfyt/Folio/releases"
        );
    }

    #[test]
    fn display_labels_distinguish_builds_without_changing_release_ids() {
        assert_eq!(display_version("0.1.0-beta.5"), "v0.1.0 Beta 5");
        assert_eq!(display_version("1.2.0"), "v1.2.0");
        assert_eq!(platform("macos", "aarch64"), "macOS · Apple Silicon");
        assert_eq!(platform("macos", "x86_64"), "macOS · Intel");
        assert_eq!(platform("windows", "x86_64"), "Windows · x64");
        assert_eq!(platform("linux", "aarch64"), "Linux · ARM64");
        assert!(version_label().contains(plinth_version::VERSION));
    }
}
