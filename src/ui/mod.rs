pub mod layout;
pub mod panels;
pub mod pixels;

use glam::Vec2;
use ratatui::Frame;
use ratatui::style::Color;

use crate::app::{App, FocusState};
use pixels::{Marker, PixelWidget};

pub fn draw(f: &mut Frame, app: &App, rgba: &[u8]) {
    let areas = layout::compute(f.area().as_size());
    let (pw, ph) = layout::pixel_dims(areas.viewport);
    let screen = Vec2::new(pw as f32, ph as f32);
    let g = app.galaxy();
    let pois = &g.pois;
    let t = app.sim_time as f32;
    let p_omega = g.spec.phys.pattern_omega;
    let on_screen =
        |pos: Vec2| pos.x >= 0.0 && pos.y >= 0.0 && pos.x < screen.x && pos.y < screen.y;

    // Marker: POI terpilih (redup) + POI yang diikuti kamera (terang).
    let mut markers = Vec::new();
    let mut add_marker = |idx: usize, emphasized: bool| {
        let Some(p) = pois.get(idx) else { return };
        let Some(glyph) = p.marker else { return };
        let pos = app
            .camera
            .project(p.world_pos(t, p_omega, &g.anchors), screen);
        if on_screen(pos) {
            markers.push(Marker {
                px: pos.x,
                py: pos.y,
                glyph,
                label: if emphasized {
                    p.name.get(app.lang).to_string()
                } else {
                    String::new()
                },
                color: if emphasized {
                    Color::Rgb(255, 235, 130)
                } else {
                    Color::Rgb(160, 170, 190)
                },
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

    // Sub-objek: tampil setelah kamera sampai (Following), mengorbit parent-nya.
    if let FocusState::Following { poi } = app.focus
        && let Some(p) = pois.get(poi)
    {
        let parent = p.world_pos(t, p_omega, &g.anchors);
        for s in &p.subs {
            let pos = app
                .camera
                .project(s.world_pos(parent, t, p_omega, &g.anchors), screen);
            if on_screen(pos) {
                markers.push(Marker {
                    px: pos.x,
                    py: pos.y,
                    glyph: s.glyph,
                    label: s.name.get(app.lang).to_string(),
                    color: Color::Rgb(s.color[0], s.color[1], s.color[2]),
                });
            }
        }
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
