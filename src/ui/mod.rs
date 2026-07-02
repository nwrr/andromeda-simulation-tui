pub mod layout;
pub mod panels;
pub mod pixels;

use glam::Vec2;
use ratatui::Frame;

use crate::app::App;
use crate::poi::Poi;
use pixels::{Marker, PixelWidget};

pub fn draw(f: &mut Frame, app: &App, rgba: &[u8], pois: &[Poi]) {
    let areas = layout::compute(f.area().as_size());
    let (pw, ph) = layout::pixel_dims(areas.viewport);
    let screen = Vec2::new(pw as f32, ph as f32);

    // Marker: POI terpilih (redup) + POI yang diikuti kamera (terang).
    let mut markers = Vec::new();
    let mut add_marker = |idx: usize, emphasized: bool| {
        let Some(p) = pois.get(idx) else { return };
        let Some(glyph) = p.marker else { return };
        let pos = app
            .camera
            .project(p.world_pos(app.sim_time as f32, &app.anchors), screen);
        if pos.x >= 0.0 && pos.y >= 0.0 && pos.x < screen.x && pos.y < screen.y {
            markers.push(Marker {
                px: pos.x,
                py: pos.y,
                glyph,
                label: if emphasized {
                    p.name.to_string()
                } else {
                    String::new()
                },
                emphasized,
            });
        }
    };
    let focused = app.focused_poi();
    if let Some(i) = focused {
        add_marker(i, true);
    }
    if focused != Some(app.selected) {
        add_marker(app.selected, false);
    }

    f.render_widget(
        PixelWidget {
            rgba,
            w: pw,
            h: ph,
            backdrop: &app.backdrop,
            markers: &markers,
        },
        areas.viewport,
    );
    panels::draw_list(f, areas.list, app, pois);
    panels::draw_info(f, areas.info, app, pois);
    panels::draw_status(f, areas.status, app, pois);
    if app.help {
        panels::draw_help(f, app);
    }
}
