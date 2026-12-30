//! Windows 原生玻璃底衬：让窗口中的透明像素透出 DWM 的系统背景与模糊。
//!
//! 与 macOS 的 `NSVisualEffectView` 类似，系统材质只从画布没有铺不透明底色的区域透出：
//! 侧栏、书签条与设置导航栏通过 `view::glass` 的半透明着色呈现系统模糊，
//! 编辑区仍由应用自己绘制不透明底色。系统关闭透明效果或开启高对比度时保持实色绘制。

use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

const DWMSBT_NONE: i32 = 0;
/// Mica Alt：透出桌面壁纸的 SystemBackdrop，兼容性最好。
const DWMSBT_MAINWINDOW: i32 = 2;
/// Acrylic：透出桌面与背后窗口的模糊，最接近 macOS 的液态玻璃。
const DWMSBT_TRANSIENTWINDOW: i32 = 3;
const DWM_BB_ENABLE: u32 = 1;
const DWM_BB_BLURREGION: u32 = 2;

/// 当前窗口是否启用了原生玻璃底衬；失败时保持不透明绘制，下一帧重试。
#[derive(Default)]
pub(crate) struct WindowVibrancy {
    active: bool,
}

impl WindowVibrancy {
    pub(crate) fn is_active(&self) -> bool {
        self.active
    }

    /// 按请求切换 DWM 底衬；系统不支持时保留原来的绘制方式。
    pub(crate) fn set_enabled(&mut self, window: &Window, enabled: bool) {
        if enabled == self.active {
            return;
        }
        let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|h| h.as_raw()) else {
            return;
        };
        let hwnd = handle.hwnd.get();
        if enabled {
            if !enable(hwnd) {
                return;
            }
        } else {
            disable(hwnd);
        }
        self.active = enabled;
    }
}

/// 启用空白模糊区域，并在支持的 Windows 版本上选择系统背景材质。
#[allow(unsafe_code)]
fn enable(hwnd: isize) -> bool {
    use windows_sys::Win32::Graphics::Dwm::{
        DWM_BLURBEHIND, DWMWA_SYSTEMBACKDROP_TYPE, DwmEnableBlurBehindWindow, DwmSetWindowAttribute,
    };
    use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject};
    // SAFETY: 空区域只作为模糊范围参数交给 DWM，调用后立即释放；句柄来自存活窗口。
    unsafe {
        let region = CreateRectRgn(0, 0, -1, -1);
        if region.is_null() {
            return false;
        }
        let blur = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
            fEnable: 1,
            hRgnBlur: region,
            fTransitionOnMaximized: 0,
        };
        let hr = DwmEnableBlurBehindWindow(hwnd as _, &blur);
        DeleteObject(region);
        if hr < 0 {
            return false;
        }
        let mut backdrop = DWMSBT_TRANSIENTWINDOW;
        if DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            (&raw mut backdrop).cast(),
            size_of::<i32>() as u32,
        ) < 0
        {
            backdrop = DWMSBT_MAINWINDOW;
            let _ = DwmSetWindowAttribute(
                hwnd as _,
                DWMWA_SYSTEMBACKDROP_TYPE as u32,
                (&raw mut backdrop).cast(),
                size_of::<i32>() as u32,
            );
        }
        true
    }
}

/// 关闭 DWM 底衬，恢复不透明窗口。
#[allow(unsafe_code)]
fn disable(hwnd: isize) {
    use windows_sys::Win32::Graphics::Dwm::{
        DWM_BLURBEHIND, DWMWA_SYSTEMBACKDROP_TYPE, DwmEnableBlurBehindWindow, DwmSetWindowAttribute,
    };
    // SAFETY: 句柄来自存活窗口；两项调用只修改本窗口的 DWM 属性。
    unsafe {
        let mut backdrop = DWMSBT_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd as _,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            (&raw mut backdrop).cast(),
            size_of::<i32>() as u32,
        );
        let blur = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE,
            fEnable: 0,
            hRgnBlur: std::ptr::null_mut(),
            fTransitionOnMaximized: 0,
        };
        let _ = DwmEnableBlurBehindWindow(hwnd as _, &blur);
    }
}
