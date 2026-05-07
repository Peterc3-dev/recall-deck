# recall-deck

Spaced repetition flashcard TUI using the SM-2 algorithm.

## Features

- SM-2 scheduling algorithm with quality ratings (Again / Hard / Good / Easy)
- 91 starter cards across 4 decks: Rust Essentials, ML Fundamentals, Systems Programming, Linux & CachyOS
- Four screens: Home, Study, Stats, Browse
- Card browser with search filtering
- Per-deck and overall accuracy tracking, streak counter, session history
- Progress persistence to disk (auto-saved on exit)
- Phosphor-green terminal aesthetic

## Install

```
cargo build --release
```

Binary lands at `target/release/recall-deck`.

## Usage

Launch the TUI:

```
recall-deck
```

Reset all progress:

```
recall-deck --reset
```

Print statistics and exit:

```
recall-deck --stats
```

## Keybindings

| Key             | Action                          |
|-----------------|---------------------------------|
| `1`             | Home screen                     |
| `2`             | Study screen                    |
| `3`             | Stats screen                    |
| `4`             | Browse screen                   |
| `j` / `k`      | Navigate up/down                |
| `Enter`         | Start studying selected deck    |
| `Space` / `Enter` | Reveal answer (study front)  |
| `1-4`           | Rate card (study back): Again / Hard / Good / Easy |
| `/`             | Search cards (browse)           |
| `h` / `l`       | Switch deck (stats/browse)      |
| `Esc`           | Back to home                    |
| `q`             | Quit                            |

---

Built with Rust + ratatui.
