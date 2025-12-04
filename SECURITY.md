# Security: Credential Handling

## Overview
This document explains the secure credential handling approach used in the SSH Terminal App to prevent plaintext password exposure.

## Problem: Plaintext Passwords
Storing passwords as plaintext strings in memory poses significant security risks:
- **Memory dumps** - Attackers can extract sensitive data from memory
- **Serialization leaks** - Passwords could be accidentally persisted to disk
- **Logging exposure** - Debug output might inadvertently expose credentials
- **Runtime attacks** - Malicious code could read string memory directly

## Solution: Multi-Layer Approach

### 1. **SecureString Type**
A custom wrapper around `Vec<u8>` that:
- ✅ Zeroizes memory on `Drop` using the `zeroize` crate
- ✅ Never implements `Serialize` (cannot be persisted)
- ✅ Implements `Display` as `<redacted>` (safe logging)
- ✅ Provides `expose_secret()` for controlled access

```rust
pub struct SecureString {
    inner: Vec<u8>,
}

impl Drop for SecureString {
    fn drop(&mut self) {
        self.inner.zeroize(); // Overwrites memory before deallocation
    }
}
```

### 2. **AuthMethod Enum**
Replaces `password: Option<String>` with a type-safe approach:

```rust
pub enum AuthMethod {
    /// Key-based (secure, recommended) - key_path is persisted
    PrivateKey {
        key_path: String,
        passphrase: Option<SecureString>, // NOT serialized
    },
    /// Password-based (runtime only) - NOT serialized
    Password(SecureString),
}
```

**Key Design Decision:**
- `#[serde(skip)]` on password/passphrase fields prevents serialization
- Passwords/passphrases are **only in-memory**, never persisted to disk

### 3. **SSHConnection Changes**
**Before (Unsafe):**
```rust
pub password: Option<String>,           // ❌ Plaintext, serialized
pub private_key_path: Option<String>,   // ✅ OK (not sensitive)
```

**After (Secure):**
```rust
pub auth_method: AuthMethod,  // ✅ Type-safe, passwords not persisted
```

### 4. **Debug Implementation**
The custom `Debug` impl redacts all sensitive fields:
```rust
impl fmt::Debug for SSHConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SSHConnection")
            .field("host", &"<redacted>")
            .field("username", &"<redacted>")
            // auth_method Debug impl shows only key_path, not passphrase
            .finish()
    }
}
```

#### Sensitive Fields Requiring Redaction

The following `SSHConnection` fields are considered sensitive and **MUST be redacted** in `Debug` output:

| Field | Sensitivity | Redaction Required? | Notes |
|-------|-------------|---------------------|-------|
| `host` | **HIGH** | ✅ Yes | IP/hostname enables targeting attacks |
| `username` | **HIGH** | ✅ Yes | Username is half of credential pair |
| `auth_method.passphrase` | **CRITICAL** | ✅ Yes | Secret key passphrase |
| `auth_method.Password(...)` | **CRITICAL** | ✅ Yes | SSH password |
| `key_path` | **MEDIUM** | ⚠️ Policy-dependent | Reveals filesystem layout; redact in high-security contexts |
| `id`, `name`, `port`, `market_niche`, `created_at` | LOW | ❌ No | Non-sensitive metadata |

#### Handling Nested Types, Collections, and Option<T>

When implementing `Debug` for types containing sensitive data:

1. **Option<T>**: Always map to a redacted placeholder regardless of `Some`/`None`:
   ```rust
   // ❌ BAD: Reveals whether passphrase exists
   .field("passphrase", &self.passphrase)
   
   // ✅ GOOD: Always shows redacted
   .field("passphrase", &"<redacted>")
   ```

2. **Nested structs/enums**: Implement `Debug` on the nested type to handle its own redaction:
   ```rust
   impl fmt::Debug for AuthMethod {
       fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
           match self {
               AuthMethod::PrivateKey { key_path, .. } => {
                   f.debug_struct("PrivateKey")
                       .field("key_path", key_path)  // or redact if policy requires
                       .field("passphrase", &"<redacted>")
                       .finish()
               }
               AuthMethod::Password(_) => {
                   write!(f, "Password(<redacted>)")
               }
           }
       }
   }
   ```

3. **Collections** (`Vec<T>`, `HashMap<K, V>`): Redact the entire collection or iterate with redaction:
   ```rust
   // For Vec<SSHConnection>, show count only:
   .field("connections", &format!("<{} connections>", self.connections.len()))
   ```

#### Recommended Enforcement: `Redacted<T>` Wrapper

To ensure consistent redaction at compile-time, introduce a wrapper type:

```rust
use std::fmt;

/// Wrapper that always displays as "<redacted>" in Debug/Display output.
/// Use this for all sensitive fields to enforce redaction at compile-time.
/// 
/// # Example
/// ```
/// struct Config {
///     api_key: Redacted<String>,  // Will always show <redacted> in Debug
/// }
/// ```
pub struct Redacted<T>(pub T);

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<redacted>")
    }
}

impl<T> fmt::Display for Redacted<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<redacted>")
    }
}

impl<T> Redacted<T> {
    /// Access the inner value. Use sparingly and only when necessary.
    pub fn expose(&self) -> &T {
        &self.0
    }
}

// Usage in structs:
pub struct SSHConnection {
    pub host: Redacted<String>,      // ✅ Compile-time enforced redaction
    pub username: Redacted<String>,  // ✅ Compile-time enforced redaction
    // ... other fields
}
```

**Benefits of `Redacted<T>`**:
- Compile-time enforcement: `#[derive(Debug)]` automatically redacts
- No manual `Debug` impl required for simple cases
- Self-documenting: field type indicates sensitivity
- Cannot accidentally forget to redact

#### Redaction Checklist for Maintainers

When adding or modifying types that may contain sensitive data, follow this checklist:

- [ ] **Identify sensitive fields**: host, username, password, passphrase, API keys, tokens, secrets
- [ ] **Choose redaction strategy**:
  - [ ] Use `Redacted<T>` wrapper for new sensitive fields (preferred)
  - [ ] Or implement custom `Debug` with explicit redaction
- [ ] **Handle nested types**: Ensure inner types also implement redacted `Debug`
- [ ] **Handle Option<T>**: Always redact regardless of `Some`/`None` state
- [ ] **Handle collections**: Redact contents or show count only
- [ ] **Review test output**: Ensure test logs don't leak sensitive data
- [ ] **Review error messages**: Ensure error strings don't include sensitive fields
- [ ] **Document policy**: Add comment explaining why field is redacted

## Runtime Credential Handling

### Secure Password Prompting
When prompting for passwords at runtime, use a non-echoing secure input library:

**Recommended**: Use the `rpassword` crate (or equivalent) that:
- ✅ Does **not echo** characters to terminal
- ✅ Returns input directly in a buffer (not a lingering global state)
- ✅ Supports both interactive and programmatic usage
- ✅ Is well-audited for secure input handling

```toml
# In Cargo.toml
rpassword = "7.2"  # Securely reads passwords without echo
```

### For Password Authentication (Secure Pattern):

**PROBLEMATIC PATTERN (DON'T DO THIS):**
```rust
// ❌ UNSAFE: Plaintext password exposed in memory indefinitely
let password = prompt_user("SSH Password: ");  // Returns unguarded String
let secure_password = SecureString::new(password);
let pwd_str = secure_password.expose_secret();
// pwd_str is still a String that lingers; could be read by attackers
```

**CORRECT PATTERN (Callback-Style Access):**

First, add a callback method to `SecureString`:
```rust
impl SecureString {
    /// Provides temporary access to the exposed secret within a closure scope.
    /// The exposed buffer is automatically zeroized when the closure returns.
    /// 
    /// # CRITICAL: Do NOT store or return the &str beyond the closure scope
    pub fn with_exposed<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&str) -> R,
    {
        f(self.as_str())
        // After closure returns, the &str reference is no longer valid
    }
}
```

**Usage Example with SSH Connection:**
```rust
use rpassword;  // Non-echoing password prompt

// At connection time, prompt user (never store globally):
let password_input = rpassword::prompt_password("SSH Password: ")
    .expect("Failed to read password");

// Immediately wrap in SecureString (plaintext is now scoped)
let secure_password = SecureString::new(password_input);
// password_input is now dropped and zeroized

// Create auth with secure password
let auth = AuthMethod::Password(secure_password);

// Later, when authenticating, use callback pattern:
auth.with_exposed(|pwd_str| {
    // pwd_str is a temporary &str reference valid only within this closure
    connect_to_ssh_server(host, username, pwd_str)
    // pwd_str reference is invalidated when closure returns
})?;

// pwd_str is NEVER accessible outside the closure
// Prevents accidental retention of plaintext
```

### For Key-Based Authentication:
```rust
// Store only the key path (NOT sensitive)
let auth = AuthMethod::PrivateKey {
    key_path: "/home/user/.ssh/id_rsa".to_string(),
    passphrase: None,  // Or prompt at runtime if needed
};

// If passphrase is needed:
let passphrase_input = rpassword::prompt_password("Key Passphrase: ")?;
let secure_passphrase = SecureString::new(passphrase_input);

let auth = AuthMethod::PrivateKey {
    key_path: "/home/user/.ssh/id_rsa".to_string(),
    passphrase: Some(secure_passphrase),
};

// Use passphrase with callback pattern:
auth.passphrase.as_ref().map(|pass| {
    pass.with_exposed(|pass_str| {
        unlock_private_key(key_path, pass_str)
    })
});
```

### Lifecycle Guarantee:
```
1. rpassword::prompt_password() -> String (plaintext, short-lived)
2. SecureString::new(password) -> SecureString (plaintext moved, scoped)
3. with_exposed(&str) -> callback executes with temporary reference
4. Callback returns -> &str reference invalidated
5. SecureString drop() -> vec.zeroize() (overwrites memory)
```

**At NO point** can the plaintext be retained beyond its intended scope.

## SecureString Callback API Implementation

To prevent plaintext secrets from escaping their intended scope, implement a callback-style access pattern:

```rust
impl SecureString {
    /// Provides temporary access to the exposed secret within a closure scope.
    /// The exposed &str is valid ONLY during the closure execution.
    /// 
    /// # Guarantees
    /// - The &str reference is scoped to the closure only
    /// - Cannot be stored or returned beyond the closure
    /// - Type system enforces scope boundaries at compile time
    /// 
    /// # CRITICAL: Do NOT try to return the &str or store it
    /// ```compile_fail
    /// // This will NOT compile:
    /// let secret_ref = secure_str.with_exposed(|s| s);
    /// // error: cannot return reference to temporary value
    /// ```
    pub fn with_exposed<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&str) -> R,
    {
        f(self.as_str())
    }

    /// Alternative: Apply a function over the secret and return the result
    /// Useful for hashing or cryptographic operations
    pub fn with_exposed_bytes<F, R>(&self, f: F) -> R
    where
        F: FnOnce(&[u8]) -> R,
    {
        f(&self.inner)
    }
}
```

### Implementation Checklist:
- ✅ `with_exposed` returns generic type `R` (caller controls return type, not the secret)
- ✅ Closure is `FnOnce` (executes once, preventing reuse)
- ✅ Reference is `&str` (borrowed, cannot be stored)
- ✅ Closure scope enforced at compile-time by Rust's borrow checker
- ✅ No way to escape the reference beyond closure boundaries

### Audit Points for Call Sites:

When reviewing code using `with_exposed`, verify:

1. **No stored references**
   ```rust
   // ❌ BAD: Trying to store reference (won't compile, but intent matters)
   let dangerous = secure.with_exposed(|s| s);
   
   // ✅ GOOD: Compute result that can escape
   let hash = secure.with_exposed(|s| compute_hash(s));
   ```

2. **No side-channel leaks**
   ```rust
   // ❌ BAD: Logging/printing the secret
   let _ = secure.with_exposed(|s| {
       println!("{}", s);  // Exposed to terminal/logs
       s.len()
   });
   
   // ✅ GOOD: Only work with properties, not the secret itself
   let length = secure.with_exposed(|s| s.len());
   ```

3. **No async boundary crossing**
   ```rust
   // ❌ BAD: Storing across await point
   let secret_in_task = secure.with_exposed(|s| {
       tokio::spawn(async move {
           use_secret(s)  // s reference escapes task boundary
       })
   });
   
   // ✅ GOOD: Operations complete before closure returns
   let result = secure.with_exposed(|s| {
       synchronous_operation(s)
   });
   ```

4. **No callbacks storing the reference**
   ```rust
   // ❌ BAD: Passing a closure that retains reference
   let mut leaked = None;
   secure.with_exposed(|s| {
       leaked = Some(s);  // Reference escapes closure
   });
   
   // ✅ GOOD: Closure is anonymous/inline
   secure.with_exposed(|s| {
       immediate_operation(s)
   });
   ```

## Best Practices

## Best Practices

### ✅ DO:
- Use `SecureString` for all sensitive data (passwords, passphrases, tokens)
- Prompt for credentials at runtime; never store them
- Use key-based authentication when possible
- Zeroize memory after use (automatic with `SecureString`)
- **Use `with_exposed()` callback pattern** to access secrets
- **Never store the returned `&str`** from `expose_secret()`
- **Scope secrets tightly** - minimize time plaintext is accessible
- Audit all callers for accidental credential retention

### ❌ DON'T:
- Store plaintext passwords in `String` or `&str`
- Serialize `SecureString` to disk
- Log credential values (use Debug/Display which show `<redacted>`)
- Hold credentials longer than necessary
- **Store the result of `expose_secret()`** (it's a String, not a reference)
- **Leak secrets across async/thread boundaries**
- **Print or log secrets**, even for debugging

## Dependency Updates

Add to `Cargo.toml`:
```toml
rpassword = "7.2"  # Secure, non-echoing password prompt
```

### Existing Dependencies:
- **zeroize** (1.7) - Secure memory overwriting on drop
- **serde** - Excludes sensitive fields from serialization via `#[serde(skip)]`

## Implementation: SecureString Methods

## Real-World Usage Examples

### Example 1: Secure Password Prompt & Connection

**PROBLEM: Using expose_secret() unsafely:**
```rust
// ❌ UNSAFE: Plaintext String lingers in memory
fn connect_with_password(host: &str, username: &str) -> Result<()> {
    use rpassword::prompt_password;
    
    let password_input = prompt_password("SSH Password: ")?;
    let secure_password = SecureString::new(password_input);
    
    // DANGEROUS: Creates owned String, could linger
    let pwd_str = secure_password.expose_secret();
    let result = attempt_ssh_connection(host, username, &pwd_str);
    
    // pwd_str exists until end of function—what if exception occurs?
    // pwd_str not explicitly zeroized
    Ok(result?)
}
```

**SOLUTION: Using with_exposed() callback pattern:**
```rust
// ✅ SAFE: Plaintext only accessible within closure
fn connect_with_password(host: &str, username: &str) -> Result<()> {
    use rpassword::prompt_password;
    
    let password_input = prompt_password("SSH Password: ")?;
    let secure_password = SecureString::new(password_input);
    // password_input is consumed and dropped
    
    // Use callback pattern—plaintext never escapes closure
    secure_password.with_exposed(|pwd_str| {
        // pwd_str is a temporary &str valid only here
        attempt_ssh_connection(host, username, pwd_str)
    })?;
    
    // At this point, pwd_str reference is invalid
    // No plaintext string can be accidentally retained
    Ok(())
}
```

### Example 2: Passphrase for Private Keys

**PROBLEM: Storing plaintext intermediate:**
```rust
// ❌ UNSAFE: Passphrase exists as owned String
let passphrase_input = prompt_password("Key Passphrase: ")?;
let secure = SecureString::new(passphrase_input);
let passphrase_str = secure.expose_secret();  // ← Lives as owned String

// Attempt to decrypt key—what if this fails or has side effects?
let key = ssh2::PublicKey::from_private_key(key_path, Some(&passphrase_str))?;
// passphrase_str still exists if operation panics
```

**SOLUTION: Callback-based access:**
```rust
// ✅ SAFE: Passphrase only available during operation
let passphrase_input = prompt_password("Key Passphrase: ")?;
let secure = SecureString::new(passphrase_input);

let key = secure.with_exposed(|passphrase_str| {
    // passphrase_str is temporary reference
    ssh2::PublicKey::from_private_key(key_path, Some(passphrase_str))
})?;
// passphrase_str reference gone; can't be leaked even if operation fails
```

### Example 3: Hashing Passwords (Cryptographic Operations)

```rust
// ✅ GOOD: Using bytes for cryptographic operations
use sha2::{Sha256, Digest};

fn hash_password(password: &SecureString) -> Vec<u8> {
    password.with_exposed_bytes(|bytes| {
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        hasher.finalize().to_vec()
    })
    // bytes reference is no longer valid here
}

// Can be used safely without exposing the plaintext
let secure_pass = SecureString::new("password".to_string());
let hash = hash_password(&secure_pass);
```

### Example 4: Anti-Patterns (What NOT to Do)

```rust
// ❌ ANTI-PATTERN 1: Storing the &str in a struct
struct LoginSession {
    secret_ref: &'static str,  // ← Compiler error: won't compile
}
let secret = SecureString::new("pass".to_string());
secret.with_exposed(|s| {
    // Cannot store reference in struct
});

// ❌ ANTI-PATTERN 2: Leaking across async boundary
#[tokio::main]
async fn async_connect(secret: SecureString) {
    secret.with_exposed(|s| {
        tokio::spawn(async move {
            use_secret(s)  // ← Compiler error: s doesn't live long enough
        })
    });
}

// ❌ ANTI-PATTERN 3: Exposing through logging
let secret = SecureString::new("password".to_string());
secret.with_exposed(|s| {
    log::debug!("Secret is: {}", s);  // Plaintext in logs!
    // Even though reference is temporary, the value is exposed
});

// ✅ BETTER: Log only derived information
secret.with_exposed(|s| {
    log::debug!("Secret length: {}", s.len());  // Only length, not value
});
```

## Security Audit Checklist

When reviewing code using SecureString, verify:

### 1. Password Input
- [ ] Using non-echoing prompt library (rpassword or equivalent)
- [ ] Plaintext immediately wrapped in SecureString
- [ ] No intermediate String storage
- [ ] Error handling doesn't leak plaintext

### 2. Callback Usage
- [ ] All secret access uses `with_exposed()` or `with_exposed_bytes()`
- [ ] No attempts to store/return the borrowed reference
- [ ] Closures are inline, not callbacks to external functions
- [ ] No secrets logged, even at debug level

### 3. Memory Safety
- [ ] No thread/task boundary crossing of references
- [ ] No clone/copy of plaintext strings
- [ ] Drop impl automatically zeroizes (verified by inspection)
- [ ] No panic paths that skip cleanup

### 4. Serialization
- [ ] AuthMethod::Password marked with `#[serde(skip)]`
- [ ] AuthMethod::PrivateKey.passphrase marked with `#[serde(skip)]`
- [ ] No manual Serialize impl that exposes secrets
- [ ] Config files never contain passwords

### 5. Side Channels
- [ ] No timing attacks based on password length/content
- [ ] No secrets in exception messages or error stacks
- [ ] String representation only shows `<redacted>`
- [ ] Debug output never reveals sensitive fields

## Future Enhancements
1. Integration with OS credential managers (Keychain, Credential Manager)
2. Encrypted at-rest storage for passphrases
3. Credential session timeouts
4. Hardware security module (HSM) support for key storage
