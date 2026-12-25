//! Uses GPUI's in-memory TestPlatform. No native OS windows, input or clipboard.
use super::Toolbox;
use gpui_kit::component::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{px, size, AppContext, TestAppContext};

#[gpui_kit::test]
fn render_all_pages_and_process_results(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let ui = cx.new(|cx| Toolbox::new(window, cx));
        view = Some(ui.clone());
        Root::new(ui, window, cx)
    });
    let view = view.unwrap();
    for (page, expected) in [
        (0, "Dev Toolbox"),
        (1, "SGVsbG8s"),
        (2, "hello@example.com"),
        (3, "-Hello, world!"),
    ] {
        cx.update(|window, cx| {
            view.update(cx, |ui, cx| {
                ui.page = page;
                cx.notify();
            });
            window.render_frame(cx);
            window.click(("operation", 0usize), cx);
        });
        cx.run_until_parked();
        view.read_with(cx, |ui, cx| {
            assert!(!ui.busy, "page {page} did not finish");
            assert!(!ui.error, "page {page}: {}", ui.status);
            assert!(
                ui.output[page].read(cx).value().contains(expected),
                "page {page}"
            );
        });
        cx.update(|window, cx| {
            window.render_frame(cx);
            window.click("back", cx);
        });
        view.read_with(cx, |ui, cx| {
            assert_eq!(
                ui.source[page].read(cx).value(),
                ui.output[page].read(cx).value()
            );
        });
    }
    // Render the database page and exercise its asynchronous error path without opening a real database.
    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = 4;
            cx.notify();
        });
        window.render_frame(cx);
        window.click(("operation", 0usize), cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |ui, _| {
        assert!(!ui.busy);
        assert!(ui.error);
    });
}

#[gpui_kit::test]
fn errors_clear_and_page_state_are_consistent(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let ui = cx.new(|cx| Toolbox::new(window, cx));
        view = Some(ui.clone());
        Root::new(ui, window, cx)
    });
    let view = view.unwrap();
    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.source[0].update(cx, |s, cx| s.set_value("{broken", window, cx))
        });
        window.render_frame(cx);
        window.click(("operation", 0usize), cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |ui, cx| {
        assert!(ui.error);
        assert!(ui.output[0].read(cx).value().is_empty());
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("clear", cx);
    });
    view.read_with(cx, |ui, cx| {
        assert!(ui.source[0].read(cx).value().is_empty());
        assert!(ui.output[0].read(cx).value().is_empty());
        assert!(!ui.error, "clearing an error must reset the error status");
    });
}

#[gpui_kit::test]
fn controls_fit_minimum_and_default_window_sizes(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for (width, height) in [(1100., 700.), (1320., 860.)] {
        let mut view = None;
        let handle = cx.open_window(size(px(width), px(height)), |window, cx| {
            let ui = cx.new(|cx| Toolbox::new(window, cx));
            view = Some(ui.clone());
            Root::new(ui, window, cx)
        });
        let view = view.unwrap();
        for page in 0..5 {
            cx.update_window(handle.into(), |_, window, cx| {
                view.update(cx, |ui, cx| {
                    ui.page = page;
                    cx.notify();
                });
                window.render_frame(cx);
                for id in ["clear", "back", "copy"] {
                    let control = window.find(id);
                    let b = control.bounds();
                    assert!(
                        control.visible(),
                        "{id} hidden on page {page} at {width}x{height}"
                    );
                    assert!(
                        b.origin.x >= px(0.)
                            && b.origin.y >= px(0.)
                            && b.right() <= px(width)
                            && b.bottom() <= px(height),
                        "{id} outside viewport on page {page} at {width}x{height}: {b:?}"
                    );
                }
            })
            .unwrap();
        }
    }
}
