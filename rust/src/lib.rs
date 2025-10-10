//! # cratepulse
//!
//! Rust SDK for libpulse - devtools monitoring and observability platform.
//!
//! ## Features
//!
//! - Lightweight metric collection
//! - Performance monitoring
//! - Custom event tracking
//! - Async/sync support
//!
//! ## Quick Start
//!
//! ```rust
//! use cratepulse::{Client, Event, EventType};
//!
//! let client = Client::new("your-project-id");
//! 
//! let event = Event::new(EventType::Custom("build_completed".to_string()))
//!     .with_metadata("duration_ms", "1234")
//!     .with_metadata("status", "success");
//!
//! // Sync usage
//! client.track(event);
//! ```

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// Main client for interacting with libpulse backend
#[derive(Debug, Clone)]
pub struct Client {
    project_id: String,
    endpoint: String,
    enabled: bool,
}

impl Client {
    /// Create a new libpulse client
    ///
    /// # Arguments
    ///
    /// * `project_id` - Your libpulse project identifier
    ///
    /// # Example
    ///
    /// ```
    /// use cratepulse::Client;
    /// let client = Client::new("my-project");
    /// ```
    pub fn new(project_id: impl Into<String>) -> Self {
        Self {
            project_id: project_id.into(),
            endpoint: "https://api.libpulse.dev".to_string(),
            enabled: true,
        }
    }

    /// Create a client with custom endpoint
    pub fn with_endpoint(mut self, endpoint: impl Into<String>) -> Self {
        self.endpoint = endpoint.into();
        self
    }

    /// Enable or disable event tracking
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Track an event synchronously
    pub fn track(&self, event: Event) {
        if !self.enabled {
            return;
        }
        // In the initial version, we'll just log events
        // Future versions will send to backend
        #[cfg(debug_assertions)]
        eprintln!("[libpulse] Event tracked: {:?}", event);
    }

    /// Get the project ID
    pub fn project_id(&self) -> &str {
        &self.project_id
    }
}

/// Event types that can be tracked
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EventType {
    /// Build started
    BuildStart,
    /// Build completed
    BuildComplete,
    /// Test execution
    TestRun,
    /// Deployment event
    Deploy,
    /// Error occurred
    Error,
    /// Custom event type
    Custom(String),
}

/// An event to be tracked
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    #[serde(rename = "type")]
    event_type: EventType,
    timestamp: u64,
    metadata: HashMap<String, String>,
}

impl Event {
    /// Create a new event
    pub fn new(event_type: EventType) -> Self {
        Self {
            event_type,
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            metadata: HashMap::new(),
        }
    }

    /// Add metadata to the event
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }

    /// Get event type
    pub fn event_type(&self) -> &EventType {
        &self.event_type
    }

    /// Get timestamp
    pub fn timestamp(&self) -> u64 {
        self.timestamp
    }

    /// Get metadata
    pub fn metadata(&self) -> &HashMap<String, String> {
        &self.metadata
    }
}

/// Async client implementation
#[cfg(feature = "async")]
pub mod async_client {
    use super::*;

    impl Client {
        /// Track an event asynchronously
        pub async fn track_async(&self, event: Event) {
            if !self.enabled {
                return;
            }
            // Future implementation will use reqwest to send to backend
            #[cfg(debug_assertions)]
            eprintln!("[libpulse] Async event tracked: {:?}", event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = Client::new("test-project");
        assert_eq!(client.project_id(), "test-project");
    }

    #[test]
    fn test_event_creation() {
        let event = Event::new(EventType::BuildStart)
            .with_metadata("version", "1.0.0")
            .with_metadata("target", "x86_64-unknown-linux-gnu");

        assert_eq!(event.metadata().len(), 2);
        assert_eq!(event.metadata().get("version"), Some(&"1.0.0".to_string()));
    }

    #[test]
    fn test_track_event() {
        let client = Client::new("test");
        let event = Event::new(EventType::Custom("test_event".to_string()));
        client.track(event);
    }

    #[cfg(feature = "async")]
    #[tokio::test]
    async fn test_async_track() {
        let client = Client::new("test");
        let event = Event::new(EventType::Deploy);
        client.track_async(event).await;
    }
}