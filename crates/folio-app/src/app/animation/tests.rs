//! 动画的测试辅助：固定时长的时钟。

use super::*;

impl Clock {
    /// 创建已用时间固定为 `at` 的时钟，仅用于测试。
    pub(in crate::app) fn frozen(at: Duration, duration: Duration) -> Clock {
        Clock {
            frozen: Some(at),
            ..Clock::new(duration)
        }
    }
}

#[test]
fn menu_pill_glide_retargets_continuously_and_snaps_on_context_change() {
    let mut pill = MenuPillGlide::default();
    assert_eq!(pill.step(1, 20.0, 24.0, true), (20.0, 24.0));
    assert!(!pill.animating());

    // Sample the start of the glide independently of the test thread's scheduling.
    assert_eq!(pill.step(1, 68.0, 32.0, true), (20.0, 24.0));
    pill.clock.as_mut().expect("glide started").frozen = Some(Duration::ZERO);
    assert!(pill.animating());
    assert_eq!(pill.step(1, 68.0, 32.0, true), (20.0, 24.0));
    pill.clock = Some(Clock::frozen(MENU_PILL_GLIDE / 2, MENU_PILL_GLIDE));
    let halfway = pill.step(1, 68.0, 32.0, true);
    assert_eq!(halfway, (62.0, 31.0));
    assert_eq!(pill.step(1, 8.0, 20.0, true), halfway);
    pill.clock = Some(Clock::frozen(MENU_PILL_GLIDE, MENU_PILL_GLIDE));
    assert!(pill.animating(), "到期的时钟应唤醒最后一帧");
    pill.settle();
    assert_eq!(pill.step(1, 8.0, 20.0, true), (8.0, 20.0));
    assert!(!pill.animating());
    assert_eq!(pill.step(1, 600.0, 20.0, true), (600.0, 20.0));
    assert!(!pill.animating());

    // Changing menu key snaps directly to the new target.
    assert_eq!(pill.step(2, 320.0, 28.0, true), (320.0, 28.0));
    assert!(!pill.animating());

    // Reduced motion snaps directly without animating.
    assert_eq!(pill.step(2, 180.0, 28.0, false), (180.0, 28.0));
    assert!(!pill.animating());
}

#[test]
fn selected_row_moves_with_the_list_even_mid_glide() {
    let mut pill = MenuPillGlide::default();
    let row = |y| Rect::new(8.0, y, 180.0, 25.0);
    // 保持同一文件选中。从常规滚动到触顶再回弹，不能产生第二个动画。
    for y in [102.0, 150.0, 189.0, 164.0, 150.0] {
        assert_eq!(pill.step_row(1, 378.0, row(y), true), row(y));
        assert!(!pill.animating());
    }
    // 切换文件途中发生滚动时，已启动的动画保留进度，完整叠加列表位移。
    pill.step_row(1, 432.0, row(204.0), true);
    assert!(pill.animating());
    pill.clock = Some(Clock::frozen(Duration::from_millis(40), MENU_PILL_GLIDE));
    let before = pill.step_row(1, 432.0, row(204.0), true);
    let after = pill.step_row(1, 432.0, row(171.0), true);
    assert!((before.y - after.y - 33.0).abs() < 0.001);
}
