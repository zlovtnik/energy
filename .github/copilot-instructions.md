# SSH Terminal App - Copilot Instructions

## Project Overview
This is a **Rust-based TUI (Terminal User Interface) application** built with Ratatui for managing SSH connections and market-niche-specific shopping/inventory management. The app bridges SSH terminal operations with a streamlined shopping interface for different business niches (Retail, Wholesale, Inventory, Analytics, Logistics).

## Architecture

### Core Components
- **`src/models/mod.rs`** - Data structures: `SSHConnection`, `MarketNiche`, `ShoppingCart`, `ServerConfig`
- **`src/ssh/`** - SSH connection management via `SSHManager` and `SSHClient`
- **`src/ui/mod.rs`** - Ratatui UI state management and drawing functions (5 screens: MainMenu, ConnectionManager, ShoppingCart, Terminal, Settings)
- **`src/market/mod.rs`** - Market niche logic: cart operations, niche-specific configurations (pricing, features, discounts)

### Key Design Patterns
1. **Async/Await**: Uses Tokio for non-blocking SSH operations
2. **State Machine**: `UIState` tracks current screen and navigation
3. **Modular UI**: Each screen (MainMenu, ShoppingCart, etc.) has separate draw functions
4. **Type Safety**: Strong typing with `MarketNiche` enum to ensure configuration consistency

## Developer Workflows

### Build
```bash
cargo build --release
```

### Run Dev
```bash
cargo run
```

### Run Tests
```bash
cargo test
```

### Check Compilation
```bash
cargo check
```

## Navigation & Shortcuts
- **↑/↓**: Navigate menu items
- **1-5**: Jump to screens (1=MainMenu, 2=ConnectionManager, 3=ShoppingCart, 4=Terminal, 5=Settings)
- **q/Esc**: Quit application
- **Enter**: Select item (not yet fully implemented)

## Key Conventions

### Adding New Market Niches
1. Add variant to `MarketNiche` enum in `src/models/mod.rs`
2. Update `Display` impl for the new variant
3. Add configuration case in `MarketManager::get_niche_config()` in `src/market/mod.rs`
4. Optionally add dedicated UI screen logic in `src/ui/mod.rs`

### Adding New UI Screens
1. Add variant to `Screen` enum in `src/ui/mod.rs`
2. Create draw function following pattern: `fn draw_<screen_name>(f: &mut Frame, area: Rect) -> ()`
3. Add screen case in `run_app` match statement
4. Add keyboard shortcut in event handler

### SSH Connection Management
- Connections stored in `UIState::connections` (currently hardcoded for demo)
- `SSHManager` provides async connection pooling
- Actual SSH execution stubbed in `SSHClient::execute_command()` - implement real ssh2 calls there

## Dependencies Worth Knowing
- **ratatui**: TUI framework with crossterm backend
- **tokio**: Async runtime for non-blocking I/O
- **ssh2/russh**: SSH protocol libraries (imported but minimally used—extend for real connections)
- **serde_json**: Market niche configuration serialization
- **uuid**: Unique IDs for connections and shopping carts
- **chrono**: Timestamp management for connections

## Next Steps to Complete
1. Implement real SSH connections in `SSHClient::execute_command()` using ssh2
2. Add persistence layer (save/load configurations from JSON/config file)
3. Implement cart item add/remove (keyboard shortcuts 'a'/'r' ready but logic needed)
4. Add terminal capture for SSH output streaming
5. Extend UI with scrollable lists and multi-line text areas
6. Add configuration file support for market niche defaults
