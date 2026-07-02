mod app;
mod camera;
mod cli;
mod galaxy;
mod i18n;
mod poi;
mod render;
mod ui;

use std::io::Write;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event};

use app::App;
use cli::{Cli, DEFAULT_STARS_CPU, DEFAULT_STARS_GPU};
use render::SimBackend;
use ui::pixels::Starfield;

fn truecolor_supported() -> bool {
    std::env::var("COLORTERM")
        .map(|v| v.contains("truecolor") || v.contains("24bit"))
        .unwrap_or(false)
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Probe GPU dulu: jumlah bintang default bergantung backend.
    let probe = render::probe(cli.cpu);
    let n_stars = cli
        .stars
        .unwrap_or(if probe.is_gpu() {
            DEFAULT_STARS_GPU
        } else {
            DEFAULT_STARS_CPU
        })
        .clamp(1_000, 4_000_000);

    let mut model = galaxy::generate(cli.seed, n_stars);
    let pois = poi::catalog(&model);
    let stars = std::mem::take(&mut model.stars);
    let star_count = stars.len() as u32;
    let (mut backend, fallback_note) = render::create_backend(probe, stars);

    let mut app = App::new(
        &cli,
        model.anchors,
        star_count,
        backend.name(),
        fallback_note,
        truecolor_supported(),
    );

    if let Some(path) = cli.dump_frame.clone() {
        return dump_frame(backend.as_mut(), &mut app, &pois, &path);
    }

    // Panic hook SEBELUM init: panic backend tidak boleh merusak terminal.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        ratatui::restore();
        default_hook(info);
    }));

    let mut terminal = ratatui::init();
    let result = run(
        &mut terminal,
        &mut app,
        backend.as_mut(),
        &pois,
        cli.fps.clamp(5, 120),
    );
    ratatui::restore();
    result
}

fn run(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    backend: &mut dyn SimBackend,
    pois: &[poi::Poi],
    fps: u32,
) -> Result<()> {
    let budget = Duration::from_secs_f64(1.0 / fps as f64);
    let mut last = Instant::now();
    loop {
        while event::poll(Duration::ZERO)? {
            // event lain (termasuk resize) tak perlu ditangani: dimensi dicek tiap frame
            if let Event::Key(k) = event::read()? {
                app.handle_key(k, pois);
            }
        }
        if app.should_quit {
            return Ok(());
        }

        let now = Instant::now();
        let dt = (now - last).as_secs_f32().min(0.25);
        last = now;

        let areas = ui::layout::compute(terminal.size()?);
        let (pw, ph) = ui::layout::pixel_dims(areas.viewport);

        if pw >= 2 && ph >= 2 {
            let resized = app.update(dt, pw, ph, pois);
            if resized {
                backend.resize(pw, ph);
                app.backdrop = Starfield::generate(pw, ph, app.seed);
            }
            let uniforms = app.uniforms();
            let rgba = backend.render(&uniforms)?;
            terminal.draw(|f| ui::draw(f, app, rgba, pois))?;
        } else {
            terminal.draw(|f| f.render_widget(ratatui::widgets::Clear, f.area()))?;
        }

        let spent = last.elapsed();
        if spent < budget {
            // tidur sambil tetap responsif terhadap input
            let _ = event::poll(budget - spent)?;
        }
    }
}

/// Render satu frame deterministik 256×128 ke PPM — untuk uji paritas GPU/CPU.
fn dump_frame(
    backend: &mut dyn SimBackend,
    app: &mut App,
    pois: &[poi::Poi],
    path: &std::path::Path,
) -> Result<()> {
    let (w, h) = (256u32, 128u32);
    backend.resize(w, h);
    app.update(0.0, w, h, pois);
    let uniforms = app.uniforms();
    let rgba = backend.render(&uniforms)?;

    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    write!(file, "P6\n{w} {h}\n255\n")?;
    for px in rgba.chunks_exact(4) {
        file.write_all(&px[..3])?;
    }
    file.flush()?;
    println!("Frame ({}) -> {}", app.backend_label, path.display());
    Ok(())
}
