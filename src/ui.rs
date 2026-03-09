use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, Paragraph},
};

use crate::app::{App, Screen};
use crate::qr;

const ACCENT: Color = Color::Cyan;
const GREEN: Color = Color::Green;
const DIM: Color = Color::DarkGray;
const QUIET_ZONE: usize = 2;

pub fn draw(frame: &mut Frame, app: &App) {
    match app.screen {
        Screen::Input => draw_input(frame, app),
        Screen::Preview => draw_preview(frame, app),
        Screen::Export => {
            draw_preview(frame, app);
            draw_export_popup(frame, app);
        }
    }
}

fn draw_input(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let outer = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(title_spans(" CLI QR Generator [IMC] "))
        .border_style(Style::default().fg(DIM));
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let chunks = Layout::vertical([
        Constraint::Percentage(35),
        Constraint::Length(5),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(inner);

    let prompt = Paragraph::new(Line::from(vec![Span::styled(
        "Enter text or URL to generate a QR code",
        Style::default()
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )]))
    .alignment(ratatui::layout::Alignment::Center);
    frame.render_widget(prompt, chunks[0]);

    let input_width = 60.min(chunks[1].width.saturating_sub(2));
    let input_area = centered_fixed_rect(chunks[1], input_width, 3);

    let input_block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(ACCENT))
        .title(Span::styled(" Input ", Style::default().fg(ACCENT)));

    let scroll = compute_scroll(app.cursor_pos, (input_area.width - 2) as usize);
    let visible: String = app.input.chars().skip(scroll).collect();

    let input_paragraph =
        Paragraph::new(Span::styled(visible, Style::default().fg(Color::White))).block(input_block);
    frame.render_widget(input_paragraph, input_area);

    let cursor_x = input_area.x + 1 + (app.cursor_pos - scroll) as u16;
    let cursor_y = input_area.y + 1;
    frame.set_cursor_position((cursor_x, cursor_y));

    if let Some((msg, is_err)) = &app.message {
        let style = if *is_err {
            Style::default().fg(Color::Red)
        } else {
            Style::default().fg(Color::Green)
        };
        let msg_line = Paragraph::new(Line::from(Span::styled(msg.as_str(), style)))
            .alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(msg_line, chunks[2]);
    }

    let help = help_line_input();
    let help_p = Paragraph::new(help).alignment(ratatui::layout::Alignment::Center);
    frame.render_widget(help_p, chunks[3]);
}

fn draw_preview(frame: &mut Frame, app: &App) {
    let area = frame.area();

    let outer = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(title_spans(" CLI QR Generator [IMC] "))
        .border_style(Style::default().fg(DIM));
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let main_chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(1),
    ])
    .split(inner);

    draw_preview_input(frame, app, main_chunks[0]);

    let content = Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(main_chunks[1]);

    draw_qr_preview(frame, app, content[0]);
    draw_settings_panel(frame, app, content[1]);

    if let Some((msg, is_err)) = &app.message {
        let style = if *is_err {
            Style::default().fg(Color::Red)
        } else {
            Style::default().fg(Color::Green)
        };
        let msg_p = Paragraph::new(Line::from(Span::styled(msg.as_str(), style)))
            .alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(msg_p, main_chunks[2]);
    } else {
        let help = help_line_preview(app.input_focused);
        let help_p = Paragraph::new(help).alignment(ratatui::layout::Alignment::Center);
        frame.render_widget(help_p, main_chunks[2]);
    }
}

fn draw_preview_input(frame: &mut Frame, app: &App, area: Rect) {
    let border_style = if app.input_focused {
        Style::default().fg(ACCENT)
    } else {
        Style::default().fg(DIM)
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(Span::styled(" Input ", border_style))
        .border_style(border_style);
    let input_inner = block.inner(area);
    frame.render_widget(block, area);

    let scroll = compute_scroll(app.cursor_pos, input_inner.width as usize);
    let visible: String = app.input.chars().skip(scroll).collect();

    let text_style = if app.input_focused {
        Style::default().fg(Color::White)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let content = if app.input.is_empty() && !app.input_focused {
        Span::styled("Tab to edit input text", Style::default().fg(DIM))
    } else {
        Span::styled(visible, text_style)
    };

    frame.render_widget(Paragraph::new(content), input_inner);

    if app.input_focused {
        let cursor_x = input_inner.x + (app.cursor_pos - scroll) as u16;
        frame.set_cursor_position((cursor_x, input_inner.y));
    }
}

fn draw_qr_preview(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(Span::styled(
            " Preview ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(DIM));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(ref matrix) = app.qr_matrix else {
        return;
    };

    let bg = Color::Rgb(app.bg[0], app.bg[1], app.bg[2]);
    let fg_data = Color::Rgb(app.fg_data[0], app.fg_data[1], app.fg_data[2]);
    let fg_finder = Color::Rgb(app.fg_finder[0], app.fg_finder[1], app.fg_finder[2]);

    let lines = qr_to_lines(matrix, fg_data, fg_finder, bg);
    let qr_w = (matrix.len() + QUIET_ZONE * 2) as u16;
    let qr_h = lines.len() as u16;

    let qr_rect = centered_fixed_rect(inner, qr_w, qr_h);
    let paragraph = Paragraph::new(lines);
    frame.render_widget(paragraph, qr_rect);
}

fn draw_settings_panel(frame: &mut Frame, app: &App, area: Rect) {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(Span::styled(
            " Settings ",
            Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(DIM));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::vertical([
        Constraint::Length(1), // Style
        Constraint::Length(1), // EC Level
        Constraint::Length(1), // spacer
        Constraint::Length(1), // FG Data
        Constraint::Length(1), // FG Finder
        Constraint::Length(1), // BG
        Constraint::Length(1), // Transparent
        Constraint::Length(1), // spacer
        Constraint::Length(1), // Format
        Constraint::Min(0),
    ])
    .split(inner);

    render_selector_row_hint(
        frame,
        rows[0],
        "Style",
        app.style.name(),
        app.active_setting == 0,
        "visible in export only",
    );
    render_selector_row(
        frame,
        rows[1],
        "EC Level",
        app.ec_level.name(),
        app.active_setting == 1,
    );

    render_color_row(
        frame,
        rows[3],
        "Data FG",
        app.fg_data,
        app.active_setting == 2,
        app.editing_color && app.active_setting == 2,
        &app.color_edit_buf,
    );
    render_color_row(
        frame,
        rows[4],
        "Finder FG",
        app.fg_finder,
        app.active_setting == 3,
        app.editing_color && app.active_setting == 3,
        &app.color_edit_buf,
    );
    render_color_row(
        frame,
        rows[5],
        "Background",
        app.bg,
        app.active_setting == 4,
        app.editing_color && app.active_setting == 4,
        &app.color_edit_buf,
    );

    render_toggle_row(
        frame,
        rows[6],
        "Transparent",
        app.bg_transparent,
        app.active_setting == 5,
    );
    render_selector_row(
        frame,
        rows[8],
        "Format",
        app.format.name(),
        app.active_setting == 6,
    );
}

fn render_selector_row_hint(
    frame: &mut Frame,
    area: Rect,
    label: &str,
    value: &str,
    active: bool,
    hint: &str,
) {
    let style = if active {
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let arrow_style = if active {
        Style::default().fg(ACCENT)
    } else {
        Style::default().fg(DIM)
    };

    let line = Line::from(vec![
        Span::styled(format!(" {label:<12}"), style),
        Span::styled("◄ ", arrow_style),
        Span::styled(format!("{value:<10}"), style),
        Span::styled("► ", arrow_style),
        Span::styled(
            hint,
            Style::default().fg(DIM).add_modifier(Modifier::ITALIC),
        ),
    ]);
    frame.render_widget(Paragraph::new(line), area);
}

fn render_selector_row(frame: &mut Frame, area: Rect, label: &str, value: &str, active: bool) {
    let style = if active {
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let arrow_style = if active {
        Style::default().fg(ACCENT)
    } else {
        Style::default().fg(DIM)
    };

    let line = Line::from(vec![
        Span::styled(format!(" {label:<12}"), style),
        Span::styled("◄ ", arrow_style),
        Span::styled(format!("{value:<10}"), style),
        Span::styled("►", arrow_style),
    ]);
    frame.render_widget(Paragraph::new(line), area);
}

fn render_color_row(
    frame: &mut Frame,
    area: Rect,
    label: &str,
    color: [u8; 3],
    active: bool,
    editing: bool,
    edit_buf: &str,
) {
    let style = if active {
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let swatch_style = Style::default().fg(Color::Rgb(color[0], color[1], color[2]));

    let hex = if editing {
        let padded: String = format!("{edit_buf:_<6}");
        format!("#{padded}")
    } else {
        format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2])
    };

    let mut spans = vec![
        Span::styled(format!(" {label:<12}"), style),
        Span::styled("██ ", swatch_style),
        Span::styled(hex, style),
    ];

    if editing {
        spans.push(Span::styled(" ⏎", Style::default().fg(DIM)));
    }

    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn render_toggle_row(frame: &mut Frame, area: Rect, label: &str, value: bool, active: bool) {
    let style = if active {
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };
    let swatch_style = if value {
        Style::default().fg(GREEN)
    } else {
        Style::default().fg(DIM)
    };

    let state_label = if value { "On " } else { "Off" };
    let line = Line::from(vec![
        Span::styled(format!(" {label:<12}"), style),
        Span::styled("██ ", swatch_style),
        Span::styled(state_label, style),
    ]);
    frame.render_widget(Paragraph::new(line), area);
}

fn draw_export_popup(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let popup = centered_fixed_rect(area, 50, 8);

    frame.render_widget(Clear, popup);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(Span::styled(
            " Export ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ))
        .border_style(Style::default().fg(Color::Yellow));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);

    let rows = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(inner);

    let format_info = format!("Format: {}", app.format.name());
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!(" {format_info}"),
            Style::default().fg(DIM),
        )),
        rows[0],
    );

    frame.render_widget(
        Paragraph::new(Span::styled(" Save as:", Style::default().fg(Color::White))),
        rows[1],
    );

    let input_area = Rect {
        x: rows[2].x + 1,
        y: rows[2].y,
        width: rows[2].width.saturating_sub(2),
        height: 1,
    };

    let path_display = if app.export_path.is_empty() {
        Span::styled("(type filename)", Style::default().fg(DIM))
    } else {
        Span::styled(app.export_path.as_str(), Style::default().fg(Color::White))
    };
    frame.render_widget(Paragraph::new(path_display), input_area);

    let cursor_x = input_area.x + app.export_path.len() as u16;
    frame.set_cursor_position((cursor_x, input_area.y));

    if let Some((msg, is_err)) = &app.message {
        let style = if *is_err {
            Style::default().fg(Color::Red)
        } else {
            Style::default().fg(Color::Green)
        };
        frame.render_widget(Paragraph::new(Span::styled(msg.as_str(), style)), rows[3]);
    }

    let help = help_line_export();
    let help_p = Paragraph::new(help).alignment(ratatui::layout::Alignment::Center);
    frame.render_widget(help_p, rows[4]);
}

fn qr_to_lines(
    matrix: &[Vec<bool>],
    fg_data: Color,
    fg_finder: Color,
    bg: Color,
) -> Vec<Line<'static>> {
    let size = matrix.len();
    let total = size + QUIET_ZONE * 2;
    let mut lines = Vec::new();

    for y_pair in (0..total).step_by(2) {
        let mut spans = Vec::new();
        for x in 0..total {
            let mx = x.wrapping_sub(QUIET_ZONE);
            let my_top = y_pair.wrapping_sub(QUIET_ZONE);
            let my_bot = (y_pair + 1).wrapping_sub(QUIET_ZONE);

            let top_dark = mx < size && my_top < size && matrix[my_top][mx];
            let bot_dark = mx < size && my_bot < size && matrix[my_bot][mx];

            let top_fg = if top_dark {
                module_color(mx, my_top, size, fg_data, fg_finder)
            } else {
                bg
            };
            let bot_fg = if bot_dark {
                module_color(mx, my_bot, size, fg_data, fg_finder)
            } else {
                bg
            };

            let (ch, cell_style) = match (top_dark, bot_dark) {
                (false, false) => (' ', Style::default().bg(bg)),
                (true, true) => ('▀', Style::default().fg(top_fg).bg(bot_fg)),
                (true, false) => ('▀', Style::default().fg(top_fg).bg(bg)),
                (false, true) => ('▄', Style::default().fg(bot_fg).bg(bg)),
            };

            spans.push(Span::styled(String::from(ch), cell_style));
        }
        lines.push(Line::from(spans));
    }

    lines
}

fn module_color(x: usize, y: usize, size: usize, fg_data: Color, fg_finder: Color) -> Color {
    if qr::is_finder_region(x, y, size) {
        fg_finder
    } else {
        fg_data
    }
}

fn title_spans(title: &str) -> Span<'_> {
    Span::styled(
        title,
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
    )
}

fn help_line_input() -> Line<'static> {
    Line::from(vec![
        key_span("Enter"),
        desc_span(" Generate  "),
        key_span("Esc"),
        desc_span(" Quit"),
    ])
}

fn help_line_preview(input_focused: bool) -> Line<'static> {
    if input_focused {
        Line::from(vec![
            key_span("Tab"),
            desc_span(" Settings  "),
            key_span("Enter"),
            desc_span(" Confirm  "),
            key_span("Esc"),
            desc_span(" Quit"),
        ])
    } else {
        Line::from(vec![
            key_span("↑↓"),
            desc_span(" Navigate  "),
            key_span("←→"),
            desc_span(" Change  "),
            key_span("Tab"),
            desc_span(" Input  "),
            key_span("e"),
            desc_span(" Export  "),
            key_span("q"),
            desc_span(" Quit"),
        ])
    }
}

fn help_line_export() -> Line<'static> {
    Line::from(vec![
        key_span("Enter"),
        desc_span(" Save  "),
        key_span("Esc"),
        desc_span(" Cancel"),
    ])
}

fn key_span(text: &'static str) -> Span<'static> {
    Span::styled(
        text,
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD),
    )
}

fn desc_span(text: &'static str) -> Span<'static> {
    Span::styled(text, Style::default().fg(DIM))
}

fn centered_fixed_rect(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    Rect {
        x: area.x + area.width.saturating_sub(w) / 2,
        y: area.y + area.height.saturating_sub(h) / 2,
        width: w,
        height: h,
    }
}

fn compute_scroll(cursor: usize, visible_width: usize) -> usize {
    if cursor >= visible_width {
        cursor - visible_width + 1
    } else {
        0
    }
}
