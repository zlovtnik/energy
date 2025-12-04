use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::models::MarketNiche;

pub struct UIState {
    pub current_screen: Screen,
    pub selected_index: usize,
    pub connections: Vec<String>,
    pub market_niche: MarketNiche,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Screen {
    MainMenu,
    ConnectionManager,
    ShoppingCart,
    Terminal,
    Settings,
}

impl UIState {
    pub fn new() -> Self {
        Self {
            current_screen: Screen::MainMenu,
            selected_index: 0,
            connections: vec![
                "Production Server".to_string(),
                "Staging Server".to_string(),
                "Development Server".to_string(),
            ],
            market_niche: MarketNiche::Retail,
        }
    }

    pub fn next_item(&mut self) {
        let item_count = self.get_item_count();
        if item_count > 0 {
            self.selected_index = (self.selected_index + 1) % item_count;
        }
    }

    pub fn prev_item(&mut self) {
        let item_count = self.get_item_count();
        if item_count > 0 {
            if self.selected_index == 0 {
                self.selected_index = item_count - 1;
            } else {
                self.selected_index -= 1;
            }
        }
    }

    /// Get the item count for the current screen
    fn get_item_count(&self) -> usize {
        match self.current_screen {
            Screen::MainMenu => 5, // Connection Manager, Shopping Cart, Terminal, Settings, Exit
            Screen::ConnectionManager => self.connections.len(),
            Screen::ShoppingCart => 1, // Placeholder (not a list)
            Screen::Terminal => 1,     // Placeholder (not a list)
            Screen::Settings => 1,     // Placeholder (not a list)
        }
    }
}

pub fn draw_main_menu(f: &mut Frame, area: Rect, state: &UIState) {
    let items = vec![
        ListItem::new("Connection Manager"),
        ListItem::new("Shopping Cart"),
        ListItem::new("Terminal"),
        ListItem::new("Settings"),
        ListItem::new("Exit"),
    ];

    let list = List::new(items)
        .block(Block::default().title("SSH Terminal App").borders(Borders::ALL))
        .style(Style::default().fg(Color::White))
        .highlight_style(Style::default().fg(Color::Yellow).bold());

    let mut list_state = ListState::default();
    list_state.select(Some(state.selected_index));
    f.render_stateful_widget(list, area, &mut list_state);
}

pub fn draw_connection_manager(f: &mut Frame, area: Rect, state: &UIState) {
    let items: Vec<ListItem> = state
        .connections
        .iter()
        .map(|conn| ListItem::new(conn.clone()))
        .collect();

    let list = List::new(items)
        .block(
            Block::default()
                .title("SSH Connections")
                .borders(Borders::ALL),
        )
        .style(Style::default().fg(Color::White))
        .highlight_style(Style::default().fg(Color::Green).bold());

    let mut list_state = ListState::default();
    list_state.select(Some(state.selected_index));
    f.render_stateful_widget(list, area, &mut list_state);
}

pub fn draw_shopping_cart(f: &mut Frame, area: Rect, state: &UIState) {
    let text = vec![
        Line::from("Shopping Cart"),
        Line::from(""),
        Line::from(format!("Market Niche: {}", state.market_niche)),
        Line::from("Items: 0"),
        Line::from("Total: $0.00"),
        Line::from(""),
        Line::from("Press 'a' to add item"),
        Line::from("Press 'r' to remove item"),
    ];

    let paragraph = Paragraph::new(text)
        .block(Block::default().title("Cart").borders(Borders::ALL))
        .alignment(Alignment::Left);

    f.render_widget(paragraph, area);
}

pub fn draw_footer(f: &mut Frame, area: Rect) {
    let footer = Paragraph::new("↑↓ navigate | Enter select | Backspace back | q quit")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);

    f.render_widget(footer, area);
}
