//! 其他平台的呈现：直接画进 `softbuffer` 的窗口缓冲并呈现。
//!
//! 窗口缓冲与画面一样大（4K 画面约 32 MB）。停止绘制 [`RELEASE_IDLE`] 后释放，下一帧重建：
//! 呈现后窗口系统已复制画面（Windows 上等 GDI 执行完复制，见 `flush_copies`），释放后窗口仍
//! 显示最后一帧，需要重画时再重建。Wayland 上不释放：合成器在发出 `wl_buffer.release` 之前
//! 仍可能读取已提交的缓冲。

use std::num::NonZeroU32;
use std::sync::Arc;
use web_time::{Duration, Instant};

use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use crate::draw::canvas::{Canvas, IRect};
use crate::region::{self, Region};

/// 停止绘制后释放窗口缓冲之前等待的时长。
///
/// 长于光标闪烁的间隔（530 ms）：闪烁期间每次闪烁都会绘制，缓冲不会反复释放和重建。取自调参：
/// 停止操作约 2 s 后释放；重建的代价是下一帧多一次与画面同样大的分配。
const RELEASE_IDLE: Duration = Duration::from_secs(2);

/// 软件缓冲呈现器：持有窗口的 `softbuffer` 表面，空闲时释放。
pub(crate) struct Presenter {
    /// 重建表面所用的 `softbuffer` 上下文。
    context: softbuffer::Context<Arc<Window>>,
    /// 呈现目标窗口。
    window: Arc<Window>,
    /// 窗口对应的 `softbuffer` 表面，缓冲里每个像素为 `0xAARRGGBB`；空闲时释放为 `None`。
    surface: Option<softbuffer::Surface<Arc<Window>, Arc<Window>>>,
    /// 窗口客户区宽度（物理像素），不小于 1。
    width: u32,
    /// 窗口客户区高度（物理像素），不小于 1。
    height: u32,
    /// 最近一次呈现的时刻；表面已释放或尚未呈现时为 `None`。
    presented: Option<Instant>,
    /// 空闲时能否释放表面：Wayland 上为 `false`（见模块文档）。
    releasable: bool,
    /// 系统是否保留上次提交之外的区域：Windows 与 Wayland 为 `true`，X11 为 `false`。
    partial: bool,
    /// 当前尺寸下是否已至少成功呈现过一帧。
    has_presented: bool,
    /// 是否向窗口提交逐像素透明度（Windows 原生玻璃底衬开启时为真）。
    #[cfg(windows)]
    alpha: bool,
    /// 带 alpha 的 DIB 呈现面；只在 `alpha` 为真时创建。
    #[cfg(windows)]
    alpha_surface: Option<AlphaSurface>,
}

impl Presenter {
    /// 创建呈现器，呈现目标是 `window`。
    ///
    /// # Errors
    ///
    /// 创建 `softbuffer` 上下文或表面失败时返回错误描述。
    pub(crate) fn new(window: &Arc<Window>) -> Result<Self, String> {
        let context = softbuffer::Context::new(window.clone()).map_err(|e| e.to_string())?;
        let surface =
            softbuffer::Surface::new(&context, window.clone()).map_err(|e| e.to_string())?;
        let raw = window.window_handle().map(|handle| handle.as_raw());
        let wayland = matches!(raw, Ok(RawWindowHandle::Wayland(_)));
        let x11 = matches!(raw, Ok(RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_)));
        let mut presenter = Self {
            context,
            window: window.clone(),
            surface: Some(surface),
            width: 0,
            height: 0,
            presented: None,
            releasable: !wayland,
            partial: !x11,
            has_presented: false,
            #[cfg(windows)]
            alpha: false,
            #[cfg(windows)]
            alpha_surface: None,
        };
        let size = window.inner_size();
        presenter.resize(size.width, size.height, window.scale_factor());
        Ok(presenter)
    }

    /// 更新窗口尺寸（物理像素，小于 1 的按 1 处理）；参数 `_scale` 不使用。
    ///
    /// 表面已释放时只记下尺寸，重建时使用。
    pub(crate) fn resize(&mut self, width: u32, height: u32, _scale: f64) {
        let size = (width.max(1), height.max(1));
        if size != (self.width, self.height) {
            (self.width, self.height) = size;
            self.has_presented = false;
        }
        if let Some(surface) = &mut self.surface {
            let _ = surface.resize(nonzero(self.width), nonzero(self.height));
        }
    }

    /// 返回当前画面尺寸（物理像素）。
    pub(crate) fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// 把 `paint` 画进 `softbuffer` 的窗口缓冲并呈现；表面已释放时先重建，取不到缓冲时跳过
    /// 本帧。
    ///
    /// 总是返回 `Some`：这里不等待缓冲，取不到时在下一次屏幕刷新时重试也取不到。`paint` 直接
    /// 画进窗口缓冲（行距等于画面宽度），不另备一块同样大的像素缓冲再整块拷贝。
    /// `timed` 为真时返回本次获取与呈现缓冲所用的时长（不含 `paint`），为假时不计时并返回零。
    pub(crate) fn frame(
        &mut self,
        timed: bool,
        paint: impl FnOnce(Canvas<'_>, Option<u32>) -> Option<Region>,
    ) -> Option<Duration> {
        let (width, height) = (self.width as usize, self.height as usize);
        let acquire_start = timed.then(Instant::now);
        if self.surface.is_none() {
            let Ok(mut surface) = softbuffer::Surface::new(&self.context, self.window.clone())
            else {
                return Some(Duration::ZERO);
            };
            let _ = surface.resize(nonzero(self.width), nonzero(self.height));
            self.surface = Some(surface);
        }
        let Some(Ok(mut buffer)) = self.surface.as_mut().map(|s| s.buffer_mut()) else {
            return Some(Duration::ZERO);
        };
        // 调整尺寸失败时缓冲还是原来的大小，装不下这一帧，跳过。
        if buffer.len() != width * height {
            return Some(Duration::ZERO);
        }
        let partial = self.partial && !invalidated(&self.window);
        let age = u32::from(buffer.age());
        let pre_present = acquire_start.map_or(Duration::ZERO, |t| t.elapsed());
        let painted = paint(
            Canvas::new(&mut buffer[..], width, height, width),
            (age > 0).then_some(age),
        );
        let commit_start = timed.then(Instant::now);
        let mut rects = [UNSET; region::MAX];
        let size = (self.width, self.height);
        #[cfg(windows)]
        if self.alpha {
            if self
                .alpha_surface
                .as_ref()
                .is_none_or(|surface| (surface.width, surface.height) != size)
            {
                self.alpha_surface = AlphaSurface::new(size.0, size.1);
            }
            if let Some(surface) = &mut self.alpha_surface {
                present_alpha(surface, &self.window, &buffer);
            }
        } else {
            let _ = match damage(painted.filter(|_| partial), size, &mut rects) {
                Some(rects) => buffer.present_with_damage(rects),
                None => buffer.present(),
            };
        }
        #[cfg(not(windows))]
        {
            let _ = match damage(painted.filter(|_| partial), size, &mut rects) {
                Some(rects) => buffer.present_with_damage(rects),
                None => buffer.present(),
            };
        }
        flush_copies();
        let present = pre_present + commit_start.map_or(Duration::ZERO, |t| t.elapsed());
        self.has_presented = true;
        self.presented = Some(Instant::now());
        Some(present)
    }

    /// 返回应当释放空闲的窗口缓冲的时刻：最近一次呈现之后 [`RELEASE_IDLE`]；表面已释放、
    /// 尚未呈现或不能释放时为 `None`。
    pub(crate) fn purgeable_at(&self) -> Option<Instant> {
        let held = self.releasable && self.surface.is_some();
        self.presented.filter(|_| held).map(|at| at + RELEASE_IDLE)
    }

    /// 停止绘制超过 [`RELEASE_IDLE`] 后释放窗口缓冲；下一帧重建。
    pub(crate) fn make_idle_purgeable(&mut self) {
        if self.purgeable_at().is_some_and(|at| Instant::now() >= at) {
            self.surface = None;
            self.presented = None;
        }
    }

    /// 返回内容被系统收回的缓冲的块数，恒为 0。
    pub(crate) fn take_reclaimed(&mut self) -> u32 {
        0
    }

    /// 设置窗口是否在前台；`softbuffer` 的缓冲不区分前后台，什么也不做。
    pub(crate) fn set_foreground(&mut self, _foreground: bool) {}

    /// 当前窗口系统是否仍保留上一帧画面（前置规避 `cpui#425`：Windows 上未系统失效时直接跳过空闲帧拷贝）。
    #[cfg_attr(all(unix, not(target_os = "macos")), allow(dead_code))]
    pub(crate) fn retains(&self) -> bool {
        self.has_presented && self.partial && !invalidated(&self.window)
    }

    /// 设置窗口是否完全看不见；空闲的缓冲由 [`Self::make_idle_purgeable`] 释放，此处不做处理。
    pub(crate) fn set_occluded(&mut self, _occluded: bool) -> bool {
        false
    }

    /// Windows 上启用原生玻璃时通过 `AlphaBlend` 提交预乘 alpha 像素；其余平台仍为不透明。
    #[cfg_attr(all(unix, not(target_os = "macos")), allow(dead_code))]
    pub(crate) fn supports_window_alpha(&self) -> bool {
        cfg!(windows)
    }

    /// 切换窗口呈现层是否不透明；Windows 上启用原生玻璃时设为 `false` 以透出 DWM 底衬。
    #[cfg_attr(all(unix, not(target_os = "macos")), allow(dead_code))]
    pub(crate) fn set_opaque(&mut self, opaque: bool) -> bool {
        #[cfg(windows)]
        {
            let alpha = !opaque;
            if self.alpha == alpha {
                return false;
            }
            self.alpha = alpha;
            if !alpha {
                self.alpha_surface = None;
            }
            true
        }
        #[cfg(not(windows))]
        {
            let _ = opaque;
            false
        }
    }
}

/// Windows 上用于带 alpha 提交的 32 位预乘 DIB 呈现面。
#[cfg(windows)]
struct AlphaSurface {
    dc: windows_sys::Win32::Graphics::Gdi::HDC,
    bitmap: windows_sys::Win32::Graphics::Gdi::HBITMAP,
    old: windows_sys::Win32::Graphics::Gdi::HGDIOBJ,
    bits: *mut u32,
    width: u32,
    height: u32,
}

#[cfg(windows)]
impl AlphaSurface {
    /// 创建与窗口像素尺寸一致的自上而下 DIB，失败时返回 `None`。
    #[allow(unsafe_code)]
    fn new(width: u32, height: u32) -> Option<Self> {
        use windows_sys::Win32::Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection,
            DIB_RGB_COLORS, DeleteDC, SelectObject,
        };
        // SAFETY: 所有 GDI 调用只使用本函数创建的句柄；信息结构按实际大小初始化，内存 DC 在出错时释放。
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width as i32;
            info.bmiHeader.biHeight = -(height as i32);
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut bits = std::ptr::null_mut();
            let bitmap = CreateDIBSection(
                dc,
                &info,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            );
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bitmap);
            Some(Self {
                dc,
                bitmap,
                old,
                bits: bits.cast(),
                width,
                height,
            })
        }
    }
}

#[cfg(windows)]
impl Drop for AlphaSurface {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        use windows_sys::Win32::Graphics::Gdi::{DeleteDC, DeleteObject, SelectObject};
        // SAFETY: 释放由本结构创建的 DIB 与内存 DC，恢复进入 DC 时替换出的原对象。
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// 把预乘 `0xAARRGGBB` 像素通过 `AlphaBlend` 提交到窗口客户区，保留逐像素透明度。
#[cfg(windows)]
#[allow(unsafe_code)]
fn present_alpha(surface: &mut AlphaSurface, window: &Window, pixels: &[u32]) {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Gdi::{
        AC_SRC_ALPHA, AC_SRC_OVER, AlphaBlend, BLENDFUNCTION, GetDC, ReleaseDC,
    };
    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|h| h.as_raw()) else {
        return;
    };
    let hwnd = handle.hwnd.get() as HWND;
    // SAFETY: `pixels` 与 DIB 大小一致（由 `frame` 校验），`hwnd` 来自存活窗口；
    // 源像素为 Canvas 输出的预乘 alpha，符合 AC_SRC_ALPHA 的要求。
    unsafe {
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), surface.bits, pixels.len());
        let dst = GetDC(hwnd);
        if dst.is_null() {
            return;
        }
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = AlphaBlend(
            dst,
            0,
            0,
            surface.width as i32,
            surface.height as i32,
            surface.dc,
            0,
            0,
            surface.width as i32,
            surface.height as i32,
            blend,
        );
        ReleaseDC(hwnd, dst);
    }
}

/// 执行当前线程排队的 GDI 调用，使呈现时的 `BitBlt` 在改写或释放窗口缓冲之前复制完。
///
/// GDI 按线程攒批执行返回 `BOOL` 的绘制调用；窗口缓冲是 DIB 区块，直接读写其像素之前须调用
/// `GdiFlush`（见 `CreateDIBSection` 的说明）。
#[cfg(windows)]
// 本函数只有对 `GdiFlush` 的一次调用需要 `unsafe`，因此只在此处放开 `unsafe_code`。
#[allow(unsafe_code)]
fn flush_copies() {
    // SAFETY: `GdiFlush` 没有参数和前置条件，只作用于调用线程排队的 GDI 调用。
    unsafe { windows_sys::Win32::Graphics::Gdi::GdiFlush() };
}

#[cfg(not(windows))]
fn flush_copies() {}

/// 检查窗口是否已被系统标记重绘区域（winit 在 Windows 清空更新区之前即触发重绘事件）。
#[cfg(windows)]
#[allow(unsafe_code)]
fn invalidated(window: &Window) -> bool {
    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|h| h.as_raw()) else {
        return false;
    };
    // SAFETY: 句柄来自存活窗口；传入空矩形指针仅查询是否存在无效区，不清除也不修改系统状态。
    unsafe {
        windows_sys::Win32::Graphics::Gdi::GetUpdateRect(
            handle.hwnd.get() as _,
            std::ptr::null_mut(),
            0,
        ) != 0
    }
}

#[cfg(not(windows))]
fn invalidated(_window: &Window) -> bool {
    false
}

/// [`damage`] 填入局部脏区前的占位矩形。
const UNSET: softbuffer::Rect = softbuffer::Rect {
    x: 0,
    y: 0,
    width: NonZeroU32::MIN,
    height: NonZeroU32::MIN,
};

/// 将本帧实绘的脏区裁剪为 `softbuffer` 所需的物理矩形切片；空集或无法局部提交时返回 `None`。
fn damage(
    painted: Option<Region>,
    (width, height): (u32, u32),
    out: &mut [softbuffer::Rect; region::MAX],
) -> Option<&[softbuffer::Rect]> {
    let all = IRect::new(0, 0, width as i32, height as i32);
    let mut count = 0;
    for rect in painted?.iter().map(|rect| rect.intersect(all)) {
        if !rect.is_empty() {
            out[count] = softbuffer::Rect {
                x: rect.x0 as u32,
                y: rect.y0 as u32,
                width: nonzero(rect.width() as u32),
                height: nonzero(rect.height() as u32),
            };
            count += 1;
        }
    }
    (count > 0).then(|| &out[..count])
}

/// 把不小于 1 的尺寸转为 `NonZeroU32`。
fn nonzero(value: u32) -> NonZeroU32 {
    NonZeroU32::new(value).expect("调用方已保证不为 0")
}
