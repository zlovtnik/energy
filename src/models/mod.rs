use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::fmt;
use rust_decimal::Decimal;
use zeroize::Zeroize;
use chrono::{DateTime, Utc};

/// SSH connection configuration.
/// 
/// # Field Usage Notes
/// - `id`: Used by SSHManager for connection tracking (HashMap key)
/// - `name`: Displayed in ConnectionManager UI screen
/// - `host`: Required for ssh2 Session::connect() in SSHClient
/// - `port`: Required for ssh2 Session::connect() in SSHClient (default: 22)
/// - `username`: Required for ssh2 userauth_* methods
/// - `auth_method`: Determines authentication flow (key vs password)
/// - `market_niche`: Used by MarketManager for niche-specific configuration
/// - `created_at`: Displayed in connection details UI
/// 
/// # Dead Code Status
/// Currently these types are defined but not yet constructed in production codepaths.
/// Once SSHClient::connect() and ConnectionManager are fully implemented, remove
/// the cfg_attr below. The dead_code allowance is restricted to debug builds only
/// so release builds will catch any truly unused code.
/// 
/// TODO: Remove #[cfg_attr(debug_assertions, allow(dead_code))] once SSH connection
/// flow is implemented (see "Next Steps to Complete" in copilot-instructions.md).
#[cfg_attr(debug_assertions, allow(dead_code))]
#[derive(Clone, Serialize, Deserialize)]
pub struct SSHConnection {
    pub id: Uuid,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    /// Authentication method: either key-based or password (prompt at runtime)
    pub auth_method: AuthMethod,
    pub market_niche: MarketNiche,
    pub created_at: DateTime<Utc>,
}

/// Auth method that can be safely persisted to disk (no credentials)
/// Use this when serializing/deserializing SSH connections
/// 
/// TODO: Remove #[cfg_attr] once config persistence is implemented.
#[cfg_attr(debug_assertions, allow(dead_code))]
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum PersistedAuthMethod {
    /// Key-based authentication (secure, recommended)
    /// Path is persisted; passphrase is NOT persisted
    PrivateKey { key_path: String },
}

/// Runtime auth with credentials (never persisted)
/// Use this when working with active connections that need passwords/passphrases
/// 
/// TODO: Remove #[cfg_attr] once SSH connection flow is implemented.
#[cfg_attr(debug_assertions, allow(dead_code))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeAuthMethod {
    /// Key-based authentication with optional passphrase
    PrivateKey {
        key_path: String,
        /// Optional passphrase for the key (NOT persisted; prompt at runtime)
        passphrase: Option<SecureString>,
    },
    /// Password authentication (NOT persisted; prompt at runtime)
    Password(SecureString),
}

impl RuntimeAuthMethod {
    /// Convert from persisted form (key path only) to runtime form (with optional passphrase)
    /// The passphrase must be provided separately at runtime
    /// 
    /// TODO: Remove #[allow] once config persistence is implemented.
    #[cfg_attr(debug_assertions, allow(dead_code))]
    pub fn from_persisted(persisted: PersistedAuthMethod, passphrase: Option<SecureString>) -> Self {
        match persisted {
            PersistedAuthMethod::PrivateKey { key_path } => {
                RuntimeAuthMethod::PrivateKey { key_path, passphrase }
            }
        }
    }

    /// Convert to persisted form (discards credentials like passphrases)
    /// 
    /// TODO: Remove #[allow] once config persistence is implemented.
    #[cfg_attr(debug_assertions, allow(dead_code))]
    pub fn to_persisted(&self) -> PersistedAuthMethod {
        match self {
            RuntimeAuthMethod::PrivateKey { key_path, .. } => {
                PersistedAuthMethod::PrivateKey {
                    key_path: key_path.clone(),
                }
            }
            RuntimeAuthMethod::Password(_) => {
                // Password-only auth cannot be persisted; must use key-based auth
                panic!("Cannot persist Password-based auth; use PrivateKey-based auth or implement custom persistence");
            }
        }
    }
}

/// Secure authentication method for SSH connections
/// This enum is kept for backward compatibility; new code should use PersistedAuthMethod + RuntimeAuthMethod
/// Passwords are NOT persisted; only key paths are stored
/// 
/// TODO: Remove #[cfg_attr] once SSH connection flow is implemented.
#[cfg_attr(debug_assertions, allow(dead_code))]
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum AuthMethod {
    /// Key-based authentication (secure, recommended)
    PrivateKey {
        key_path: String,
        /// Optional passphrase for the key (NOT persisted; prompt at runtime)
        #[serde(skip)]
        passphrase: Option<SecureString>,
    },
    /// Password authentication (NOT persisted; prompt at runtime)
    /// Use this variant only for connections created at runtime
    #[serde(skip)]
    Password(SecureString),
}

/// Secure string wrapper that zeroizes memory on drop
/// Use this for any sensitive data (passwords, passphrases)
#[derive(Clone, PartialEq, Eq)]
pub struct SecureString {
    /// Stored as String to guarantee UTF-8 validity and avoid unsafe code
    inner: String,
}

impl SecureString {
    /// Create a secure string from a String (takes ownership)
    #[allow(dead_code)]
    pub fn new(s: String) -> Self {
        Self { inner: s }
    }

    /// Get the string value as a &str reference
    /// Safe because inner is always a valid UTF-8 String
    #[allow(dead_code)]
    pub fn as_str(&self) -> &str {
        &self.inner
    }

    /// Convert to owned String (caller responsible for handling)
    /// ⚠️  WARNING: Returns an unguarded String. Prefer with_exposed() for temporary access.
    #[allow(dead_code)]
    pub fn expose_secret(&self) -> String {
        self.as_str().to_string()
    }

    /// Safely access the secret within a closure scope.
    /// The exposed &str is valid ONLY during closure execution.
    /// 
    /// # Guarantees:
    /// - The &str reference cannot escape the closure scope
    /// - Rust's borrow checker enforces scope boundaries at compile-time
    /// - The reference is borrowed, not owned (cannot be stored)
    /// 
    /// # Example:
    /// ```ignore
    /// let secret = SecureString::new("password".to_string());
    /// 
    /// // ✅ CORRECT: Compute result within closure
    /// let result = secret.with_exposed(|s| {
    ///     validate_password(s)
    /// });
    /// 
    /// // ❌ COMPILE ERROR: Cannot return reference beyond closure
    /// let leaked = secret.with_exposed(|s| s);  // error: cannot return reference
    /// ```
    #[allow(dead_code)]
    pub fn with_exposed<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&str) -> R,
    {
        f(self.as_str())
        // After closure returns, the &str reference is invalidated
        // Rust's borrow checker ensures no dangling references
    }

    /// Safely access the secret bytes within a closure scope.
    /// Similar to with_exposed() but provides &[u8] instead of &str.
    /// 
    /// Useful for cryptographic operations (hashing, encryption) where
    /// working with raw bytes is more natural.
    /// 
    /// # Example:
    /// ```ignore
    /// let secret = SecureString::new("password".to_string());
    /// 
    /// let hash = secret.with_exposed_bytes(|bytes| {
    ///     compute_sha256(bytes)
    /// });
    /// // bytes reference is no longer valid here
    /// ```
    #[allow(dead_code)]
    pub fn with_exposed_bytes<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        f(self.inner.as_bytes())
    }
}

impl Drop for SecureString {
    fn drop(&mut self) {
        // Zeroize the underlying bytes of the String
        // SAFETY: zeroize works on the byte representation
        unsafe {
            self.inner.as_bytes_mut().zeroize();
        }
    }
}

impl fmt::Display for SecureString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<redacted>")
    }
}

impl fmt::Debug for SecureString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<redacted len={}>", self.inner.len())
    }
}

impl fmt::Debug for SSHConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SSHConnection")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("host", &"<redacted>")
            .field("port", &self.port)
            .field("username", &"<redacted>")
            .field("auth_method", &self.auth_method)
            .field("market_niche", &self.market_niche)
            .field("created_at", &self.created_at)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MarketNiche {
    Retail,
    Wholesale,
    Inventory,
    Analytics,
    Logistics,
    Custom,
}

impl std::fmt::Display for MarketNiche {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Retail => write!(f, "Retail"),
            Self::Wholesale => write!(f, "Wholesale"),
            Self::Inventory => write!(f, "Inventory"),
            Self::Analytics => write!(f, "Analytics"),
            Self::Logistics => write!(f, "Logistics"),
            Self::Custom => write!(f, "Custom"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShoppingCart {
    pub id: Uuid,
    pub market_niche: MarketNiche,
    pub items: Vec<CartItem>,
    pub total: Decimal,
}

impl ShoppingCart {
    /// Calculate the total price from items with precision using Decimal arithmetic
    /// This provides a consistent source of truth for the total
    pub fn calculate_total(&self) -> Decimal {
        self.items
            .iter()
            .map(|item| item.price * Decimal::from(item.quantity))
            .sum()
    }

    /// Validate that the stored total matches the calculated total
    /// Useful for detecting inconsistencies or data corruption
    #[allow(dead_code)]
    pub fn validate_total(&self) -> bool {
        self.total == self.calculate_total()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub product_id: String,
    pub name: String,
    pub quantity: u32,
    pub price: Decimal,
}

/// Server configuration storing SSH connections.
/// 
/// TODO: Remove #[cfg_attr] once config persistence is implemented.
#[cfg_attr(debug_assertions, allow(dead_code))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub connections: Vec<SSHConnection>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            connections: Vec::new(),
        }
    }
}
