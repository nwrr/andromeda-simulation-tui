use ratatui::layout::{Constraint, Layout, Rect, Size};

pub struct Areas {
    pub viewport: Rect,
    pub list: Rect,
    pub info: Rect,
    pub status: Rect,
}

/// Satu sumber kebenaran layout — dipakai loop utama (untuk tahu dimensi piksel
/// sebelum render backend) dan ui::draw.
pub fn compute(size: Size) -> Areas {
    let root = Rect::new(0, 0, size.width, size.height);
    let [main, status] = Layout::vertical([Constraint::Min(3), Constraint::Length(1)]).areas(root);
    let sidebar_w = if size.width >= 70 { 38 } else { size.width / 3 };
    let [viewport, sidebar] =
        Layout::horizontal([Constraint::Min(20), Constraint::Length(sidebar_w)]).areas(main);
    let [list, info] =
        Layout::vertical([Constraint::Percentage(40), Constraint::Min(8)]).areas(sidebar);
    Areas {
        viewport,
        list,
        info,
        status,
    }
}

/// Dimensi grid piksel half-block untuk sebuah area (1 sel = 1×2 piksel).
pub fn pixel_dims(viewport: Rect) -> (u32, u32) {
    (viewport.width as u32, viewport.height as u32 * 2)
}
