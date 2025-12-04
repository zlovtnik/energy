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
5. **Security First**: `SecureString` wrapper with `zeroize` for sensitive credential handling

## Security Considerations

### Credential Handling
Passwords and passphrases **are never persisted** to disk or logs (in-memory only, runtime-prompted):
- **In-Memory Only**: Credentials are prompted at runtime and never stored in configuration files or environment variables.
- **SecureString**: Wraps sensitive data, automatically zeroizes memory on drop
- **AuthMethod enum**: Type-safe authentication (PrivateKey or Password)
- **#[serde(skip)]**: Prevents serialization of passwords/passphrases
- **Debug redaction**: All sensitive fields show `<redacted>` in logs

Example:
```rust
pub enum AuthMethod {
    PrivateKey {
        key_path: String,                    // ✅ Persisted (safe)
        passphrase: Option<SecureString>,    // ❌ Not persisted (secure)
    },
    Password(SecureString),                  // ❌ Not persisted (secure)
}
```

See `SECURITY.md` for complete credential handling details.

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
- **Connections stored** in `SSHManager` using HashMap with stable `ClientId` keys
- **Stable IDs**: Client IDs never change even when other clients disconnect (solves index invalidation)
- **Disconnect safety**: Uses HashMap::remove to explicit drop clients, no silent failures
- **Explicit cleanup**: `SSHClient::close()` called during disconnect with error reporting
- `SSHManager::connect()` returns `(ClientId, SSHClient)` tuple
- `SSHManager::list_connections()` returns `Vec<(ClientId, SSHClient)>` for safe indexing
- `SSHManager::disconnect(client_id)` returns error if ID not found (no silent failures)
- **NOT index-based**: Old Vec-based approach removed due to index invalidation when removing elements

## Dependencies Worth Knowing
- **ratatui** (0.28) - TUI framework with crossterm backend
- **tokio** (1.0) - Async runtime for non-blocking I/O
- **ssh2** (0.9) - SSH client library (low-level C bindings via libssh2) for establishing connections and executing remote commands
  - ⚠️ **Requires libssh2 development headers** to compile:
    - **Linux (Debian/Ubuntu)**: `sudo apt-get install libssh2-1-dev`
    - **Linux (Fedora/RHEL)**: `sudo dnf install libssh2-devel`
    - **macOS**: `brew install libssh2`
    - **Windows**: Install via vcpkg: `vcpkg install libssh2:x64-windows`
- **serde_json** (1.0) - Market niche configuration serialization
- **uuid** (1.0) - Unique IDs for connections and shopping carts
- **chrono** (0.4) - Timestamp management for connections
- **zeroize** (1.7) - Secure memory overwriting for sensitive data (passwords, passphrases). Used in `SecureString` (`src/models/mod.rs`) for credential handling; see `SECURITY.md` for patterns.
- **rust_decimal** (1.34) - Precise decimal arithmetic for monetary calculations. Use instead of `f64` for all financial/money fields (prices, totals, discounts) to avoid floating-point rounding errors. See `ShoppingCart` and `CartItem` in `src/models/mod.rs`.

## Next Steps to Complete
1. **Implement real SSH connections** in `SSHClient::execute_command()` using ssh2 with `tokio::task::spawn_blocking()`
   - Status: Skeleton in place, needs libssh2 integration
   - Priority: HIGH (core feature)
   - ⚠️ **Implementation Warning**: libssh2 calls run inside `tokio::task::spawn_blocking()` are blocking and can starve the async runtime if not handled carefully:
     - **Set per-operation timeouts** on SSH operations (connect, auth, exec) to prevent indefinite blocking
     - **Handle errors explicitly**: libssh2 errors must be caught and converted to application errors (do not panic or unwrap)
     - **Use bounded channels** for streaming output to prevent unbounded memory growth
     - **Consider connection pooling** with idle timeouts to avoid resource leaks

2. **Add persistent configuration layer** with encrypted credential storage
   - Status: Not started
   - Requirements: Save/load SSH connections from JSON config file
   - Security: Never persist passwords/passphrases; prompt at runtime only
   - Priority: HIGH
   - **Encryption Requirements**:
     - **Use a vetted AEAD cipher**: AES-256-GCM or ChaCha20-Poly1305 (via `aes-gcm` or `chacha20poly1305` crates)
     - **Derive encryption keys via KDF**: Use Argon2id (recommended) or PBKDF2 with appropriate parameters:
       - Argon2id: memory ≥64MB, iterations ≥3, parallelism ≥1
       - PBKDF2: iterations ≥100,000 with SHA-256
       - Always use cryptographically random salt (32 bytes minimum)
     - **Encrypt entire config file** at rest (not field-level encryption); the JSON is serialized, then encrypted as a single blob
     - **NEVER persist passwords or passphrases**: Prompt at runtime using `rpassword` or use OS-provided secure stores (macOS Keychain, Windows Credential Manager, Linux Secret Service)
   - See `SECURITY.md` → "Future Enhancements" for `SecureString`/`AuthMethod` handling patterns

3. **Implement cart item add/remove logic** with interactive prompts
   - Status: UI hooks ready, keyboard shortcuts 'a'/'r' ready
   - Needs: Event handler integration in `run_app`
   - Priority: MEDIUM

4. **Terminal output streaming** from SSH sessions
   - Status: Not started
   - Needs: Tokio channels for multiplexing UI + SSH I/O
   - Priority: MEDIUM

5. **Integration tests** for SSHManager HashMap-based connection tracking
   - Status: Not started
   - Requirements: Verify stable IDs across disconnect operations, error handling
   - Priority: MEDIUM
