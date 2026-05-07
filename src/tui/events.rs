use crossterm::event::{self, Event, KeyCode, KeyModifiers};

use crate::tui::app::{App, Screen, StudyPhase};

/// Process one input event. Returns true if the app should continue.
pub fn handle_event(app: &mut App) -> std::io::Result<bool> {
    if event::poll(std::time::Duration::from_millis(100))? {
        if let Event::Key(key) = event::read()? {
            // Global: Ctrl-C always quits
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                app.running = false;
                return Ok(false);
            }

            // If browse search is active, handle text input first
            if app.screen == Screen::Browse && app.browse_search_active {
                return handle_browse_search(app, key.code);
            }

            // Study mode in Back phase: number keys are RATINGS, not screen switches
            if app.screen == Screen::Study && !app.study_done() {
                match app.study_phase {
                    StudyPhase::Back => {
                        match key.code {
                            KeyCode::Char('1') => {
                                app.rate_card(1); // Again (quality 1 -> reset)
                                return Ok(true);
                            }
                            KeyCode::Char('2') => {
                                app.rate_card(3); // Hard (quality 3)
                                return Ok(true);
                            }
                            KeyCode::Char('3') => {
                                app.rate_card(4); // Good (quality 4)
                                return Ok(true);
                            }
                            KeyCode::Char('4') => {
                                app.rate_card(5); // Easy (quality 5)
                                return Ok(true);
                            }
                            KeyCode::Esc => {
                                app.screen = Screen::Home;
                                return Ok(true);
                            }
                            KeyCode::Char('q') => {
                                app.running = false;
                                return Ok(false);
                            }
                            _ => return Ok(true),
                        }
                    }
                    StudyPhase::Front => {
                        match key.code {
                            KeyCode::Char(' ') | KeyCode::Enter => {
                                app.study_phase = StudyPhase::Back;
                                return Ok(true);
                            }
                            KeyCode::Esc => {
                                app.screen = Screen::Home;
                                return Ok(true);
                            }
                            KeyCode::Char('q') => {
                                app.running = false;
                                return Ok(false);
                            }
                            _ => return Ok(true),
                        }
                    }
                }
            }

            // Study complete screen
            if app.screen == Screen::Study && app.study_done() {
                match key.code {
                    KeyCode::Enter => {
                        app.progress.total_sessions += 1;
                        app.screen = Screen::Home;
                        return Ok(true);
                    }
                    KeyCode::Char('q') => {
                        app.running = false;
                        return Ok(false);
                    }
                    _ => {}
                }
                // Fall through to global keys
            }

            // Global quit
            if key.code == KeyCode::Char('q') {
                app.running = false;
                return Ok(false);
            }

            // Global screen switching (number keys)
            match key.code {
                KeyCode::Char('1') => {
                    app.screen = Screen::Home;
                    return Ok(true);
                }
                KeyCode::Char('2') => {
                    app.screen = Screen::Study;
                    return Ok(true);
                }
                KeyCode::Char('3') => {
                    app.screen = Screen::Stats;
                    return Ok(true);
                }
                KeyCode::Char('4') => {
                    app.screen = Screen::Browse;
                    return Ok(true);
                }
                _ => {}
            }

            // Screen-specific handling
            match app.screen {
                Screen::Home => handle_home(app, key.code),
                Screen::Study => {} // handled above
                Screen::Stats => handle_stats(app, key.code),
                Screen::Browse => handle_browse(app, key.code),
            }
        }
    }
    Ok(true)
}

fn handle_home(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.selected_deck > 0 {
                app.selected_deck -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if app.selected_deck + 1 < app.decks.len() {
                app.selected_deck += 1;
            }
        }
        KeyCode::Enter => {
            let idx = app.selected_deck;
            app.start_study(idx);
        }
        _ => {}
    }
}

fn handle_stats(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Left | KeyCode::Char('h') => {
            if app.stats_deck_idx > 0 {
                app.stats_deck_idx -= 1;
            }
        }
        KeyCode::Right | KeyCode::Char('l') => {
            if app.stats_deck_idx + 1 < app.decks.len() {
                app.stats_deck_idx += 1;
            }
        }
        _ => {}
    }
}

fn handle_browse(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if app.browse_card_idx > 0 {
                app.browse_card_idx -= 1;
                app.browse_showing_back = false;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let max = app.browse_cards().len();
            if app.browse_card_idx + 1 < max {
                app.browse_card_idx += 1;
                app.browse_showing_back = false;
            }
        }
        KeyCode::Left | KeyCode::Char('h') => {
            if app.browse_deck_idx > 0 {
                app.browse_deck_idx -= 1;
                app.browse_card_idx = 0;
                app.browse_showing_back = false;
            }
        }
        KeyCode::Right | KeyCode::Char('l') => {
            if app.browse_deck_idx + 1 < app.decks.len() {
                app.browse_deck_idx += 1;
                app.browse_card_idx = 0;
                app.browse_showing_back = false;
            }
        }
        KeyCode::Char(' ') => {
            app.browse_showing_back = !app.browse_showing_back;
        }
        KeyCode::Char('/') => {
            app.browse_search_active = true;
            app.browse_search.clear();
        }
        _ => {}
    }
}

fn handle_browse_search(app: &mut App, key: KeyCode) -> std::io::Result<bool> {
    match key {
        KeyCode::Esc => {
            app.browse_search_active = false;
            app.browse_search.clear();
            app.browse_card_idx = 0;
        }
        KeyCode::Enter => {
            app.browse_search_active = false;
            app.browse_card_idx = 0;
        }
        KeyCode::Backspace => {
            app.browse_search.pop();
            app.browse_card_idx = 0;
        }
        KeyCode::Char(c) => {
            app.browse_search.push(c);
            app.browse_card_idx = 0;
        }
        _ => {}
    }
    Ok(true)
}
