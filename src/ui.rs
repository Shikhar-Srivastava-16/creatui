use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, Focus, InputMode};

pub fn render(frame: &mut Frame, app: &App) {
    let outer = Block::bordered().title(" creatui ");
    let inner = outer.inner(frame.area());
    frame.render_widget(outer, frame.area());

    let [input_area, radio_area, status_area, help_area] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);

    render_input(frame, app, input_area);
    render_radios(frame, app, radio_area);
    render_status(frame, app, status_area);
    render_help(frame, help_area, app);
}

fn render_input(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let focused = app.focus == Focus::Input;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = if focused {
        " Name (editing) "
    } else {
        " Name "
    };
    let block = Block::bordered().title(title).border_style(border_style);

    // Show the input with a leading prompt marker.
    let display = format!("> {}", app.input);
    let paragraph = Paragraph::new(display)
        .style(Style::default().fg(Color::White))
        .block(block);

    frame.render_widget(paragraph, area);

    if focused {
        // Place the cursor after "> " plus the current character offset.
        let cursor_x = area.x + 1 + 2 + app.cursor as u16;
        let cursor_y = area.y + 1;
        // Clamp to the inner area to avoid placing the cursor outside the buffer.
        let max_x = area.x + area.width.saturating_sub(2);
        let clamped_x = cursor_x.min(max_x);
        frame.set_cursor_position(Position::new(clamped_x, cursor_y));
    }
}

fn render_radios(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let focused = app.focus == Focus::Radios;
    let border_style = if focused {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = if focused {
        " Choose an option (active) "
    } else {
        " Choose an option "
    };
    let block = Block::bordered().title(title).border_style(border_style);

    let lines: Vec<Line> = app
        .options
        .iter()
        .enumerate()
        .map(|(i, option)| {
            let is_selected = i == app.selected;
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
                Span::styled(format!("{marker} {option}"), style),
            ])
        })
        .collect();

    let paragraph = Paragraph::new(lines).block(block);
    frame.render_widget(paragraph, area);
}

fn render_status(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let selected = app.selected_option().unwrap_or("(none)");
    let status = Line::from(vec![
        Span::styled(" Value: ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("\"{}\"", app.input),
            Style::default().fg(Color::White),
        ),
        Span::styled("  |  Selected: ", Style::default().fg(Color::DarkGray)),
        Span::styled(selected.to_string(), Style::default().fg(Color::Green)),
    ]);
    frame.render_widget(Paragraph::new(status), area);
}

fn render_help(frame: &mut Frame, area: ratatui::layout::Rect, app: &App) {
    let (mode_str, col) = match app.get_mode() {
        InputMode::Command => (" COMMAND ", Color::Yellow),
        InputMode::Write => (" WRITE ", Color::Green),
    };

    let help = Line::from(vec![
        Span::raw("Mode: "),
        Span::styled(mode_str, Style::default().fg(Color::Black).bg(col)),
        Span::styled(" Tab", Style::default().fg(Color::Cyan)),
        Span::raw(": switch focus  "),
        Span::styled("↑/↓/j/k", Style::default().fg(Color::Cyan)),
        Span::raw(": choose  "),
        Span::styled("Enter/Space", Style::default().fg(Color::Cyan)),
        Span::raw(": select  "),
        Span::styled("q", Style::default().fg(Color::Cyan)),
        Span::raw(": quit (only in command mode)"),
    ]);
    frame.render_widget(
        Paragraph::new(help).style(Style::default().fg(Color::DarkGray)),
        area,
    );
}
