use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, Paragraph},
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
        self.selected_index = (self.selected_index + 1) % self.connections.len();
    }

    pub fn prev_item(&mut self) {
        if self.selected_index == 0 {
            self.selected_index = self.connections.len() - 1;
        } else {
            self.selected_index -= 1;
        }
    }
}

pub fn draw_main_menu(f: &mut Frame, area: Rect) {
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

    f.render_widget(list, area);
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

    f.render_widget(list, area);
}

pub fn draw_shopping_cart(f: &mut Frame, area: Rect) {
    let text = vec![
        Line::from("Shopping Cart"),
        Line::from(""),
        Line::from("Market Niche: Retail"),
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
    let footer = Paragraph::new("Use ↑↓ to navigate | Enter to select | q to quit")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);

    f.render_widget(footer, area);
}
