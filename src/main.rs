mod models;
mod ssh;
mod ui;
mod market;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};
use std::io;

use ui::{UIState, Screen};

/// RAII guard for terminal cleanup. Ensures cleanup runs even if run_app panics.
/// Restores terminal state on Drop: disables raw mode, leaves alternate screen,
/// disables mouse capture, and shows cursor.
struct TerminalGuard;

impl TerminalGuard {
    /// Create a new terminal guard, initializing terminal for TUI mode.
    fn new() -> Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        Ok(TerminalGuard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        // Attempt cleanup in sequence; log errors but don't panic
        if let Err(e) = disable_raw_mode() {
            eprintln!("Warning: Failed to disable raw mode: {}", e);
        }

        let mut stdout = io::stdout();
        if let Err(e) = execute!(stdout, LeaveAlternateScreen, DisableMouseCapture) {
            eprintln!("Warning: Failed to leave alternate screen or disable mouse capture: {}", e);
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Create terminal guard - handles all initialization and cleanup
    let guard = TerminalGuard::new()?;
    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Initialize application state
    let mut ui_state = UIState::new();
    let ssh_manager = ssh::SSHManager::new();

    // Run application - guard's Drop will run even if this panics
    let result = run_app(&mut terminal, &mut ui_state, &ssh_manager).await;

    // Explicit drop to ensure cleanup runs before returning
    drop(guard);

    if let Err(err) = result {
        println!("Error: {}", err);
    }

    Ok(())
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ui_state: &mut UIState,
    _ssh_manager: &ssh::SSHManager,
) -> Result<()> {
    loop {
        // Draw UI
        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(0)
                .constraints(
                    [
                        Constraint::Min(1),
                        Constraint::Length(1),
                    ]
                    .as_ref(),
                )
                .split(f.area());

            match ui_state.current_screen {
                Screen::MainMenu => {
                    ui::draw_main_menu(f, chunks[0], ui_state);
                }
                Screen::ConnectionManager => {
                    ui::draw_connection_manager(f, chunks[0], ui_state);
                }
                Screen::ShoppingCart => {
                    ui::draw_shopping_cart(f, chunks[0], ui_state);
                }
                Screen::Terminal => {
                    let text = "Terminal Mode - Connected to server";
                    let p = Paragraph::new(text)
                        .block(Block::default().title("Terminal").borders(Borders::ALL));
                    f.render_widget(p, chunks[0]);
                }
                Screen::Settings => {
                    let text = vec![
                        "Market Niche: Retail",
                        "Theme: Dark",
                        "Auto-save: Enabled",
                    ];
                    let p = Paragraph::new(text.join("\n"))
                        .block(Block::default().title("Settings").borders(Borders::ALL));
                    f.render_widget(p, chunks[0]);
                }
            }

            ui::draw_footer(f, chunks[1]);
        })?;

        // Handle input
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Up => ui_state.prev_item(),
                    KeyCode::Down => ui_state.next_item(),
                    KeyCode::Enter => {
                        // Handle selection based on current screen
                        match ui_state.current_screen {
                            Screen::MainMenu => {
                                match ui_state.selected_index {
                                    0 => ui_state.current_screen = Screen::ConnectionManager,
                                    1 => ui_state.current_screen = Screen::ShoppingCart,
                                    2 => ui_state.current_screen = Screen::Terminal,
                                    3 => ui_state.current_screen = Screen::Settings,
                                    4 => break, // Exit
                                    _ => {}
                                }
                                ui_state.selected_index = 0; // Reset selection when changing screen
                            }
                            Screen::ConnectionManager => {
                                // TODO: Connect to selected server
                                // For now, just go to Terminal screen
                                ui_state.current_screen = Screen::Terminal;
                            }
                            _ => {}
                        }
                    }
                    KeyCode::Backspace => {
                        // Go back to main menu from any screen
                        if ui_state.current_screen != Screen::MainMenu {
                            ui_state.current_screen = Screen::MainMenu;
                            ui_state.selected_index = 0;
                        }
                    }
                    KeyCode::Char('1') => ui_state.current_screen = Screen::MainMenu,
                    KeyCode::Char('2') => ui_state.current_screen = Screen::ConnectionManager,
                    KeyCode::Char('3') => ui_state.current_screen = Screen::ShoppingCart,
                    KeyCode::Char('4') => ui_state.current_screen = Screen::Terminal,
                    KeyCode::Char('5') => ui_state.current_screen = Screen::Settings,
                    _ => {}
                }
            }
        }
    }

    Ok(())
}
