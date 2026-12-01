//! Token budget management.

use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::RwLock;
use std::collections::VecDeque;

/// Token budget for rate limiting AI usage.
pub struct TokenBudget {
    limit_per_minute: u32,
    usage: Arc<RwLock<VecDeque<(Instant, u32)>>>,
    total_used: Arc<RwLock<u64>>,
    total_limit: Arc<RwLock<Option<u64>>>,
}

impl TokenBudget {
    pub fn new(limit_per_minute: u32) -> Self {
        Self {
            limit_per_minute,
            usage: Arc::new(RwLock::new(VecDeque::new())),
            total_used: Arc::new(RwLock::new(0)),
            total_limit: Arc::new(RwLock::new(None)),
        }
    }

    pub fn with_total_limit(mut self, limit: u64) -> Self {
        *self.total_limit.write() = Some(limit);
        self
    }

    /// Try to consume tokens from budget.
    pub async fn try_consume(&self, tokens: u32) -> bool {
        let now = std::time::Instant::now();
        let cutoff = now - std::time::Duration::from_secs(60);

        let mut usage = self.usage.write();
        
        // Clean old entries
        while let Some((time, _)) = usage.front() {
            if *time < cutoff {
                usage.pop_front();
            } else {
                break;
            }
        }

        // Calculate current usage
        let current_usage: u32 = usage.iter().map(|(_, t)| *t).sum();
        
        if current_usage + tokens > self.limit_per_minute {
            return false;
        }

        usage.push_back((now, tokens));
        *self.total_used.write() += tokens as u64;
        true
    }

    /// Consume tokens (blocking until available).
    pub async fn consume(&self, tokens: u32) {
        loop {
            if self.try_consume(tokens).await {
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        }
    }

    /// Get current usage per minute.
    pub fn current_usage(&self) -> u32 {
        let cutoff = std::time::Instant::now() - std::time::Duration::from_secs(60);
        self.usage.read()
            .iter()
            .filter(|(t, _)| *t > cutoff)
            .map(|(_, tokens)| *tokens)
            .sum()
    }

    /// Get remaining tokens this minute.
    pub fn remaining(&self) -> u32 {
        self.limit_per_minute.saturating_sub(self.current_usage())
    }

    /// Get total tokens used.
    pub fn total_used(&self) -> u64 {
        *self.total_used.read()
    }

    /// Set total limit.
    pub fn set_total_limit(&self, limit: u64) {
        *self.total_limit.write() = Some(limit);
    }

    /// Check if total limit exceeded.
    pub fn is_total_limit_exceeded(&self) -> bool {
        if let Some(limit) = *self.total_limit.read() {
            *self.total_used.read() >= limit
        } else {
            false
        }
    }

    /// Reset budget.
    pub fn reset(&self) {
        self.usage.write().clear();
        *self.total_used.write() = 0;
    }

    /// Get usage percentage.
    pub fn usage_percentage(&self) -> f32 {
        self.current_usage() as f32 / self.limit_per_minute as f32 * 100.0
    }
}