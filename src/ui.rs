use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use crate::{
    app::App,
    model::{
        BUILD_TOOLS, CONFIGURATION_FORMATS, Field, JAVA_VERSIONS, LANGUAGES, METADATA_FIELDS,
        PACKAGINGS, Step,
    },
};

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let page = centered_rect(86, 88, area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(10),
            Constraint::Length(2),
            Constraint::Length(2),
        ])
        .split(inner_rect(page, 4, 2));

    if app.confirming {
        draw_confirm(frame, app, layout[0]);
    } else {
        draw_step(frame, app, layout[0]);
    }
    draw_status(frame, app, layout[1]);
    draw_footer(frame, app, layout[2]);
}

fn draw_step(frame: &mut Frame, app: &App, area: Rect) {
    match app.step {
        Step::Language => draw_option_list(frame, app, area, "Language", language_options(), app.language),
        Step::Build => draw_option_list(frame, app, area, "Build tool", build_options(), app.build),
        Step::Java => draw_option_list(frame, app, area, "Java", java_options(), app.java),
        Step::Packaging => draw_option_list(frame, app, area, "Packaging", packaging_options(), app.packaging),
        Step::Metadata => draw_field_list(frame, app, area, METADATA_FIELDS),
        Step::Dependencies => draw_dependencies(frame, app, area),
    }
}

fn draw_field_list(frame: &mut Frame, app: &App, area: Rect, fields: &[Field]) {
    let mut lines = vec![badge_line(section_title(app)), Line::from("")];

    for (index, field) in fields.iter().enumerate() {
        let selected = app.cursor == index;
        let editing = app.editing == Some(*field);
        let value = if editing {
            format!("{}█", app.input)
        } else if selectable_field(*field) {
            format!("< {} >", app.field_value(*field))
        } else {
            app.field_value(*field)
        };
        lines.push(field_line(selected, editing, field.label(), value));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .style(Style::default())
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn draw_option_list(
    frame: &mut Frame,
    app: &App,
    area: Rect,
    title: &'static str,
    options: Vec<String>,
    active_index: usize,
) {
    let mut lines = vec![badge_line(title), Line::from("")];

    for (index, option) in options.into_iter().enumerate() {
        let selected = app.cursor == index;
        let active = active_index == index;
        lines.push(option_line(selected, active, option));
    }

    frame.render_widget(
        Paragraph::new(lines)
            .style(Style::default())
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn draw_dependencies(frame: &mut Frame, app: &App, area: Rect) {
    let filtered = app.filtered_dependency_indices();
    let mut lines = vec![badge_line("Dependencies"), Line::from("")];

    if app.filter_active || !app.dependency_filter.is_empty() {
        lines.push(Line::from(vec![
            Span::raw("   "),
            Span::styled("> ", active_style()),
            Span::styled(app.dependency_filter.as_str(), Style::default().fg(Color::Yellow)),
        ]));
        lines.push(Line::from(""));
    }

    if filtered.is_empty() {
        lines.push(Line::from(Span::styled(
            "empty",
            Style::default().fg(muted()),
        )));
    } else {
        for (visible_index, dependency_index) in filtered.iter().enumerate() {
            let dependency = &app.dependencies[*dependency_index];
            let checked = if app.selected_dependencies[*dependency_index] {
                "[x]"
            } else {
                "[ ]"
            };
            let selected = visible_index == app.dependency_cursor && !app.filter_active;

            lines.push(Line::from(vec![
                selector_span(selected),
                Span::styled(checked, checkbox_style(app.selected_dependencies[*dependency_index])),
                Span::raw(" "),
                Span::styled(dependency.label.clone(), item_style(selected)),
                Span::styled(format!("  {}", dependency.id), Style::default().fg(muted())),
            ]));
        }
    }

    frame.render_widget(
        Paragraph::new(lines)
            .style(Style::default())
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn draw_confirm(frame: &mut Frame, app: &App, area: Rect) {
    let selected = app
        .dependencies
        .iter()
        .zip(app.selected_dependencies.iter())
        .filter_map(|(dependency, selected)| selected.then_some(dependency.label.as_str()))
        .collect::<Vec<_>>();
    let dependency_text = if selected.is_empty() {
        "none".to_string()
    } else {
        selected.join(", ")
    };

    let lines = vec![
        badge_line("Confirm"),
        Line::from(""),
        config_line("Language", LANGUAGES[app.language]),
        config_line("Build tool", BUILD_TOOLS[app.build].label),
        config_line("Java", JAVA_VERSIONS[app.java]),
        config_line("Packaging", PACKAGINGS[app.packaging]),
        config_line("Boot", app.boot_versions[app.boot_version].label.as_str()),
        config_line("Config", CONFIGURATION_FORMATS[app.configuration].label),
        Line::from(""),
        config_line("Group", app.group.as_str()),
        config_line("Artifact", app.artifact.as_str()),
        config_line("Name", app.name.as_str()),
        config_line("Package", app.package_name.as_str()),
        Line::from(""),
        config_line("Dependencies", dependency_text.as_str()),
    ];

    frame.render_widget(
        Paragraph::new(lines)
            .style(Style::default())
            .wrap(Wrap { trim: true }),
        area,
    );
}

fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let text = if app.confirming {
        "  enter/g generate  q/esc cancel"
    } else {
        match app.step {
        Step::Language | Step::Build | Step::Java | Step::Packaging => {
            "  k up  j down  h/l choose  enter next  u back  q quit"
        }
        Step::Metadata if app.editing.is_some() => "  enter save  esc cancel",
        Step::Metadata => "  k up  j down  h/l choose  i edit  enter edit/choose  u back  q quit",
        Step::Dependencies if app.filter_active => "  type search • q close • enter close",
        Step::Dependencies => "  k up  j down  / search  space select  g confirm  u back  q quit",
        }
    };

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            text,
            Style::default().fg(footer_fg()),
        ))),
        area,
    );
}

fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    if app.status.is_empty() {
        return;
    }

    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!("  {}", app.status),
            Style::default().fg(Color::Yellow),
        ))),
        area,
    );
}

fn section_title(app: &App) -> &'static str {
    match app.step {
        Step::Metadata => "Setup",
        Step::Dependencies => "Dependencies",
        Step::Language => "Language",
        Step::Build => "Build tool",
        Step::Java => "Java",
        Step::Packaging => "Packaging",
    }
}

fn badge_line(title: &'static str) -> Line<'static> {
    Line::from(vec![
        Span::raw("    "),
        Span::styled(
            format!(" {title} "),
            Style::default()
                .fg(Color::White)
                .bg(accent())
                .add_modifier(Modifier::BOLD),
        ),
    ])
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

fn field_line(selected: bool, editing: bool, label: &'static str, value: String) -> Line<'static> {
    Line::from(vec![
        selector_span(selected),
        Span::styled(format!("{label:<11}"), field_style(selected || editing)),
        Span::raw("  "),
        Span::styled(value, edit_style(selected, editing)),
    ])
}

fn config_line(label: &'static str, value: &str) -> Line<'static> {
    Line::from(vec![
        Span::raw("  "),
        Span::styled(format!("{label:<13}"), Style::default().fg(muted())),
        Span::raw("  "),
        Span::styled(value.to_string(), Style::default().fg(text_fg())),
    ])
}

fn option_line(selected: bool, active: bool, value: String) -> Line<'static> {
    Line::from(vec![
        selector_span(selected),
        Span::styled(value, item_style(selected || active)),
    ])
}

fn selectable_field(field: Field) -> bool {
    matches!(field, Field::BootVersion | Field::Configuration)
}

fn language_options() -> Vec<String> {
    LANGUAGES.iter().map(|language| language.to_string()).collect()
}

fn build_options() -> Vec<String> {
    BUILD_TOOLS.iter().map(|tool| tool.label.to_string()).collect()
}

fn java_options() -> Vec<String> {
    JAVA_VERSIONS.iter().map(|version| version.to_string()).collect()
}

fn packaging_options() -> Vec<String> {
    PACKAGINGS.iter().map(|packaging| packaging.to_string()).collect()
}

fn selector_span(selected: bool) -> Span<'static> {
    if selected {
        Span::styled("> ", active_style())
    } else {
        Span::raw("  ")
    }
}

fn active_style() -> Style {
    Style::default()
        .fg(active_fg())
        .add_modifier(Modifier::BOLD)
}

fn field_style(selected: bool) -> Style {
    if selected {
        Style::default()
            .fg(active_fg())
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(text_fg())
    }
}

fn item_style(selected: bool) -> Style {
    if selected {
        Style::default()
            .fg(active_fg())
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(text_fg())
    }
}

fn edit_style(selected: bool, editing: bool) -> Style {
    if editing {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        item_style(selected)
    }
}

fn checkbox_style(checked: bool) -> Style {
    if checked {
        Style::default()
            .fg(active_fg())
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(muted())
    }
}

fn accent() -> Color {
    Color::Rgb(75, 154, 55)
}

fn active_fg() -> Color {
    Color::Rgb(95, 180, 70)
}

fn text_fg() -> Color {
    Color::Rgb(218, 224, 232)
}

fn muted() -> Color {
    Color::Rgb(142, 144, 150)
}

fn footer_fg() -> Color {
    Color::Rgb(72, 74, 80)
}

fn inner_rect(area: Rect, horizontal: u16, vertical: u16) -> Rect {
    Rect {
        x: area.x.saturating_add(horizontal),
        y: area.y.saturating_add(vertical),
        width: area.width.saturating_sub(horizontal * 2),
        height: area.height.saturating_sub(vertical * 2),
    }
}
