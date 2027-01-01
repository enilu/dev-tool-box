use gpui_kit::{point, px, size, Bounds, Pixels, Size};

/// Size in logical pixels, after Windows DPI scaling and taskbar exclusion.
pub(crate) fn initial_window_layout(work_area: Bounds<Pixels>) -> (Bounds<Pixels>, Size<Pixels>) {
    // Leave space for native frame decorations and room to move the window.
    let available = size(work_area.size.width * 0.9, work_area.size.height * 0.88);
    let initial_size = size(px(1120.), px(720.)).min(&available);
    // A fixed minimum larger than the work area can undo initial size clamping.
    let minimum_size = size(px(960.), px(540.)).min(&initial_size);
    let origin = point(
        work_area.origin.x + (work_area.size.width - initial_size.width) / 2.,
        work_area.origin.y + (work_area.size.height - initial_size.height) / 2.,
    );
    (Bounds::new(origin, initial_size), minimum_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn startup_bounds_fit_work_area_including_scaled_and_offset_displays() {
        for (x, y, width, height) in [
            (0., 0., 1920., 1040.),
            (0., 0., 1280., 680.), // 1080p display at 150% with taskbar.
            (0., 0., 1092., 574.), // Smaller laptop at 125%.
            (-1280., 40., 1280., 680.),
            (1920., -900., 1440., 860.),
            (0., 0., 800., 560.),
        ] {
            let work = Bounds::new(point(px(x), px(y)), size(px(width), px(height)));
            let (window, minimum) = initial_window_layout(work);
            assert!(window.origin.x > work.origin.x);
            assert!(window.origin.y > work.origin.y);
            assert!(window.right() < work.right());
            assert!(window.bottom() < work.bottom());
            assert!(minimum.width <= window.size.width && minimum.height <= window.size.height);
            assert_eq!(window.center(), work.center());
        }
        let (window, _) = initial_window_layout(Bounds::new(
            point(px(0.), px(0.)),
            size(px(1920.), px(1040.)),
        ));
        assert_eq!(window.size, size(px(1120.), px(720.)));
    }
}
