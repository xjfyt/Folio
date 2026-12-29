//! 动画收尾的测试：动画在最后一帧绘制之前结束，避免画面停在接近终点的中间帧。

use std::time::Duration;

use super::*;

#[test]
fn document_tab_indicator_slides_across_the_gap_and_reverses_in_place() {
    use crate::app::animation::VIEW_SLIDE;

    let mut app = blank_app(false);
    app.panels.sidebar.legacy_chrome = false;
    app.restore_panel_width();
    app.restore_sidebar_for_window();
    app.new_file();
    paint(&mut app);
    let tabs = app.sidebar_tabs();
    let (files, outline) = (tabs[0].0, tabs[1].0);
    let pixel_at_seam = |app: &App| {
        let renderer = app.frame.renderer.as_ref().unwrap();
        let image = renderer.image().unwrap();
        let scale = renderer.scale_factor();
        let x = (files.right() * scale) as usize;
        // 选中面现在从分段控件中央滑过，检测两项之间的中点。
        let y = ((files.y + files.h * 0.5) * scale) as usize;
        image.pixels[y * image.width as usize + x]
    };
    let background = pixel_at_seam(&app);
    // 缓出曲线在时间约 1/5 时经过中点，选中条跨过两个点击区域的交界。
    let clock = Clock::frozen(VIEW_SLIDE / 5, VIEW_SLIDE);
    app.panels
        .sidebar
        .select_view(SidebarView::Outline, Some(clock));
    paint(&mut app);
    let shown = app.panels.sidebar.selected_tab(&tabs).unwrap();
    assert!(files.x < shown.x && shown.x < outline.x);
    assert_ne!(pixel_at_seam(&app), background);

    app.panels
        .sidebar
        .select_view(SidebarView::Files, Some(clock));
    let back = app.panels.sidebar.selected_tab(&tabs).unwrap();
    assert!((back.x - shown.x).abs() < 0.001);
    app.panels.sidebar.select_view(SidebarView::Outline, None);
    assert_eq!(app.panels.sidebar.selected_tab(&tabs), Some(outline));
    paint(&mut app);
    assert_eq!(pixel_at_seam(&app), background);
}

#[test]
fn tab_motion_tracks_document_membership_across_reorder_and_replacement() {
    let mut app = blank_app(false);
    for _ in 0..3 {
        app.editor.new_untitled();
    }
    app.note_opened_tabs();
    let id = app.editor.documents[0].id;
    app.tabs
        .opening
        .push((id, Clock::frozen(TAB_SLIDE / 2, TAB_SLIDE)));
    app.editor.move_document(0, 2);
    app.note_opened_tabs();
    assert_eq!(app.tab_grow(id), 0.875);
    assert_eq!(app.editor.close(2).unwrap().id, id);
    app.editor.new_untitled();
    app.note_opened_tabs();
    assert!(app.tabs.opening.is_empty());
    let known = app.tabs.known.as_ref().unwrap();
    assert_eq!(known.len(), 3);
    assert!(!known.contains(&id));
    assert!(app.editor.tabs().iter().all(|doc| known.contains(&doc.id)));
}

#[test]
fn idle_redraw_stops_when_a_cloud_transfer_loses_focus() {
    use crate::app::lifecycle::FrameDamage;
    use crate::app::workspace::cloud::CloudStatus;

    let dir = sample_folder("idle-cloud");
    let mut app = app_with(&dir, false);
    app.panels.sidebar.legacy_chrome = false;
    app.config.ui_animations = Some(true);
    let badge = Rect::new(24.0, 32.0, 16.0, 18.0);
    let now = web_time::Instant::now();
    for status in [CloudStatus::Uploading, CloudStatus::Downloading] {
        app.window.focused = true;
        app.frame.dirty = false;
        app.frame.damage = FrameDamage::Idle;
        app.hits.cloud_badges = vec![
            (badge, status),
            (Rect::default(), status),
            (Rect::new(24.0, 64.0, 16.0, 18.0), CloudStatus::OnlineOnly),
        ];
        let due = app.cloud_badge_tick(now).expect("visible transfer");
        assert!(due > now && !app.frame.dirty);
        assert!(app.cloud_badge_tick(due).unwrap() > due);
        assert!(matches!(&app.frame.damage, FrameDamage::Partial(rects) if rects == &[badge]));

        app.window.focused = false;
        app.frame.dirty = false;
        app.schedule_frame(due);
        assert!(app.frame.next_frame.is_none(), "{status:?}");
        assert!(app.cloud_badge_tick(due + Duration::from_secs(1)).is_none());
        assert!(!app.frame.dirty);
    }
    app.window.focused = true;
    app.config.ui_animations = Some(false);
    assert!(app.cloud_badge_tick(now).is_none());
    app.config.ui_animations = Some(true);
    app.hits.cloud_badges.clear();
    assert!(app.cloud_badge_tick(now).is_none());
}

#[test]
fn finished_animations_are_settled_before_the_last_frame() {
    let dir = sample_folder("animation-settle");
    let mut app = app_with(&dir, false);
    let at = |ms, duration| Clock::frozen(Duration::from_millis(ms), duration);

    // 动画尚未结束：保留状态，并继续安排下一帧。
    app.panels.sidebar.motion = Some(SidebarMotion {
        from: 0.0,
        clock: at(100, SIDEBAR_ANIMATION),
    });
    app.overlays.picker.motion = Some(PickerMotion {
        from: 100.0,
        to: 50.0,
        clock: at(159, PICKER_ANIMATION),
    });
    app.settle_animations();
    assert!(app.panels.sidebar.motion.is_some() && app.overlays.picker.motion.is_some());
    assert!(app.animating());

    // 动画已结束：在绘制前清除状态，使最后一帧画在终点位置，而不是停在接近终点的中间帧。
    app.panels.sidebar.motion = Some(SidebarMotion {
        from: 0.0,
        clock: at(200, SIDEBAR_ANIMATION),
    });
    app.overlays.picker.motion = Some(PickerMotion {
        from: 100.0,
        to: 50.0,
        clock: at(160, PICKER_ANIMATION),
    });
    app.panels.tree.motion = Some(TreeMotion {
        parent: 0,
        count: 1,
        expanding: true,
        removed: Vec::new(),
        clock: at(160, TREE_ANIMATION),
    });
    app.settle_animations();
    assert!(app.panels.sidebar.motion.is_none() && app.overlays.picker.motion.is_none());
    assert!(app.panels.tree.motion.is_none());
    assert!(!app.animating());

    // 没有窗口（测试环境）时不启动动画，界面直接到达终点。
    assert!(app.clock(TREE_ANIMATION).is_none());

    let _ = std::fs::remove_dir_all(&dir);
}
