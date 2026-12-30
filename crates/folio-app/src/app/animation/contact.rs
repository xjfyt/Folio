//! 点按只改变控件的光影与内轮廓。命中矩形和实际操作不需要等待动画。
use super::*;

const DOWN: Duration = Duration::from_millis(76);
const RELEASE: Duration = Duration::from_millis(230);

#[derive(Clone, Copy)]
pub(in crate::app) struct Contact {
    point: (f32, f32),
    settings: bool,
    down: Clock,
    up: Option<Clock>,
}

/// 以原始点击区域取样一次。表面收缩后仍使用同一接触点和同一帧的压力。
#[derive(Clone, Copy, Default)]
pub(crate) struct GlassPress {
    pub point: (f32, f32),
    pub strength: f32,
}

impl Contact {
    fn release(&mut self) {
        // 很快的点按也画完压下这段。按住后不再请求帧，松开时才启动恢复。
        self.up.get_or_insert_with(|| {
            if self.down.done() {
                Clock::new(RELEASE)
            } else {
                self.down.then(RELEASE)
            }
        });
    }

    fn pressure(self) -> f32 {
        let t = self.up.map_or(0.0, |c| c.linear());
        let wave = (t * std::f32::consts::PI * 1.65).cos();
        let recover = (1.0 - t).powi(3) * (0.68 + 0.32 * wave);
        self.down.progress() * recover
    }
}

impl App {
    pub(in crate::app) fn begin_glass_press(&mut self) {
        let (x, y) = self.pointer.mouse;
        let l = &self.layout;
        let settings = self.settings.open;
        self.motion.contact = None;
        if self.overlays.form_dialog.is_some()
            || self.overlays.alert.is_some()
            || self.overlays.picker.open
            || self.overlays.context_menu.is_some()
            || (!settings
                && !l.sidebar.contains(x, y)
                && !l.bookmark_strip.contains(x, y)
                && !l.history_bar.contains(x, y)
                && !l.top_bar.contains(x, y))
        {
            return;
        }
        if let Some(down) = self.motion_clock(folio_config::Motion::Highlight, DOWN) {
            self.motion.contact = Some(Contact {
                point: (x, y),
                settings,
                down,
                up: None,
            });
            self.request_redraw();
        }
    }

    pub(in crate::app) fn end_glass_press(&mut self) {
        if let Some(contact) = &mut self.motion.contact {
            contact.release();
            self.request_redraw();
        }
    }

    /// 只对按下位置所在的控件生效。弹层关闭后不把反馈传到原位置下面的文档。
    pub(crate) fn glass_press(&self, rect: Rect) -> f32 {
        self.glass_contact(rect).strength
    }

    pub(crate) fn glass_contact(&self, rect: Rect) -> GlassPress {
        if let Some(press) = self.motion.contact
            && self.settings.open == press.settings
            && rect.contains(press.point.0, press.point.1)
        {
            return GlassPress {
                point: press.point,
                strength: press.pressure(),
            };
        }
        GlassPress::default()
    }

    pub(super) fn contact_moving(&self) -> bool {
        self.motion
            .contact
            .is_some_and(|press| press.up.is_some() || !press.down.done())
    }

    pub(super) fn settle_contact(&mut self) {
        if self.motion.contact.is_some_and(|press| {
            press.settings != self.settings.open
                || press.up.is_some_and(|clock| clock.done())
                || !self.motion_on(folio_config::Motion::Highlight)
        }) {
            self.motion.contact = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::event::MouseButton;

    #[test]
    fn closing_a_tab_does_not_press_the_neighbor_underneath() {
        let mut app = crate::app::snapshot::blank_app(false);
        app.new_file();
        app.new_file();
        let index = 0;
        let id = app.editor.documents[index].id;
        crate::app::snapshot::paint_once(&mut app);
        let close = app
            .hits
            .tabs
            .iter()
            .find(|t| t.index == index)
            .unwrap()
            .close;
        app.on_mouse_move(close.x + close.w * 0.5, close.y + close.h * 0.5);
        app.on_mouse_down(MouseButton::Left);
        assert_eq!(app.pointer.close_pressed, Some(id));
        // 离屏窗口没有系统时钟，模拟仍按住关闭键的最后一帧。
        app.motion.contact = Some(Contact {
            point: app.pointer.mouse,
            settings: false,
            down: Clock::stopped(DOWN, DOWN),
            up: None,
        });
        app.on_mouse_up(MouseButton::Left);
        assert!(app.editor.document(id).is_none());
        assert!(app.motion.contact.is_none());
    }

    #[test]
    fn quick_click_keeps_the_attack_and_a_held_press_can_idle() {
        let mut app = crate::app::snapshot::blank_app(false);
        let button = Rect::new(20.0, 10.0, 32.0, 28.0);
        let mut press = Contact {
            point: (32.0, 22.0),
            settings: false,
            down: Clock::stopped(DOWN, DOWN / 2),
            up: None,
        };
        press.release();
        app.motion.contact = Some(press);
        assert!(app.contact_moving());
        assert!(app.glass_press(button) > 0.8);
        assert_eq!(app.glass_press(Rect::new(56.0, 10.0, 32.0, 28.0)), 0.0);
        press.down = Clock::stopped(DOWN, DOWN);
        press.up = None;
        app.motion.contact = Some(press);
        assert!(!app.contact_moving());
        assert_eq!(app.glass_press(button), 1.0);
        app.end_glass_press();
        assert!(app.contact_moving());
        press.up = Some(Clock::stopped(RELEASE, RELEASE / 2));
        app.motion.contact = Some(press);
        assert!((0.0..0.1).contains(&app.glass_press(button)));
        app.settings.open = true;
        assert_eq!(app.glass_press(button), 0.0);
        app.settle_contact();
        assert!(app.motion.contact.is_none());
        app.settings.open = false;
        app.motion.contact = Some(press);
        app.config.ui_animations = Some(false);
        app.settle_contact();
        assert!(!app.contact_moving());
    }
}
