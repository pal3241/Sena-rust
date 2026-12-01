//! Message priority handling.

use sena_core::group_communication::message::MessagePriority;

/// Priority queue for messages.
pub struct PriorityQueue {
    queues: std::collections::HashMap<MessagePriority, Vec<PrioritizedMessage>>,
}

/// Prioritized message.
#[derive(Debug, Clone)]
pub struct PrioritizedMessage {
    pub priority: MessagePriority,
    pub message: sena_core::group_communication::message::GroupMessage,
    pub enqueued_at: chrono::DateTime<chrono::Utc>,
}

impl PriorityQueue {
    pub fn new() -> Self {
        let mut queues = std::collections::HashMap::new();
        queues.insert(MessagePriority::Critical, Vec::new());
        queues.insert(MessagePriority::High, Vec::new());
        queues.insert(MessagePriority::Normal, Vec::new());
        queues.insert(MessagePriority::Low, Vec::new());
        Self { queues }
    }

    /// Enqueue message.
    pub fn enqueue(&mut self, message: PrioritizedMessage) {
        self.queues.entry(message.priority).or_default().push(message);
    }

    /// Dequeue highest priority message.
    pub fn dequeue(&mut self) -> Option<PrioritizedMessage> {
        for priority in [MessagePriority::Critical, MessagePriority::High, MessagePriority::Normal, MessagePriority::Low] {
            if let Some(queue) = self.queues.get_mut(&priority) {
                if let Some(msg) = queue.pop() {
                    return Some(msg);
                }
            }
        }
        None
    }

    /// Peek at highest priority message.
    pub fn peek(&self) -> Option<&PrioritizedMessage> {
        for priority in [MessagePriority::Critical, MessagePriority::High, MessagePriority::Normal, MessagePriority::Low] {
            if let Some(queue) = self.queues.get(&priority) {
                if let Some(msg) = queue.last() {
                    return Some(msg);
                }
            }
        }
        None
    }

    /// Get queue length for priority.
    pub fn len(&self, priority: MessagePriority) -> usize {
        self.queues.get(&priority).map(|q| q.len()).unwrap_or(0)
    }

    /// Total queue length.
    pub fn total_len(&self) -> usize {
        self.queues.values().map(|q| q.len()).sum()
    }
}

impl Default for PriorityQueue {
    fn default() -> Self {
        Self::new()
    }
}

/// Priority-based message processor.
pub struct PriorityProcessor {
    queue: PriorityQueue,
    processing: bool,
}

impl PriorityProcessor {
    pub fn new() -> Self {
        Self {
            queue: PriorityQueue::new(),
            processing: false,
        }
    }

    /// Submit message for processing.
    pub fn submit(&mut self, message: sena_core::group_communication::message::GroupMessage) {
        let prioritized = PrioritizedMessage {
            priority: message.priority,
            message,
            enqueued_at: chrono::Utc::now(),
        };
        self.queue.enqueue(prioritized);
    }

    /// Process next message.
    pub fn process_next(&mut self) -> Option<sena_core::group_communication::message::GroupMessage> {
        self.queue.dequeue().map(|p| p.message)
    }

    /// Check if processing.
    pub fn is_processing(&self) -> bool {
        self.processing
    }

    /// Set processing state.
    pub fn set_processing(&mut self, processing: bool) {
        self.processing = processing;
    }
}

impl Default for PriorityProcessor {
    fn default() -> Self {
        Self::new()
    }
}