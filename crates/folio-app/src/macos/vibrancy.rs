//! macOS 毛玻璃。保留原生窗口的背景、圆角和阴影，仅在画布下方放置系统材质。
//! 在提供 `NSGlassEffectView` 的系统上，导航区和书签条各自复用独立的玻璃。

use std::sync::OnceLock;

use folio_render::Rect;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, ClassBuilder, Sel};
use objc2::{MainThreadMarker, class, msg_send, sel};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use winit::window::Window;

use super::ns_view;

// NSVisualEffectMaterialPopover 的底色比 Sidebar 薄，叠加主题色后仍能看到窗后色彩。
const MATERIAL_POPOVER: isize = 6;
const BLEND_BEHIND_WINDOW: isize = 0;
const STATE_ACTIVE: isize = 1;
const WIDTH_HEIGHT_SIZABLE: usize = 2 | 16;
const ORDER_BELOW: isize = -1;

/// 每个窗口只挂载一份底衬。视图创建失败时保留不透明绘制，下一帧重试。
#[derive(Default)]
pub(crate) enum SidebarVibrancy {
    #[default]
    Off,
    Attached {
        backdrop: Retained<AnyObject>,
        glass: [Option<Retained<AnyObject>>; 2],
    },
    /// 离屏像素测试没有 `AppKit` 视图。
    #[cfg(test)]
    Simulated,
}

impl SidebarVibrancy {
    pub(crate) fn is_active(&self) -> bool {
        !matches!(self, Self::Off)
    }

    pub(crate) fn set_visible(&mut self, window: &Window, visible: bool) {
        if visible == self.is_active() {
            return;
        }
        if !visible {
            *self = Self::Off;
        } else if MainThreadMarker::new().is_some()
            && let Some(backdrop) = ns_view(window).and_then(attach)
        {
            *self = Self::Attached {
                backdrop,
                glass: [None, None],
            };
        }
    }

    /// 区域为窗口左上角起算的 `AppKit` 点数。导航与顶栏相互独立，收起一栏时保留另一栏。
    pub(crate) fn set_glass(&mut self, navigation: Option<Rect>, strip: Option<Rect>) {
        let Self::Attached { backdrop, glass } = self else {
            return;
        };
        if glass_class().is_none() {
            return;
        }
        // SAFETY: Attached 只在主线程构造和使用。bounds 是 NSRect，isFlipped 是 BOOL。
        let (bounds, flipped): (CGRect, bool) = unsafe {
            (
                msg_send![&**backdrop, bounds],
                msg_send![&**backdrop, isFlipped],
            )
        };
        for (view, rect) in glass.iter_mut().zip([navigation, strip]) {
            let frame = rect.and_then(|rect| glass_frame(bounds, flipped, rect));
            sync_glass(backdrop, view, frame);
        }
    }
}

fn sync_glass(
    backdrop: &AnyObject,
    glass: &mut Option<Retained<AnyObject>>,
    frame: Option<CGRect>,
) {
    let Some(frame) = frame else {
        if let Some(view) = glass.take() {
            // SAFETY: 在主线程移除己方创建的玻璃，保留原有底衬。
            unsafe {
                let () = msg_send![&*view, removeFromSuperview];
            }
        }
        return;
    };
    // SAFETY: 两个视图均由当前窗口持有。仅改变玻璃的 frame 和 CGFloat 类型的圆角。
    unsafe {
        let radius = 15.0_f64.min(frame.size.width.min(frame.size.height) * 0.5);
        if let Some(view) = glass {
            let previous: CGRect = msg_send![&**view, frame];
            if previous != frame {
                let () = msg_send![&**view, setFrame: frame];
                let () = msg_send![&**view, setCornerRadius: radius];
            }
        } else if let Some(view) = new_glass(frame) {
            let () = msg_send![&*view, setCornerRadius: radius];
            let () = msg_send![backdrop, addSubview: &*view];
            *glass = Some(view);
        }
    }
}

impl Drop for SidebarVibrancy {
    fn drop(&mut self) {
        if let Self::Attached { backdrop, .. } = self {
            // SAFETY: 在主线程释放。只移除自己持有的底衬及其子树，父视图已销毁时此调用无操作。
            unsafe {
                let () = msg_send![&**backdrop, removeFromSuperview];
            }
        }
    }
}

fn glass_frame(bounds: CGRect, flipped: bool, rect: Rect) -> Option<CGRect> {
    let [x, y, w, h] = [rect.x, rect.y, rect.w, rect.h].map(f64::from);
    if !(x + y + w + h).is_finite() || x < 0.0 || y < 0.0 {
        return None;
    }
    let w = w.min(bounds.size.width - x);
    let h = h.min(bounds.size.height - y);
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let y = if flipped {
        y
    } else {
        bounds.size.height - y - h
    };
    Some(CGRect::new(
        CGPoint::new(bounds.origin.x + x, bounds.origin.y + y),
        CGSize::new(w, h),
    ))
}

/// 运行时查询，不产生指向新版 `AppKit` 类的链接。旧系统保留原生毛玻璃。
fn glass_class() -> Option<&'static AnyClass> {
    static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
    *CLASS.get_or_init(|| {
        let class = AnyClass::get(c"NSGlassEffectView")?;
        for selector in [
            sel!(setStyle:),
            sel!(setContentView:),
            sel!(setCornerRadius:),
        ] {
            class.instance_method(selector)?;
        }
        Some(class)
    })
}

fn new_glass(frame: CGRect) -> Option<Retained<AnyObject>> {
    let view = new_view(glass_class()?, frame)?;
    // SAFETY: 主线程创建的 NSGlassEffectView。样式为 NSInteger，contentView 强持有空的 NSView。
    // 不移动 winit 画布，也不启用交互。外层 hitTest: 始终返回 nil。
    unsafe {
        // 下层 NSVisualEffectView 已做窗后模糊。Clear 避免两层材质叠成乳白实色。
        let () = msg_send![&*view, setStyle: 1_isize]; // NSGlassEffectViewStyleClear
        let content = new_view(class!(NSView), msg_send![&*view, bounds])?;
        let () = msg_send![&*content, setAutoresizingMask: WIDTH_HEIGHT_SIZABLE];
        let () = msg_send![&*view, setContentView: &*content];
    }
    Some(view)
}

fn new_view(class: &AnyClass, frame: CGRect) -> Option<Retained<AnyObject>> {
    // SAFETY: 调用方只传入 NSView 或其子类。主线程上 alloc + init 返回的引用交由 Retained 接管。
    unsafe {
        let view: *mut AnyObject = msg_send![class, alloc];
        if view.is_null() {
            return None;
        }
        let view: *mut AnyObject = msg_send![view, initWithFrame: frame];
        Retained::from_raw(view)
    }
}

fn attach(parent: &AnyObject) -> Option<Retained<AnyObject>> {
    let class = backdrop_class()?;
    // SAFETY: 主线程上的 parent 为存活的 winit NSView。NSView 的 bounds 是 CGRect，
    // 材质、混合模式、状态和排序为 NSInteger，自动缩放为 NSUInteger。底衬不参与辅助功能导航。
    unsafe {
        let bounds: CGRect = msg_send![parent, bounds];
        let view = new_view(class, bounds)?;
        let empty: *mut AnyObject = msg_send![class!(NSArray), array];
        let () = msg_send![&*view, setAccessibilityElement: false];
        let () = msg_send![&*view, setAccessibilityChildren: empty];
        let () = msg_send![&*view, setWantsLayer: true];
        let () = msg_send![&*view, setMaterial: MATERIAL_POPOVER];
        let () = msg_send![&*view, setBlendingMode: BLEND_BEHIND_WINDOW];
        // 默认跟随焦点时，打开设置就会使后面的工作区退成实色。完全遮挡时由窗口生命周期移除。
        let () = msg_send![&*view, setState: STATE_ACTIVE];
        let () = msg_send![&*view, setAutoresizingMask: WIDTH_HEIGHT_SIZABLE];
        // 画布 CALayer 的 zPosition 为 1。材质保持在最底层，跟随窗口的浅色或深色外观。
        let none: *mut AnyObject = std::ptr::null_mut();
        let () = msg_send![parent, addSubview: &*view, positioned: ORDER_BELOW, relativeTo: none];
        Some(view)
    }
}

/// 底衬只提供材质。点击、滚动、拖动和文件拖放仍由 winit 的内容视图处理。
fn backdrop_class() -> Option<&'static AnyClass> {
    static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
    *CLASS.get_or_init(|| {
        let mut builder = ClassBuilder::new(c"PlinthSidebarBackdrop", class!(NSVisualEffectView))?;
        type HitTest = extern "C-unwind" fn(*mut AnyObject, Sel, CGPoint) -> *mut AnyObject;
        // SAFETY: 签名与 -[NSView hitTest:] 一致，返回 nil 表示不接收命中。
        unsafe { builder.add_method(sel!(hitTest:), hit_test as HitTest) };
        Some(builder.register())
    })
}

extern "C-unwind" fn hit_test(_: *mut AnyObject, _: Sel, _: CGPoint) -> *mut AnyObject {
    std::ptr::null_mut()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos::tests::method_encoding;

    #[test]
    fn vibrancy_backdrop_matches_appkit_method_signatures() {
        use objc2::{Encode, runtime::Bool};

        let class = backdrop_class().unwrap();
        assert_eq!(
            method_encoding(class.name(), sel!(hitTest:), true),
            method_encoding(c"NSView", sel!(hitTest:), true),
        );
        for selector in [sel!(setMaterial:), sel!(setBlendingMode:), sel!(setState:)] {
            assert_eq!(method_encoding(class.name(), selector, true), "v@:q");
        }
        assert_eq!(
            method_encoding(class.name(), sel!(setAutoresizingMask:), true),
            "v@:Q"
        );
        assert_eq!(
            method_encoding(class.name(), sel!(setAccessibilityElement:), true),
            format!("v@:{}", Bool::ENCODING)
        );
        assert_eq!(
            method_encoding(class.name(), sel!(setAccessibilityChildren:), true),
            "v@:@"
        );
    }

    #[test]
    fn native_glass_signatures_match_the_available_appkit() {
        let Some(class) = AnyClass::get(c"NSGlassEffectView") else {
            assert!(glass_class().is_none());
            return;
        };
        assert!(glass_class().is_some());
        for (selector, encoding) in [
            (sel!(setStyle:), "v@:q"),
            (sel!(setCornerRadius:), "v@:d"),
            (sel!(setContentView:), "v@:@"),
        ] {
            assert_eq!(method_encoding(class.name(), selector, true), encoding);
        }
        assert_eq!(
            method_encoding(class.name(), sel!(setFrame:), true),
            method_encoding(c"NSView", sel!(setFrame:), true)
        );
    }

    #[test]
    fn native_glass_stays_inside_the_visible_band_in_both_coordinate_systems() {
        let bounds = CGRect::new(CGPoint::new(3.0, 5.0), CGSize::new(800.0, 600.0));
        let strip = Rect::new(0.0, 0.0, 801.0, 40.0);
        let top = glass_frame(bounds, false, strip).unwrap();
        assert_eq!(top.origin, CGPoint::new(3.0, 565.0));
        assert_eq!(top.size, CGSize::new(800.0, 40.0));
        let side = Rect::new(0.0, 40.0, 230.0, 560.0);
        assert_eq!(glass_frame(bounds, true, side).unwrap().origin.y, 45.0);
        assert_eq!(glass_frame(bounds, false, side).unwrap().origin.y, 5.0);
        assert!(glass_frame(bounds, false, Rect::default()).is_none());
        assert!(glass_frame(bounds, false, Rect::new(0.0, f32::NAN, 1.0, 10.0)).is_none());
    }
}
