//! 分段滑块。只保留上次画出的形状，连续改选不累积动画队列。

use std::cell::Cell;

use super::{Clock, Rect};

#[derive(Debug, Clone, Copy)]
enum Origin<T> {
    Slot(T),
    /// 相对于底槽的矩形，滚动、缩放时随控件一起移动。
    Relative(Rect),
}

#[derive(Debug)]
pub(crate) struct SegmentSlide<T: Copy> {
    origin: Origin<T>,
    visible: Cell<Origin<T>>,
    pub(super) clock: Clock,
}

impl<T: Copy + Eq> SegmentSlide<T> {
    pub(in crate::app) fn retarget(from: T, to: T, running: Option<&Self>, fresh: Clock) -> Self {
        // 一帧内可能发生多次改选，尚未绘制时仍用上一次的起点。
        let visible = running.map_or(Origin::Slot(from), |slide| slide.visible.get());
        let (origin, clock) = match running {
            Some(slide) if matches!(slide.origin, Origin::Slot(old) if old == to) => {
                (Origin::Slot(from), slide.clock.reversed())
            }
            _ => (visible, fresh),
        };
        Self {
            origin,
            visible: Cell::new(visible),
            clock,
        }
    }

    pub(crate) fn sample(&self, track: Rect, to: Rect, slot: impl Fn(T) -> Option<Rect>) -> Rect {
        if track.w <= 0.0 || track.h <= 0.0 {
            return to;
        }
        let from = match self.origin {
            Origin::Slot(key) => slot(key).unwrap_or(to),
            Origin::Relative(r) => Rect::new(
                track.x + r.x * track.w,
                track.y + r.y * track.h,
                r.w * track.w,
                r.h * track.h,
            ),
        };
        let pill = folio_cpui::widgets::sliding_pill(from, to, self.clock.progress());
        self.visible.set(Origin::Relative(Rect::new(
            (pill.x - track.x) / track.w,
            (pill.y - track.y) / track.h,
            pill.w / track.w,
            pill.h / track.h,
        )));
        pill
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::animation::VIEW_SLIDE;
    use crate::app::workspace::Sidebar;
    use crate::layout::{Setting, SidebarView};
    use std::time::Duration;

    #[test]
    fn rapid_selection_of_a_third_segment_keeps_the_visible_shape() {
        let mut sidebar = Sidebar::default();
        let tabs = [
            (Rect::new(12., 7., 72., 24.), SidebarView::Files),
            (Rect::new(88., 7., 58., 24.), SidebarView::Outline),
            (Rect::new(150., 7., 84., 24.), SidebarView::Search),
        ];
        sidebar.select_view(
            SidebarView::Outline,
            Some(Clock::stopped(VIEW_SLIDE, VIEW_SLIDE / 5)),
        );
        let visible = sidebar.selected_tab(&tabs).unwrap();
        assert!(visible.x > 12. && visible.x < 88.);
        sidebar.select_view(
            SidebarView::Search,
            Some(Clock::stopped(VIEW_SLIDE, Duration::ZERO)),
        );
        let redirected = sidebar.selected_tab(&tabs).unwrap();
        assert!(
            (visible.x - redirected.x).abs() < 0.001,
            "{visible:?} -> {redirected:?}"
        );
        assert!((visible.w - redirected.w).abs() < 0.001);
        assert!((visible.h - redirected.h).abs() < 0.001);
        sidebar.select_view(SidebarView::Search, None);
        assert_eq!(sidebar.selected_tab(&tabs), Some(tabs[2].0));
    }

    #[test]
    fn four_unequal_segments_keep_their_place_through_resize_and_queued_clicks() {
        let track = Rect::new(20., 80., 256., 28.);
        let slots = [
            Rect::new(22., 82., 50., 24.),
            Rect::new(72., 82., 78., 24.),
            Rect::new(150., 82., 80., 24.),
            Rect::new(230., 82., 44., 24.),
        ];
        let fresh = Clock::stopped(VIEW_SLIDE, Duration::ZERO);
        let running = Clock::stopped(VIEW_SLIDE, VIEW_SLIDE / 5);
        let a = SegmentSlide::retarget(0, 1, None, running);
        let visible = a.sample(track, slots[1], |i: usize| slots.get(i).copied());
        let b = SegmentSlide::retarget(1, 3, Some(&a), fresh);
        let mut c = SegmentSlide::retarget(3, 2, Some(&b), fresh);
        // 两次点击之间没有绘制机会，下一帧又恰好滚动和缩放了控件。
        let moved = |r: Rect| Rect::new(r.x * 2., r.y - 60., r.w * 2., r.h);
        let sample = |slide: &SegmentSlide<usize>| {
            slide.sample(moved(track), moved(slots[2]), |i| {
                slots.get(i).copied().map(moved)
            })
        };
        let start = sample(&c);
        let expected = moved(visible);
        assert!((start.x - expected.x).abs() < 0.001);
        assert!((start.y - expected.y).abs() < 0.001);
        assert!((start.w - expected.w).abs() < 0.001);
        assert!((start.h - expected.h).abs() < 0.001);
        c.clock = Clock::stopped(VIEW_SLIDE, VIEW_SLIDE);
        assert_eq!(sample(&c), moved(slots[2]));
    }

    #[test]
    fn turning_motion_off_finishes_in_flight_selection() {
        let mut app = crate::app::snapshot::blank_app(false);
        let clock = Clock::stopped(VIEW_SLIDE, VIEW_SLIDE / 5);
        app.panels
            .sidebar
            .select_view(SidebarView::Search, Some(clock));
        app.settings.nav_slide = Some((2., clock));
        app.settings.switch_slide = Some((Setting::UiAnimations, clock));
        app.settings.segment_slide =
            Some((Setting::Theme, SegmentSlide::retarget(0, 1, None, clock)));
        app.config
            .ui_motion
            .set(folio_config::Motion::Highlight, Some(false));
        app.settle_animations();
        assert!(app.panels.sidebar.view_slide.is_some());
        assert!(app.settings.nav_slide.is_none());
        assert!(app.settings.segment_slide.is_none());
        assert!(app.settings.switch_slide.is_none());
        app.config.ui_animations = Some(false);
        app.settle_animations();
        assert!(app.panels.sidebar.view_slide.is_none());
        assert!(app.settings.switch_slide.is_none());
    }
}
