use anyhow::Result;
use std::sync::Arc;
use tokio::sync::Mutex;

pub mod client;
pub use client::SSHClient;

#[derive(Clone)]
pub struct SSHManager {
    clients: Arc<Mutex<Vec<SSHClient>>>,
}

impl SSHManager {
    pub fn new() -> Self {
        Self {
            clients: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub async fn connect(&self, host: &str, port: u16, username: &str) -> Result<SSHClient> {
        let client = SSHClient::connect(host, port, username).await?;
        self.clients.lock().await.push(client.clone());
        Ok(client)
    }

    pub async fn list_connections(&self) -> Result<Vec<SSHClient>> {
        Ok(self.clients.lock().await.clone())
    }

    pub async fn disconnect(&self, client_id: usize) -> Result<()> {
        let mut clients = self.clients.lock().await;
        if client_id < clients.len() {
            // Cleanup can be added here
            clients.remove(client_id);
        }
        Ok(())
    }
}

impl Default for SSHManager {
    fn default() -> Self {
        Self::new()
    }
}
