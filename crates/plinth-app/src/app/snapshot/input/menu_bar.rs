//! 平铺菜单的标题宽度、交互底色与键盘入口。

use super::*;
use crate::app::desktop_menu::spec::MenuSection;
use crate::app::input::keyboard::KeyPress;
use plinth_render::FontKind;
use winit::event::ElementState;
use winit::keyboard::{Key, KeyCode, KeyLocation, ModifiersState, PhysicalKey};

#[test]
fn menu_titles_use_only_the_localized_text_and_keep_alt_shortcuts() {
    let mut app = blank_app(false);
    app.window.app_menu = true;
    paint(&mut app);
    let sections = app.hits.menu_sections.clone();
    assert_eq!(sections.len(), MenuSection::ALL.len());
    let renderer = app.frame.renderer.as_ref().unwrap();
    for &(rect, section) in &sections {
        let title = renderer.measure(FontKind::Ui, app.fonts.ui, section.title());
        assert_eq!(rect.w, title.ceil() + 20.0);
        assert_eq!(rect.h, app.layout.menu_bar.h);
    }

    app.pointer.modifiers = ModifiersState::ALT;
    for (section, (base, code)) in MenuSection::ALL.into_iter().zip([
        ("f", KeyCode::KeyF),
        ("e", KeyCode::KeyE),
        ("p", KeyCode::KeyP),
        ("o", KeyCode::KeyO),
        ("v", KeyCode::KeyV),
        ("t", KeyCode::KeyT),
        ("h", KeyCode::KeyH),
    ]) {
        let key = KeyPress {
            state: ElementState::Pressed,
            logical_key: Key::Character(base.into()),
            physical_key: PhysicalKey::Code(code),
            location: KeyLocation::Standard,
            text: None,
            repeat: false,
        };
        app.on_key_press(&key, base, None);
        assert_eq!(
            app.overlays.menu_button,
            Some(MenuButton::MenuSection(section))
        );
    }
    paint(&mut app);
    assert_eq!(app.hits.menu_sections, sections);
}

#[test]
fn menu_hover_is_inset_but_the_whole_row_is_clickable_in_both_themes() {
    for dark in [false, true] {
        let mut app = blank_app(dark);
        app.window.app_menu = true;
        app.window.controls = true;
        paint(&mut app);
        let (rect, section) = app.hits.menu_sections[0];
        let x = rect.x + 5.0;
        let pixel = |app: &App, y: f32| {
            let renderer = app.frame.renderer.as_ref().unwrap();
            let scale = renderer.scale_factor();
            let image = renderer.image().unwrap();
            image.pixels[(y * scale) as usize * image.width as usize + (x * scale) as usize]
        };
        let edge = rect.y + 1.0;
        let middle = rect.y + rect.h * 0.5;
        let background = pixel(&app, middle);
        app.on_mouse_move(x, edge);
        paint(&mut app);
        assert_eq!(app.pointer.hover, Hover::MenuSection(section));
        assert_eq!(pixel(&app, edge), background);
        assert_ne!(pixel(&app, middle), background);
        app.on_mouse_down(MouseButton::Left);
        app.on_mouse_up(MouseButton::Left);
        assert_eq!(
            app.overlays.menu_button,
            Some(MenuButton::MenuSection(section))
        );
    }
}
