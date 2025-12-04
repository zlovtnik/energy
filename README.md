# SSH Terminal App

A **Ratatui-based TUI application** for managing SSH connections and market-niche-specific shopping operations. Combines terminal-based SSH management with streamlined inventory/shopping interfaces for different business niches.

## Features
- 🖥️ **SSH Connection Manager** - Manage multiple SSH server connections
- 🛒 **Shopping Cart Interface** - Market-niche-specific shopping (Retail, Wholesale, Inventory, Analytics, Logistics)
- 📊 **Multi-Niche Support** - Tailored configurations for different business types
- ⚡ **Async Operations** - Non-blocking SSH I/O with Tokio
- 🎨 **Terminal UI** - Beautiful TUI with Ratatui and Crossterm

## Prerequisites
- Rust 1.70+ (install from https://rustup.rs/)
- macOS, Linux, or Windows (with WSL)

## Quick Start

### Build
```bash
cargo build --release
```

### Run
```bash
cargo run
```

### Development
```bash
cargo check          # Quick syntax check
cargo test          # Run tests
cargo run -- --help # Help (if implemented)
```

## Project Structure
```
src/
├── main.rs              # Application entry point and event loop
├── models/mod.rs        # Data structures (SSHConnection, ShoppingCart, MarketNiche)
├── ssh/
│   ├── mod.rs           # SSHManager for connection pooling
│   └── client.rs        # SSHClient for individual connections
├── market/mod.rs        # MarketManager for niche-specific logic
└── ui/mod.rs            # UI state management and Ratatui drawing functions
```

## Navigation
| Key | Action |
|-----|--------|
| `↑/↓` | Navigate items |
| `1-5` | Jump to screen (Menu/Connections/Cart/Terminal/Settings) |
| `q` or `Esc` | Quit |
| `a` | Add item to cart (not yet implemented) |
| `r` | Remove item from cart (not yet implemented) |

## Supported Market Niches
- **Retail** - Point-of-sale, inventory tracking, customer management
- **Wholesale** - Bulk ordering, supplier management, tiered pricing
- **Inventory** - Stock tracking, warehouse management, reorder levels
- **Analytics** - Reporting, dashboards, data exports
- **Logistics** - Shipment tracking, route optimization, delivery management
- **Custom** - User-defined workflows

## Development Notes

### Adding a New Feature
1. **New Market Niche**: Update `MarketNiche` enum and `MarketManager::get_niche_config()`
2. **New UI Screen**: Add to `Screen` enum, create draw function, add to event handler
3. **SSH Command**: Extend `SSHClient::execute_command()` with actual ssh2 implementation

### Testing
Currently no test suite; extend with:
```bash
cargo test
```

## Dependencies
- **ratatui** (0.28) - TUI framework
- **crossterm** (0.28) - Terminal handling
- **tokio** (1.0) - Async runtime
- **ssh2** (0.9) - SSH protocol
- **serde_json** (1.0) - Configuration serialization

## Roadmap
- [ ] Real SSH connection pooling and command execution
- [ ] Configuration file persistence (JSON/TOML)
- [ ] Interactive cart management (add/remove items)
- [ ] Terminal output streaming from SSH sessions
- [ ] Multi-line text input for commands
- [ ] Session logging and history
- [ ] Performance optimization for large datasets

## License
MIT

## Contributing
See `.github/copilot-instructions.md` for AI agent development guidelines.
