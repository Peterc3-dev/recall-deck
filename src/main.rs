mod card;
mod decks;
mod progress;
mod sm2;
mod tui;

use std::io;

use clap::Parser;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

use tui::app::App;
use tui::events::handle_event;
use tui::ui::draw;

#[derive(Parser)]
#[command(name = "recall-deck")]
#[command(about = "Spaced repetition flashcard TUI for programming concepts")]
#[command(version)]
struct Cli {
    /// Reset all progress data
    #[arg(long)]
    reset: bool,

    /// Show statistics and exit
    #[arg(long)]
    stats: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // Load or reset progress
    let progress = if cli.reset {
        let p = progress::ProgressData::default();
        progress::save(&p);
        eprintln!("Progress reset.");
        p
    } else {
        progress::load()
    };

    let all_decks = decks::all_decks();

    // Stats-only mode
    if cli.stats {
        print_stats(&all_decks, &progress);
        return Ok(());
    }

    // Set up terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Install a panic hook that restores the terminal so a panic doesn't leave
    // the user's shell in raw mode.
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(io::stdout(), LeaveAlternateScreen, DisableMouseCapture);
        original_hook(info);
    }));

    // Create app
    let mut app = App::new(all_decks, progress);

    // Main loop
    let result = run_loop(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    // Save progress
    progress::save(&app.progress);

    result?;
    Ok(())
}

fn run_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> io::Result<()> {
    while app.running {
        terminal.draw(|f| draw(f, app))?;
        if !handle_event(app)? {
            break;
        }
    }
    Ok(())
}

fn print_stats(decks: &[card::Deck], progress: &progress::ProgressData) {
    println!("recall-deck statistics");
    println!("{}", "=".repeat(50));
    println!();

    let total_cards: usize = decks.iter().map(|d| d.card_count()).sum();
    let total_reviewed = progress
        .cards
        .values()
        .filter(|p| p.total_reviews > 0)
        .count();
    let total_due: usize = decks
        .iter()
        .map(|deck| {
            let ids: Vec<&str> = deck.cards.iter().map(|c| c.id.as_str()).collect();
            progress.due_count(&deck.id, &ids)
        })
        .sum();

    println!("Total cards:    {}", total_cards);
    println!("Learned:        {}", total_reviewed);
    println!("Due today:      {}", total_due);
    println!("Accuracy:       {:.1}%", progress.overall_accuracy());
    println!("Streak:         {} days", progress.streak);
    println!("Sessions:       {}", progress.total_sessions);
    println!();

    for deck in decks {
        let ids: Vec<&str> = deck.cards.iter().map(|c| c.id.as_str()).collect();
        let due = progress.due_count(&deck.id, &ids);
        let learned = progress.learned_count(&deck.id, &ids);
        println!(
            "  {:<30} {}/{} learned, {} due",
            deck.name,
            learned,
            deck.card_count(),
            due
        );
    }
}
