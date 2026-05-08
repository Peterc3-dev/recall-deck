use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, List, ListItem, Padding, Paragraph, Sparkline, Wrap,
    },
    Frame,
};

use crate::tui::app::{App, Screen, StudyPhase};

// Color palette — phosphor green on black
const GREEN: Color = Color::Rgb(0, 255, 200);
const BRIGHT_GREEN: Color = Color::Rgb(160, 255, 230);
const DIM_GREEN: Color = Color::Rgb(0, 128, 100);
const DARK_GREEN: Color = Color::Rgb(0, 50, 40);
const BG: Color = Color::Rgb(0, 0, 0);
const YELLOW: Color = Color::Rgb(255, 255, 0);
const ORANGE: Color = Color::Rgb(255, 165, 0);
const RED: Color = Color::Rgb(255, 60, 60);

pub fn draw(f: &mut Frame, app: &App) {
    let size = f.area();

    // Clear background
    let bg_block = Block::default().style(Style::default().bg(BG));
    f.render_widget(bg_block, size);

    // Main layout: header + content + footer
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // header
            Constraint::Min(1),   // content
            Constraint::Length(1), // footer
        ])
        .split(size);

    draw_header(f, app, chunks[0]);

    match app.screen {
        Screen::Home => draw_home(f, app, chunks[1]),
        Screen::Study => draw_study(f, app, chunks[1]),
        Screen::Stats => draw_stats(f, app, chunks[1]),
        Screen::Browse => draw_browse(f, app, chunks[1]),
    }

    draw_footer(f, app, chunks[2]);
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let tabs: Vec<Span> = vec![
        ("  [1] Home  ", Screen::Home),
        ("  [2] Study  ", Screen::Study),
        ("  [3] Stats  ", Screen::Stats),
        ("  [4] Browse  ", Screen::Browse),
    ]
    .into_iter()
    .map(|(label, screen)| {
        if app.screen == screen {
            Span::styled(
                label,
                Style::default()
                    .fg(BG)
                    .bg(GREEN)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::styled(label, Style::default().fg(DIM_GREEN).bg(BG))
        }
    })
    .collect();

    let title = Span::styled(
        " recall-deck ",
        Style::default()
            .fg(BRIGHT_GREEN)
            .add_modifier(Modifier::BOLD),
    );

    let mut spans = vec![title, Span::raw("  ")];
    spans.extend(tabs);

    let header = Paragraph::new(Line::from(spans)).block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(DARK_GREEN))
            .style(Style::default().bg(BG)),
    );
    f.render_widget(header, area);
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let help = match app.screen {
        Screen::Home => "↑↓ select  Enter study  1-4 screens  q quit",
        Screen::Study => {
            if app.study_done() {
                "Enter home  1-4 screens  q quit"
            } else {
                match app.study_phase {
                    StudyPhase::Front => "Space reveal  Esc back  q quit",
                    StudyPhase::Back => "1 again  2 hard  3 good  4 easy  Esc back  q quit",
                }
            }
        }
        Screen::Stats => "←→ deck  1-4 screens  q quit",
        Screen::Browse => {
            if app.browse_search_active {
                "type to search  Enter confirm  Esc cancel"
            } else {
                "↑↓ select  Space flip  ←→ deck  / search  1-4 screens  q quit"
            }
        }
    };

    let footer = Paragraph::new(Span::styled(
        format!(" {}", help),
        Style::default().fg(DIM_GREEN),
    ))
    .style(Style::default().bg(BG));
    f.render_widget(footer, area);
}

fn draw_home(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // welcome
            Constraint::Min(1),   // deck list
        ])
        .split(area);

    // Welcome banner
    let streak_text = if app.progress.streak > 0 {
        format!("  Streak: {} day{}", app.progress.streak, if app.progress.streak == 1 { "" } else { "s" })
    } else {
        String::new()
    };
    let welcome = Paragraph::new(Line::from(vec![
        Span::styled(
            "Select a deck to study",
            Style::default().fg(GREEN),
        ),
        Span::styled(streak_text, Style::default().fg(YELLOW)),
    ]))
    .alignment(Alignment::Center);
    f.render_widget(welcome, chunks[0]);

    // Deck list
    let items: Vec<ListItem> = app
        .decks
        .iter()
        .enumerate()
        .map(|(i, deck)| {
            let card_ids: Vec<&str> = deck.cards.iter().map(|c| c.id.as_str()).collect();
            let due = app.progress.due_count(&deck.id, &card_ids);
            let learned = app.progress.learned_count(&deck.id, &card_ids);
            let total = deck.card_count();

            let selected = i == app.selected_deck;
            let marker = if selected { ">" } else { " " };

            let due_style = if due > 0 {
                Style::default().fg(YELLOW)
            } else {
                Style::default().fg(DIM_GREEN)
            };

            let line = Line::from(vec![
                Span::styled(
                    format!("{} ", marker),
                    Style::default()
                        .fg(if selected { BRIGHT_GREEN } else { DIM_GREEN }),
                ),
                Span::styled(
                    format!("{:<30}", deck.name),
                    Style::default()
                        .fg(if selected { BRIGHT_GREEN } else { GREEN })
                        .add_modifier(if selected {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                ),
                Span::styled(format!("{:>3} due  ", due), due_style),
                Span::styled(
                    format!("{}/{} learned", learned, total),
                    Style::default().fg(DIM_GREEN),
                ),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .title(Span::styled(
                " Decks ",
                Style::default()
                    .fg(BRIGHT_GREEN)
                    .add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(DARK_GREEN))
            .padding(Padding::horizontal(1)),
    );
    f.render_widget(list, chunks[1]);
}

fn draw_study(f: &mut Frame, app: &App, area: Rect) {
    if app.study_done() {
        draw_study_complete(f, app, area);
        return;
    }

    let card = match app.current_study_card() {
        Some(c) => c,
        None => return,
    };

    let deck = &app.decks[app.study_deck_idx];
    let progress_text = format!(
        " Card {}/{} ",
        app.study_pos + 1,
        app.study_card_indices.len()
    );

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(1), // progress bar
            Constraint::Length(1), // spacer
            Constraint::Min(1),   // card content
        ])
        .split(area);

    // Progress indicator
    let pct = if app.study_card_indices.is_empty() {
        0
    } else {
        (app.study_pos * 100) / app.study_card_indices.len()
    };
    let bar_width = (chunks[0].width as usize).saturating_sub(progress_text.len() + 4);
    let filled = (bar_width * pct) / 100;
    let empty = bar_width - filled;
    let bar_line = Line::from(vec![
        Span::styled(&progress_text, Style::default().fg(DIM_GREEN)),
        Span::styled(" [", Style::default().fg(DARK_GREEN)),
        Span::styled("=".repeat(filled), Style::default().fg(GREEN)),
        Span::styled("-".repeat(empty), Style::default().fg(DARK_GREEN)),
        Span::styled("]", Style::default().fg(DARK_GREEN)),
    ]);
    f.render_widget(Paragraph::new(bar_line), chunks[0]);

    // Card content area
    let card_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(50), // front
            Constraint::Percentage(50), // back (or hidden)
        ])
        .split(chunks[2]);

    // Front of card (always visible)
    let front_block = Block::default()
        .title(Span::styled(
            format!(" {} - Question ", deck.name),
            Style::default()
                .fg(BRIGHT_GREEN)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(GREEN))
        .padding(Padding::new(2, 2, 1, 1));

    let front_text = Paragraph::new(Span::styled(
        &card.front,
        Style::default()
            .fg(BRIGHT_GREEN)
            .add_modifier(Modifier::BOLD),
    ))
    .wrap(Wrap { trim: false })
    .block(front_block);
    f.render_widget(front_text, card_chunks[0]);

    // Back of card
    match app.study_phase {
        StudyPhase::Front => {
            let hidden = Block::default()
                .title(Span::styled(
                    " Answer ",
                    Style::default().fg(DIM_GREEN),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(DARK_GREEN))
                .padding(Padding::new(2, 2, 1, 1));

            let hidden_text = Paragraph::new(Span::styled(
                "[Press Space to reveal]",
                Style::default().fg(DIM_GREEN),
            ))
            .alignment(Alignment::Center)
            .block(hidden);
            f.render_widget(hidden_text, card_chunks[1]);
        }
        StudyPhase::Back => {
            let back_block = Block::default()
                .title(Span::styled(
                    " Answer ",
                    Style::default()
                        .fg(BRIGHT_GREEN)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(GREEN))
                .padding(Padding::new(2, 2, 1, 1));

            let mut lines: Vec<Line> = vec![Line::from(Span::styled(
                &card.back,
                Style::default().fg(GREEN),
            ))];

            if let Some(code) = &card.code {
                lines.push(Line::from(""));
                for code_line in code.lines() {
                    lines.push(Line::from(Span::styled(
                        code_line,
                        Style::default().fg(BRIGHT_GREEN),
                    )));
                }
            }

            // Rating prompt
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled(" 1 ", Style::default().fg(BG).bg(RED).add_modifier(Modifier::BOLD)),
                Span::styled(" Again ", Style::default().fg(RED)),
                Span::raw("  "),
                Span::styled(" 2 ", Style::default().fg(BG).bg(ORANGE).add_modifier(Modifier::BOLD)),
                Span::styled(" Hard ", Style::default().fg(ORANGE)),
                Span::raw("  "),
                Span::styled(" 3 ", Style::default().fg(BG).bg(YELLOW).add_modifier(Modifier::BOLD)),
                Span::styled(" Good ", Style::default().fg(YELLOW)),
                Span::raw("  "),
                Span::styled(" 4 ", Style::default().fg(BG).bg(GREEN).add_modifier(Modifier::BOLD)),
                Span::styled(" Easy ", Style::default().fg(GREEN)),
            ]));

            let back_text = Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .block(back_block);
            f.render_widget(back_text, card_chunks[1]);
        }
    }
}

fn draw_study_complete(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Min(1),
        ])
        .split(area);

    let title = Paragraph::new(Span::styled(
        "Session Complete!",
        Style::default()
            .fg(BRIGHT_GREEN)
            .add_modifier(Modifier::BOLD),
    ))
    .alignment(Alignment::Center);
    f.render_widget(title, chunks[0]);

    let accuracy = if app.study_session_total > 0 {
        (app.study_session_correct as f64 / app.study_session_total as f64) * 100.0
    } else {
        0.0
    };

    let stats_text = vec![
        Line::from(vec![
            Span::styled("Cards reviewed: ", Style::default().fg(DIM_GREEN)),
            Span::styled(
                app.study_session_total.to_string(),
                Style::default().fg(GREEN),
            ),
        ]),
        Line::from(vec![
            Span::styled("Correct: ", Style::default().fg(DIM_GREEN)),
            Span::styled(
                format!(
                    "{}/{}",
                    app.study_session_correct, app.study_session_total
                ),
                Style::default().fg(GREEN),
            ),
        ]),
        Line::from(vec![
            Span::styled("Accuracy: ", Style::default().fg(DIM_GREEN)),
            Span::styled(
                format!("{:.0}%", accuracy),
                Style::default().fg(if accuracy >= 80.0 {
                    GREEN
                } else if accuracy >= 60.0 {
                    YELLOW
                } else {
                    RED
                }),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "Press Enter to return home",
            Style::default().fg(DIM_GREEN),
        )),
    ];

    let stats = Paragraph::new(stats_text).alignment(Alignment::Center);
    f.render_widget(stats, chunks[2]);
}

fn draw_stats(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(5), // overview
            Constraint::Length(8), // deck stats
            Constraint::Min(5),   // sparkline
        ])
        .split(area);

    // Overall stats
    let total_cards: usize = app.decks.iter().map(|d| d.card_count()).sum();
    let total_reviewed: usize = app
        .progress
        .cards
        .values()
        .filter(|p| p.total_reviews > 0)
        .count();
    let total_due: usize = app
        .decks
        .iter()
        .map(|deck| {
            let ids: Vec<&str> = deck.cards.iter().map(|c| c.id.as_str()).collect();
            app.progress.due_count(&deck.id, &ids)
        })
        .sum();

    let overview_lines = vec![
        Line::from(vec![
            Span::styled("Total cards: ", Style::default().fg(DIM_GREEN)),
            Span::styled(total_cards.to_string(), Style::default().fg(GREEN)),
            Span::styled("    Learned: ", Style::default().fg(DIM_GREEN)),
            Span::styled(total_reviewed.to_string(), Style::default().fg(GREEN)),
            Span::styled("    Due: ", Style::default().fg(DIM_GREEN)),
            Span::styled(
                total_due.to_string(),
                Style::default().fg(if total_due > 0 { YELLOW } else { GREEN }),
            ),
        ]),
        Line::from(vec![
            Span::styled("Accuracy: ", Style::default().fg(DIM_GREEN)),
            Span::styled(
                format!("{:.1}%", app.progress.overall_accuracy()),
                Style::default().fg(GREEN),
            ),
            Span::styled("    Streak: ", Style::default().fg(DIM_GREEN)),
            Span::styled(
                format!(
                    "{} day{}",
                    app.progress.streak,
                    if app.progress.streak == 1 { "" } else { "s" }
                ),
                Style::default().fg(if app.progress.streak > 0 {
                    YELLOW
                } else {
                    DIM_GREEN
                }),
            ),
            Span::styled("    Sessions: ", Style::default().fg(DIM_GREEN)),
            Span::styled(
                app.progress.total_sessions.to_string(),
                Style::default().fg(GREEN),
            ),
        ]),
    ];

    let overview = Paragraph::new(overview_lines).block(
        Block::default()
            .title(Span::styled(
                " Overview ",
                Style::default()
                    .fg(BRIGHT_GREEN)
                    .add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(DARK_GREEN))
            .padding(Padding::horizontal(1)),
    );
    f.render_widget(overview, chunks[0]);

    // Per-deck stats
    let deck_items: Vec<ListItem> = app
        .decks
        .iter()
        .enumerate()
        .map(|(i, deck)| {
            let card_ids: Vec<&str> = deck.cards.iter().map(|c| c.id.as_str()).collect();
            let due = app.progress.due_count(&deck.id, &card_ids);
            let learned = app.progress.learned_count(&deck.id, &card_ids);
            let total = deck.card_count();

            let selected = i == app.stats_deck_idx;
            let marker = if selected { ">" } else { " " };

            let pct = if total > 0 {
                (learned * 100) / total
            } else {
                0
            };

            let bar_width = 20usize;
            let filled = (bar_width * pct) / 100;
            let empty = bar_width - filled;

            let line = Line::from(vec![
                Span::styled(
                    format!("{} ", marker),
                    Style::default().fg(if selected { BRIGHT_GREEN } else { DIM_GREEN }),
                ),
                Span::styled(
                    format!("{:<24}", deck.name),
                    Style::default().fg(if selected { BRIGHT_GREEN } else { GREEN }),
                ),
                Span::styled("[", Style::default().fg(DARK_GREEN)),
                Span::styled("=".repeat(filled), Style::default().fg(GREEN)),
                Span::styled("-".repeat(empty), Style::default().fg(DARK_GREEN)),
                Span::styled("] ", Style::default().fg(DARK_GREEN)),
                Span::styled(
                    format!("{:>3}%  ", pct),
                    Style::default().fg(GREEN),
                ),
                Span::styled(format!("{} due", due), Style::default().fg(
                    if due > 0 { YELLOW } else { DIM_GREEN }
                )),
            ]);
            ListItem::new(line)
        })
        .collect();

    let deck_list = List::new(deck_items).block(
        Block::default()
            .title(Span::styled(
                " Deck Progress ",
                Style::default()
                    .fg(BRIGHT_GREEN)
                    .add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(DARK_GREEN))
            .padding(Padding::horizontal(1)),
    );
    f.render_widget(deck_list, chunks[1]);

    // Sparkline showing EF distribution of the selected deck
    let deck = &app.decks[app.stats_deck_idx.min(app.decks.len() - 1)];
    let ef_values: Vec<u64> = deck
        .cards
        .iter()
        .map(|card| {
            let progress = app
                .progress
                .get_card_readonly(&deck.id, &card.id);
            match progress {
                Some(p) => (p.ef * 10.0) as u64,
                None => 25, // default EF 2.5 -> 25
            }
        })
        .collect();

    let sparkline = Sparkline::default()
        .data(&ef_values)
        .style(Style::default().fg(GREEN))
        .block(
            Block::default()
                .title(Span::styled(
                    format!(" {} - Easiness Factors ", deck.name),
                    Style::default()
                        .fg(BRIGHT_GREEN)
                        .add_modifier(Modifier::BOLD),
                ))
                .borders(Borders::ALL)
                .border_style(Style::default().fg(DARK_GREEN)),
        );
    f.render_widget(sparkline, chunks[2]);
}

fn draw_browse(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // deck selector + search
            Constraint::Min(1),   // card list / detail
        ])
        .split(area);

    // Deck selector + search bar
    let deck = &app.decks[app.browse_deck_idx];
    let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[0]);

    let deck_nav = Paragraph::new(Line::from(vec![
        Span::styled("< ", Style::default().fg(DIM_GREEN)),
        Span::styled(
            &deck.name,
            Style::default()
                .fg(BRIGHT_GREEN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" >", Style::default().fg(DIM_GREEN)),
        Span::styled(
            format!("  ({} cards)", deck.card_count()),
            Style::default().fg(DIM_GREEN),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(DARK_GREEN)),
    );
    f.render_widget(deck_nav, top_chunks[0]);

    let search_style = if app.browse_search_active {
        Style::default().fg(BRIGHT_GREEN)
    } else {
        Style::default().fg(DIM_GREEN)
    };
    let search_text = if app.browse_search.is_empty() && !app.browse_search_active {
        "/ to search".to_string()
    } else {
        format!("search: {}_", app.browse_search)
    };
    let search_bar = Paragraph::new(Span::styled(search_text, search_style)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(if app.browse_search_active {
                GREEN
            } else {
                DARK_GREEN
            })),
    );
    f.render_widget(search_bar, top_chunks[1]);

    // Card list with optional detail
    let filtered = app.browse_cards();
    let browse_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(chunks[1]);

    let items: Vec<ListItem> = filtered
        .iter()
        .enumerate()
        .map(|(list_idx, (_, card))| {
            let selected = list_idx == app.browse_card_idx;
            let marker = if selected { ">" } else { " " };

            let tags_str = if card.tags.is_empty() {
                String::new()
            } else {
                format!(" [{}]", card.tags.join(", "))
            };

            let line = Line::from(vec![
                Span::styled(
                    format!("{} ", marker),
                    Style::default().fg(if selected { BRIGHT_GREEN } else { DIM_GREEN }),
                ),
                Span::styled(
                    truncate_str(&card.front, browse_chunks[0].width.saturating_sub(6) as usize),
                    Style::default().fg(if selected { BRIGHT_GREEN } else { GREEN }),
                ),
                Span::styled(
                    truncate_str(&tags_str, 20),
                    Style::default().fg(DARK_GREEN),
                ),
            ]);
            ListItem::new(line)
        })
        .collect();

    let card_list = List::new(items).block(
        Block::default()
            .title(Span::styled(
                " Cards ",
                Style::default()
                    .fg(BRIGHT_GREEN)
                    .add_modifier(Modifier::BOLD),
            ))
            .borders(Borders::ALL)
            .border_style(Style::default().fg(DARK_GREEN)),
    );
    f.render_widget(card_list, browse_chunks[0]);

    // Card detail panel
    if let Some((_, card)) = filtered.get(app.browse_card_idx) {
        let mut lines = Vec::new();

        lines.push(Line::from(Span::styled(
            "Question:",
            Style::default()
                .fg(DIM_GREEN)
                .add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(Span::styled(
            &card.front,
            Style::default().fg(BRIGHT_GREEN),
        )));
        lines.push(Line::from(""));

        if app.browse_showing_back {
            lines.push(Line::from(Span::styled(
                "Answer:",
                Style::default()
                    .fg(DIM_GREEN)
                    .add_modifier(Modifier::BOLD),
            )));
            // Wrap long answer text manually
            for answer_line in card.back.lines() {
                lines.push(Line::from(Span::styled(
                    answer_line,
                    Style::default().fg(GREEN),
                )));
            }

            if let Some(code) = &card.code {
                lines.push(Line::from(""));
                lines.push(Line::from(Span::styled(
                    "Code:",
                    Style::default()
                        .fg(DIM_GREEN)
                        .add_modifier(Modifier::BOLD),
                )));
                for code_line in code.lines() {
                    lines.push(Line::from(Span::styled(
                        code_line,
                        Style::default().fg(BRIGHT_GREEN),
                    )));
                }
            }
        } else {
            lines.push(Line::from(Span::styled(
                "[Press Space to reveal answer]",
                Style::default().fg(DIM_GREEN),
            )));
        }

        // Show card progress if available
        let deck = &app.decks[app.browse_deck_idx];
        if let Some(progress) = app.progress.get_card_readonly(&deck.id, &card.id) {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                "Progress:",
                Style::default()
                    .fg(DIM_GREEN)
                    .add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(vec![
                Span::styled("  EF: ", Style::default().fg(DIM_GREEN)),
                Span::styled(
                    format!("{:.2}", progress.ef),
                    Style::default().fg(GREEN),
                ),
                Span::styled("  Interval: ", Style::default().fg(DIM_GREEN)),
                Span::styled(
                    format!("{}d", progress.interval),
                    Style::default().fg(GREEN),
                ),
                Span::styled("  Reviews: ", Style::default().fg(DIM_GREEN)),
                Span::styled(
                    progress.total_reviews.to_string(),
                    Style::default().fg(GREEN),
                ),
                Span::styled("  Accuracy: ", Style::default().fg(DIM_GREEN)),
                Span::styled(
                    format!("{:.0}%", progress.accuracy()),
                    Style::default().fg(GREEN),
                ),
            ]));
        }

        let detail = Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title(Span::styled(
                        " Detail ",
                        Style::default()
                            .fg(BRIGHT_GREEN)
                            .add_modifier(Modifier::BOLD),
                    ))
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(DARK_GREEN))
                    .padding(Padding::new(1, 1, 1, 0)),
            );
        f.render_widget(detail, browse_chunks[1]);
    } else {
        let empty = Paragraph::new(Span::styled(
            "No cards match the filter",
            Style::default().fg(DIM_GREEN),
        ))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .title(" Detail ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(DARK_GREEN)),
        );
        f.render_widget(empty, browse_chunks[1]);
    }
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else if max_len > 3 {
        format!("{}...", &s[..max_len - 3])
    } else {
        s[..max_len].to_string()
    }
}
