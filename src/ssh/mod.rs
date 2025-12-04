use anyhow::Result;
use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::Mutex;
use zeroize::Zeroizing;

pub mod client;
pub use client::SSHClient;

/// Stable unique identifier for SSH clients
/// Remains valid across disconnections of other clients (unlike Vec indices)
pub type ClientId = usize;

#[derive(Clone)]
pub struct SSHManager {
    /// HashMap provides stable IDs independent of other client operations
    clients: Arc<Mutex<HashMap<ClientId, SSHClient>>>,
    /// Counter for assigning unique, monotonically increasing IDs
    next_id: Arc<Mutex<ClientId>>,
}

impl SSHManager {
    pub fn new() -> Self {
        Self {
            clients: Arc::new(Mutex::new(HashMap::new())),
            next_id: Arc::new(Mutex::new(0)),
        }
    }

    pub async fn connect(
        &self,
        host: &str,
        port: u16,
        username: &str,
        password: Option<&str>,
        private_key_path: Option<&str>,
    ) -> Result<(ClientId, SSHClient)> {
        // Convert password reference to Zeroizing<String> to ensure secure memory handling
        let password_zeroizing = password.map(|p| Zeroizing::new(p.to_string()));
        let client = SSHClient::connect(host, port, username, password_zeroizing, private_key_path)?;
        
        // Acquire lock and compute next ID with overflow protection
        let mut next_id_guard = self.next_id.lock().await;
        let client_id = *next_id_guard;
        let new_id = client_id.checked_add(1).ok_or_else(|| {
            anyhow::anyhow!("Client ID counter overflow: maximum number of connections ({}) exceeded", ClientId::MAX)
        })?;
        *next_id_guard = new_id;
        drop(next_id_guard);

        self.clients.lock().await.insert(client_id, client.clone());
        Ok((client_id, client))
    }

    pub async fn list_connections(&self) -> Result<Vec<(ClientId, SSHClient)>> {
        let clients = self.clients.lock().await;
        Ok(clients
            .iter()
            .map(|(&id, client)| (id, client.clone()))
            .collect())
    }

    pub async fn disconnect(&self, client_id: ClientId) -> Result<()> {
        let mut clients = self.clients.lock().await;
        if let Some(mut client) = clients.remove(&client_id) {
            drop(clients); // Release lock before cleanup
            client.close().await?; // Explicit cleanup
            Ok(())
        } else {
            Err(anyhow::anyhow!("Client ID {} not found", client_id))
        }
    }
}

impl Default for SSHManager {
    fn default() -> Self {
        Self::new()
    }
}
