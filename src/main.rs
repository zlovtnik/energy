mod models;
mod ssh;
mod ui;
mod market;

use anyhow::Result;
use crossterm::{
    event::{self, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};
use std::io;

use ui::{UIState, Screen};

#[tokio::main]
async fn main() -> Result<()> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Initialize application state
    let mut ui_state = UIState::new();
    let ssh_manager = ssh::SSHManager::new();

    // Run application
    let result = run_app(&mut terminal, &mut ui_state, &ssh_manager).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        event::DisableMouseCapture
    )?;
    terminal.show_cursor()?;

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
                    ui::draw_main_menu(f, chunks[0]);
                }
                Screen::ConnectionManager => {
                    ui::draw_connection_manager(f, chunks[0], ui_state);
                }
                Screen::ShoppingCart => {
                    ui::draw_shopping_cart(f, chunks[0]);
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
