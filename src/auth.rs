/// Authentication — PIN-based pairing and token management.
use rand::Rng;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

use crate::config::PIN_LENGTH;

#[derive(Clone)]
pub struct AuthManager {
    inner: Arc<RwLock<AuthInner>>,
}

struct AuthInner {
    current_pin: String,
    tokens: HashMap<String, Instant>,
    token_lifetime: Duration,
}

impl AuthManager {
    pub fn new(token_lifetime_hours: u64) -> Self {
        let pin = generate_pin();
        Self {
            inner: Arc::new(RwLock::new(AuthInner {
                current_pin: pin,
                tokens: HashMap::new(),
                token_lifetime: Duration::from_secs(token_lifetime_hours * 3600),
            })),
        }
    }

    /// Get the current PIN (displayed on the PC).
    pub async fn get_pin(&self) -> String {
        self.inner.read().await.current_pin.clone()
    }

    /// Regenerate the PIN.
    pub async fn refresh_pin(&self) -> String {
        let mut inner = self.inner.write().await;
        inner.current_pin = generate_pin();
        inner.current_pin.clone()
    }

    /// Verify a PIN and return a session token if correct.
    pub async fn verify_pin(&self, pin: &str) -> Option<String> {
        let mut inner = self.inner.write().await;
        if pin == inner.current_pin {
            let token = uuid::Uuid::new_v4().to_string();
            inner.tokens.insert(token.clone(), Instant::now());
            // Regenerate PIN after successful use
            inner.current_pin = generate_pin();
            Some(token)
        } else {
            None
        }
    }

    /// Check if a token is valid.
    pub async fn validate_token(&self, token: &str) -> bool {
        let inner = self.inner.read().await;
        if let Some(created) = inner.tokens.get(token) {
            created.elapsed() < inner.token_lifetime
        } else {
            false
        }
    }

    /// Remove expired tokens.
    pub async fn cleanup(&self) {
        let mut inner = self.inner.write().await;
        let lifetime = inner.token_lifetime;
        inner.tokens.retain(|_, created| created.elapsed() < lifetime);
    }
}

fn generate_pin() -> String {
    let mut rng = rand::thread_rng();
    (0..PIN_LENGTH)
        .map(|_| rng.gen_range(0..10).to_string())
        .collect()
}
