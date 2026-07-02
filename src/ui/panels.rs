use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, List, ListItem, ListState, Padding, Paragraph, Wrap};

use crate::app::{App, UiFocus};
use crate::i18n::t;
use crate::poi::{Poi, kind_name};

const ACCENT: Color = Color::Rgb(120, 170, 255);
const DIM: Color = Color::Rgb(110, 110, 125);

fn pane_block(title: &str, focused: bool) -> Block<'_> {
    let border_style = if focused {
        Style::default().fg(ACCENT)
    } else {
        Style::default().fg(Color::Rgb(70, 70, 85))
    };
    Block::bordered()
        .title(Span::styled(
            format!(" {title} "),
            border_style.add_modifier(Modifier::BOLD),
        ))
        .border_style(border_style)
}

pub fn draw_list(f: &mut Frame, area: Rect, app: &App, pois: &[Poi]) {
    let focused_idx = app.focused_poi();
    let items: Vec<ListItem> = pois
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let follow = if focused_idx == Some(i) { "◉ " } else { "  " };
            ListItem::new(Line::from(vec![
                Span::styled(follow, Style::default().fg(Color::Yellow)),
                Span::raw(p.name.get(app.lang)),
                Span::styled(
                    format!("  {}", kind_name(p.kind).get(app.lang)),
                    Style::default().fg(DIM),
                ),
            ]))
        })
        .collect();
    let list = List::new(items)
        .block(pane_block(
            t::OBJECTS.get(app.lang),
            app.ui_focus == UiFocus::Sidebar,
        ))
        .highlight_style(
            Style::default()
                .bg(Color::Rgb(40, 55, 90))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");
    let mut state = ListState::default();
    state.select(Some(app.selected.min(pois.len().saturating_sub(1))));
    f.render_stateful_widget(list, area, &mut state);
}

pub fn draw_info(f: &mut Frame, area: Rect, app: &App, pois: &[Poi]) {
    let idx = app
        .focused_poi()
        .unwrap_or(app.selected)
        .min(pois.len().saturating_sub(1));
    let Some(p) = pois.get(idx) else { return };
    let lang = app.lang;

    let label = |l: crate::i18n::LStr, v: String| {
        Line::from(vec![
            Span::styled(format!("{:<10}", l.get(lang)), Style::default().fg(DIM)),
            Span::raw(v),
        ])
    };

    let mut lines = vec![
        Line::from(Span::styled(
            p.name.get(lang),
            Style::default()
                .add_modifier(Modifier::BOLD)
                .fg(Color::White),
        )),
        Line::from(Span::styled(
            kind_name(p.kind).get(lang),
            Style::default().fg(ACCENT),
        )),
        Line::raw(""),
        label(t::F_MASS, p.facts.mass.to_string()),
        label(t::F_DISTANCE, p.facts.distance.get(lang).to_string()),
        label(t::F_DISCOVERY, p.facts.discovery.get(lang).to_string()),
        Line::raw(""),
    ];
    lines.push(Line::from(Span::styled(
        p.facts.description.get(lang),
        Style::default().fg(Color::Rgb(200, 200, 210)),
    )));
    if !p.subs.is_empty() {
        let names: Vec<&str> = p.subs.iter().map(|s| s.name.get(lang)).collect();
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled(
                format!("{}: ", t::F_SUBS.get(lang)),
                Style::default().fg(ACCENT),
            ),
            Span::styled(names.join(" · "), Style::default().fg(DIM)),
        ]));
    }

    let para = Paragraph::new(lines)
        .wrap(Wrap { trim: true })
        .block(pane_block(t::INFO.get(lang), false).padding(Padding::horizontal(1)));
    f.render_widget(para, area);
}

pub fn draw_status(f: &mut Frame, area: Rect, app: &App, pois: &[Poi]) {
    let lang = app.lang;
    let state = if app.paused {
        t::PAUSED.get(lang)
    } else {
        t::RUNNING.get(lang)
    };
    let state_color = if app.paused {
        Color::Yellow
    } else {
        Color::Green
    };

    let mut spans = vec![
        Span::styled(
            format!(" {state} "),
            Style::default().fg(Color::Black).bg(state_color),
        ),
        Span::styled(
            format!(" {} ", app.galaxy().spec.name.get(lang)),
            Style::default().fg(Color::Black).bg(ACCENT),
        ),
        Span::raw(format!(" t={:>7.0} Myr  ×{:<4}", app.sim_time, app.speed)),
        Span::styled(
            format!(" {} ", app.backend_label),
            Style::default().fg(ACCENT),
        ),
        Span::raw(format!(" {:>4.0} FPS ", app.fps_ema)),
        Span::styled(
            format!(" {} ", lang.code()),
            Style::default()
                .fg(Color::Black)
                .bg(Color::Rgb(150, 150, 165)),
        ),
    ];
    if let Some(p) = app.focused_poi().and_then(|i| pois.get(i)) {
        spans.push(Span::styled(
            format!("  ◉ {} {}", t::FOLLOWING.get(lang), p.name.get(lang)),
            Style::default().fg(Color::Yellow),
        ));
    }
    if !app.truecolor {
        spans.push(Span::styled(
            format!("  {}", t::NO_TRUECOLOR.get(lang)),
            Style::default().fg(Color::Yellow),
        ));
    }
    if let Some(note) = &app.fallback_note {
        spans.push(Span::styled(
            format!("  [{note}]"),
            Style::default().fg(DIM),
        ));
    }
    spans.push(Span::styled(
        format!("  {}", t::HINTS.get(lang)),
        Style::default().fg(DIM),
    ));
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

pub fn draw_help(f: &mut Frame, app: &App) {
    let lang = app.lang;
    let width = 62u16.min(f.area().width.saturating_sub(2));
    let height = (t::HELP_LINES.len() as u16 + 4).min(f.area().height.saturating_sub(2));
    let area = Rect::new(
        (f.area().width.saturating_sub(width)) / 2,
        (f.area().height.saturating_sub(height)) / 2,
        width,
        height,
    );
    let mut lines = Vec::new();
    for (key, desc) in t::HELP_LINES {
        lines.push(Line::from(vec![
            Span::styled(
                format!("  {:<12}", key.get(lang)),
                Style::default().fg(Color::Yellow),
            ),
            Span::raw(desc.get(lang)),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::from(Span::styled(
        format!(
            "  {} — {} ★",
            app.galaxy().spec.name.get(lang),
            app.galaxy().stars.len()
        ),
        Style::default().fg(DIM).add_modifier(Modifier::ITALIC),
    )));
    f.render_widget(Clear, area);
    let para = Paragraph::new(lines)
        .block(pane_block(t::HELP_TITLE.get(lang), true).padding(Padding::vertical(1)));
    f.render_widget(para, area);
}
