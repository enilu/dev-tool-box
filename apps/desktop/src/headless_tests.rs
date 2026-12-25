//! Uses GPUI's in-memory TestPlatform. No native OS windows, input or clipboard.
use super::{JsonViewMode, Page, Toolbox};
use gpui_kit::component::Root;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{px, size, AppContext, TestAppContext};

#[gpui_kit::test]
fn all_twelve_pages_render_and_core_actions_work(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let ui = cx.new(|cx| Toolbox::new(window, cx));
        view = Some(ui.clone());
        Root::new(ui, window, cx)
    });
    let view = view.unwrap();

    // 1. JSON Workbench: compress, copy, YAML, TOML, CodeGen (Java & Rust), XML, unescape
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("json-compact", cx);
        window.render_frame(cx);
        window.click("json-copy", cx);
    });
    view.read_with(cx, |ui, cx| {
        assert_eq!(ui.json.mode, JsonViewMode::Compact);
        assert!(ui.json.copied);
        assert!(!ui.json_out.read(cx).value().contains('\n'));
    });

    cx.update(|window, cx| {
        window.click("json-code", cx);
        window.render_frame(cx);
        window.click("code-rust", cx);
    });
    view.read_with(cx, |ui, cx| {
        assert_eq!(ui.json.mode, JsonViewMode::Code);
        assert!(ui.json_out.read(cx).value().contains("pub struct Root"));
    });

    cx.update(|window, cx| {
        window.click("json-yaml", cx);
        window.render_frame(cx);
    });
    view.read_with(cx, |ui, cx| {
        assert!(ui.json_out.read(cx).value().contains("Dev Toolbox"));
    });

    // TOML mode on default sample (which contains `"author": null`) must surface convert_error clearly.
    cx.update(|window, cx| {
        window.click("json-toml", cx);
        window.render_frame(cx);
    });
    view.read_with(cx, |ui, _| {
        assert!(ui.json.convert_error.is_some());
    });

    // 2. Encode, Regex, Diff classic operations
    for (page, expected) in [
        (Page::Encode, "SGVsbG8s"),
        (Page::Regex, "hello@example.com"),
        (Page::Diff, "-Hello, world!"),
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
            assert!(!ui.error, "{page:?}: {}", ui.status);
            let out = match page {
                Page::Encode => ui.encode_out.read(cx).value(),
                Page::Regex => ui.regex_out.read(cx).value(),
                Page::Diff => ui.diff_out.read(cx).value(),
                _ => unreachable!(),
            };
            assert!(out.contains(expected), "{page:?}: {out}");
        });
    }

    // 3. Pipeline, JWT, Generator, Timestamp, Cron, Convert
    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = Page::Pipeline;
            cx.notify();
        });
        window.render_frame(cx);
    });
    view.read_with(cx, |ui, _| {
        assert_eq!(ui.pipeline.run.steps.len(), 3);
        assert!(ui
            .pipeline
            .run
            .final_output
            .as_ref()
            .unwrap()
            .contains("Dev Toolbox"));
    });

    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = Page::Jwt;
            cx.notify();
        });
        window.render_frame(cx);
    });
    view.read_with(cx, |ui, _| {
        let info = ui.jwt.result.as_ref().unwrap();
        assert_eq!(info.alg, "HS256");
        assert!(!info.time_claims.is_empty());
    });

    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = Page::Generator;
            cx.notify();
        });
        window.render_frame(cx);
        window.click("gen-uuid7", cx);
        window.render_frame(cx);
        window.click("gen-c-10", cx);
    });
    view.read_with(cx, |ui, cx| {
        assert_eq!(ui.generator.output.read(cx).value().lines().count(), 10);
    });

    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = Page::Timestamp;
            cx.notify();
        });
        window.render_frame(cx);
        window.click("ts-fill-now", cx);
    });
    view.read_with(cx, |ui, cx| {
        assert!(ui.timestamp.output.read(cx).value().contains("Unix 秒"));
    });

    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = Page::Cron;
            cx.notify();
        });
        window.render_frame(cx);
        window.click("cron-work", cx);
    });
    view.read_with(cx, |ui, _| {
        assert_eq!(ui.cron.result.as_ref().unwrap().next_runs.len(), 10);
    });

    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = Page::Convert;
            cx.notify();
        });
        window.render_frame(cx);
    });
    view.read_with(cx, |ui, _| {
        assert_eq!(ui.convert.radix_result.as_ref().unwrap().hex_upper, "7EA");
        assert_eq!(
            ui.convert.color_result.as_ref().unwrap().rgb,
            "rgb(40, 116, 90)"
        );
    });
}

#[gpui_kit::test]
fn qr_and_image_tool_async_file_pickers_work_headless(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    let mut view = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let ui = cx.new(|cx| Toolbox::new(window, cx));
        view = Some(ui.clone());
        Root::new(ui, window, cx)
    });
    let view = view.unwrap();

    let temp_dir =
        std::env::temp_dir().join(format!("dev-toolbox-media-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&temp_dir);
    let sample_png = temp_dir.join("sample.png");
    let qr_out = temp_dir.join("qr-out.png");
    let img_out = temp_dir.join("img-out.jpg");
    std::fs::write(
        &sample_png,
        include_bytes!("../resources/dev-toolbox-icon.png"),
    )
    .unwrap();

    // QR Code pick logo + save PNG
    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = Page::QrCode;
            cx.notify();
        });
        window.render_frame(cx);
        window.click("qr-pick-logo", cx);
    });
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response({
        let p = sample_png.clone();
        move |_| Some(vec![p.clone()])
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("qr-save", cx);
    });
    assert!(cx.did_prompt_for_new_path());
    cx.simulate_new_path_selection({
        let p = qr_out.clone();
        move |_| Some(p.clone())
    });
    cx.run_until_parked();
    assert!(std::fs::read(&qr_out)
        .unwrap()
        .starts_with(&[0x89, b'P', b'N', b'G']));

    // Image tool pick image + convert to JPG + resize to 512 + save
    cx.update(|window, cx| {
        view.update(cx, |ui, cx| {
            ui.page = Page::ImageTool;
            cx.notify();
        });
        window.render_frame(cx);
        window.click("img-pick", cx);
    });
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response({
        let p = sample_png.clone();
        move |_| Some(vec![p.clone()])
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("img-fmt-jpg", cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("img-w-512", cx);
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("img-save", cx);
    });
    assert!(cx.did_prompt_for_new_path());
    cx.simulate_new_path_selection({
        let p = img_out.clone();
        move |_| Some(p.clone())
    });
    cx.run_until_parked();
    assert!(std::fs::read(&img_out).unwrap().starts_with(&[0xFF, 0xD8]));

    let _ = std::fs::remove_dir_all(&temp_dir);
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
        for page in Page::ALL {
            cx.update_window(handle.into(), |_, window, cx| {
                view.update(cx, |ui, cx| {
                    ui.page = page;
                    cx.notify();
                });
                window.render_frame(cx);
                let ids: Vec<&str> = match page {
                    Page::Json => vec!["clear", "copy", "json-compact", "json-copy", "json-code"],
                    Page::Pipeline => vec!["clear", "copy", "pipe-preset-url-b64-json"],
                    Page::Diff => vec!["clear", "copy"],
                    Page::Encode => vec!["clear", "copy", "encode-file-hash"],
                    Page::Jwt => vec!["clear", "copy"],
                    Page::Generator => vec!["gen-run", "copy", "gen-uuid4"],
                    Page::Timestamp => vec!["clear", "copy", "ts-refresh"],
                    Page::Regex => vec!["clear", "copy"],
                    Page::Cron => vec!["copy", "cron-5m"],
                    Page::Convert => vec!["rad-10", "copy-hex-col"],
                    Page::QrCode => vec!["clear", "qr-pick-logo", "qr-save"],
                    Page::ImageTool => vec!["clear", "img-pick", "img-save"],
                };
                for id in ids {
                    let control = window.find(id);
                    let b = control.bounds();
                    assert!(
                        control.visible(),
                        "{id} hidden on {page:?} at {width}x{height}"
                    );
                    assert!(
                        b.origin.x >= px(0.)
                            && b.origin.y >= px(0.)
                            && b.right() <= px(width)
                            && b.bottom() <= px(height),
                        "{id} outside viewport on {page:?} at {width}x{height}: {b:?}"
                    );
                }
            })
            .unwrap();
        }
    }
}
