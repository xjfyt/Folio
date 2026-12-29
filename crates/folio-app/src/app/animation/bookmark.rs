//! 书签短线在标签内容坐标中移动；滚动和窗格尺寸变化直接由布局负责。
use super::*;

const TRAVEL: Duration = Duration::from_millis(285);

#[derive(Debug, Default)]
pub(crate) struct Glide {
    target: Option<(DocumentId, Rect)>,
    flight: Option<(Rect, Clock)>,
}

impl Glide {
    pub(crate) fn moving(&self) -> bool {
        self.flight.is_some()
    }

    pub(crate) fn settle(&mut self) {
        if self.flight.is_some_and(|(_, clock)| clock.done()) {
            self.flight = None;
        }
    }

    /// 跨越较长距离时把拉伸限制在 12 px，终点的回弹不超过 2 px。
    fn current(&self, end: Rect) -> Rect {
        let Some((start, clock)) = self.flight else {
            return end;
        };
        let t = clock.linear();
        if t >= 1.0 {
            return end;
        }
        let travel = end.x + end.w * 0.5 - (start.x + start.w * 0.5);
        // 前半段先拉开两端，到位后轻微回弹。连续点按从上次位置接续。
        let u = (t / 0.72).min(1.0);
        let ease = 1.0 - (1.0 - u).powi(3) * (1.0 + 3.0 * u);
        let rebound = ((t - 0.72).max(0.0) / 0.28 * std::f32::consts::PI)
            .sin()
            .powi(2);
        let stretch = (travel.abs() * 0.16).min(12.0) * 4.0 * ease * (1.0 - ease);
        let width = start.w + (end.w - start.w) * ease + stretch - rebound;
        let center = start.x + start.w * 0.5 + travel * ease + travel.signum() * rebound * 1.6;
        Rect::new(center - width * 0.5, end.y, width, end.h)
    }
}

impl App {
    /// 只有两个已有、可见的文档互相切换时播放。新建、关闭和拖拽已有自己的位移动画。
    pub(crate) fn bookmark_line(&mut self, index: usize, tab: Rect, view: Rect) -> Rect {
        let id = self.editor.documents[index].id;
        let scroll = self.tabs.scroll;
        let width = (tab.w * 0.80).clamp(18.0, 54.0).min(tab.w);
        let dest = Rect::new(
            tab.x - view.x + scroll + (tab.w - width) * 0.5,
            view.h - 4.5,
            width,
            3.0,
        );
        let prev = self.tabs.bookmark.target;
        let following = self.motion_on(folio_config::Motion::Highlight)
            && !self.panes.drawing_background
            && self.dragged_tab().is_none()
            && self.tabs.opening.is_empty()
            && self.tabs.closing.is_empty()
            && self.tabs.slides.is_empty();
        if let Some((before, old)) = prev
            && following
            && old.y == dest.y
            && old.right() > scroll
            && old.x < scroll + view.w
        {
            if id != before {
                let start = self.tabs.bookmark.current(old);
                self.tabs.bookmark.flight = self.clock(TRAVEL).map(|c| (start, c));
            }
        } else {
            self.tabs.bookmark.flight = None;
        }
        self.tabs.bookmark.target = Some((id, dest));
        let mut line = self.tabs.bookmark.current(dest);
        line.x += view.x - scroll;
        line.y += view.y;
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bookmark_indicator_stretches_rebounds_and_settles() {
        let left = Rect::new(0., 35., 36., 3.);
        let right = Rect::new(200., 35., 36., 3.);
        let sample = |ms| Glide {
            target: None,
            flight: Some((left, Clock::stopped(TRAVEL, Duration::from_millis(ms)))),
        };
        assert_eq!(sample(0).current(right), left);
        let mid = sample(80).current(right);
        assert!(mid.x > left.x && mid.x < right.x);
        assert!(mid.w > left.w && mid.w <= left.w + 12.);
        let rebound = sample(246).current(right);
        assert!(rebound.x > right.x && rebound.x < right.x + 3.);
        let mut done = sample(285);
        done.settle();
        assert!(!done.moving());
        assert_eq!(done.current(right), right);
    }
}
