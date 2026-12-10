use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, Focus, InputMode};
use crate::cmd::Vis;

pub fn render(frame: &mut Frame, app: &App) {
    let outer = Block::bordered().title(" creatui - gh repo create ");
    let inner = outer.inner(frame.area());
    frame.render_widget(outer, frame.area());

    let [fields_area, visibility_area, status_area, help_area] = Layout::vertical([
        Constraint::Min(5),
        Constraint::Length(4),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);

    render_fields(frame, app, fields_area);
    render_visibility(frame, app, visibility_area);
    render_status(frame, app, status_area);
    render_help(frame, app, help_area);
}

fn render_fields(frame: &mut Frame, app: &App, area: Rect) {
    let focused = app.focus() == Focus::Fields;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = if focused {
        " Fields (active) "
    } else {
        " Fields "
    };
    let block = Block::bordered().title(title).border_style(border_style);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height == 0 || inner.width == 0 {
        return;
    }

    let total = app.fields().len();
    let visible_rows = inner.height as usize;
    let active = app.active_field();

    // Keep the active field visible by scrolling the window.
    let start = if total <= visible_rows {
        0
    } else if active < visible_rows {
        0
    } else {
        (active + 1).saturating_sub(visible_rows)
    };
    let end = (start + visible_rows).min(total);

    let lines: Vec<Line> = app.fields()[start..end]
        .iter()
        .enumerate()
        .map(|(offset, field)| {
            let index = start + offset;
            let is_active = index == active;
            let label = field.label();
            let required = if field.required() { "*" } else { " " };
            let value = if field.value().is_empty() {
                Span::styled(
                    field.placeholder().to_string(),
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::ITALIC),
                )
            } else {
                Span::styled(field.value().to_string(), Style::default().fg(Color::White))
            };

            let label_style = if is_active && focused {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else if is_active {
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };

            let marker = if is_active { "> " } else { "  " };
            let marker_style = if is_active {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            Line::from(vec![
                Span::styled(marker.to_string(), marker_style),
                Span::styled(format!("{required}{label}: "), label_style),
                value,
            ])
        })
        .collect();

    frame.render_widget(Paragraph::new(lines), inner);

    // Show cursor on the active field when editing.
    if focused && app.mode() == InputMode::Write {
        if let Some(field) = app.active_text_field() {
            let row = active.saturating_sub(start) as u16;
            if row < inner.height {
                // Prefix rendered before the value: "> " + "*" + label + ": "
                let prefix = format!(
                    "> {}{}: ",
                    if field.required() { "*" } else { " " },
                    field.label()
                );
                let prefix_width = prefix.chars().count() as u16;
                let cursor_x = inner.x + prefix_width + field.cursor() as u16;
                let cursor_y = inner.y + row;
                let max_x = inner.x + inner.width.saturating_sub(1);
                frame.set_cursor_position(Position::new(cursor_x.min(max_x), cursor_y));
            }
        }
    }
}

fn render_visibility(frame: &mut Frame, app: &App, area: Rect) {
    let focused = app.focus() == Focus::Visibility;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = if focused {
        " Visibility (active) "
    } else {
        " Visibility "
    };
    let block = Block::bordered().title(title).border_style(border_style);

    let options = [(Vis::Pub, "Public"), (Vis::Priv, "Private")];
    let lines: Vec<Line> = options
        .iter()
        .map(|(vis, label)| {
            let is_selected = app.visibility() == *vis;
            let marker = if is_selected { "(●)" } else { "( )" };
            let style = if is_selected && focused {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else if is_selected {
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD)
            } else if focused {
                Style::default().fg(Color::Gray)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            let prefix = if focused && is_selected { "> " } else { "  " };
            Line::from(vec![
                Span::styled(prefix.to_string(), style),
                Span::styled(format!("{marker} {label}"), style),
            ])
        })
        .collect();

    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn render_status(frame: &mut Frame, app: &App, area: Rect) {
    let active = app
        .active_text_field()
        .map(|f| f.label())
        .unwrap_or("(none)");
    let vis = match app.visibility() {
        Vis::Pub => "Public",
        Vis::Priv => "Private",
    };

    let status = Line::from(vec![
        Span::styled(" Active: ", Style::default().fg(Color::DarkGray)),
        Span::styled(active.to_string(), Style::default().fg(Color::White)),
        Span::styled("  |  Visibility: ", Style::default().fg(Color::DarkGray)),
        Span::styled(vis.to_string(), Style::default().fg(Color::Green)),
        Span::styled("  |  Fields: ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("{}", app.fields().len()),
            Style::default().fg(Color::White),
        ),
    ]);
    frame.render_widget(Paragraph::new(status), area);
}

fn render_help(frame: &mut Frame, app: &App, area: Rect) {
    let (mode_str, col) = match app.mode() {
        InputMode::Command => (" COMMAND ", Color::Yellow),
        InputMode::Write => (" WRITE ", Color::Green),
    };

    let help = Line::from(vec![
        Span::raw("Mode:"),
        Span::styled(mode_str, Style::default().fg(Color::Black).bg(col)),
        Span::styled(" i/Enter", Style::default().fg(Color::Cyan)),
        Span::raw(": edit  "),
        Span::styled("Esc", Style::default().fg(Color::Cyan)),
        Span::raw(": command  "),
        Span::styled("j/k", Style::default().fg(Color::Cyan)),
        Span::raw(": move  "),
        Span::styled("Tab", Style::default().fg(Color::Cyan)),
        Span::raw(": section  "),
        Span::styled("q", Style::default().fg(Color::Cyan)),
        Span::raw(": quit"),
    ]);
    frame.render_widget(
        Paragraph::new(help).style(Style::default().fg(Color::DarkGray)),
        area,
    );
}
