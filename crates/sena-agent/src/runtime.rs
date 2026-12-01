//! Agent runtime implementation.

use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, watch, RwLock};
use tokio::task::JoinHandle;
use sena_core::identity::*;
use sena_core::capability::{Capability, CapabilityProfile};
use sena_core::state::{AgentLocalState, InventoryState};
use sena_core::event::WorldPosition;
use sena_core::error::CoreError;
use sena_observability::ComponentLogger;
use crate::lifecycle::AgentLifecycle;
use crate::components::AgentComponents;
use crate::task_manager::TaskManager;
use crate::experience_recorder::ExperienceRecorder;

/// Agent runtime - the main controller for a single agent.
pub struct AgentRuntime {
    agent_id: AgentId,
    runtime_id: RuntimeId,
    server_id: ServerId,
    config: Arc<AgentRuntimeConfig>,
    lifecycle: AgentLifecycle,
    components: AgentComponents,
    task_manager: TaskManager,
    experience_recorder: ExperienceRecorder,
    state: Arc<RwLock<AgentLocalState>>,
    command_tx: mpsc::UnboundedSender<AgentCommand>,
    command_rx: Arc<RwLock<Option<mpsc::UnboundedReceiver<AgentCommand>>>>,
    shutdown_tx: watch::Sender<bool>,
    decision_loop_handle: Option<JoinHandle<()>>,
    perception_handle: Option<JoinHandle<()>>,
    logger: ComponentLogger,
}

/// Agent runtime configuration.
#[derive(Debug, Clone)]
pub struct AgentRuntimeConfig {
    pub decision_loop_interval: Duration,
    pub perception_update_interval: Duration,
    pub experience_batch_size: usize,
    pub experience_flush_interval: Duration,
    pub max_concurrent_tasks: usize,
    pub task_timeout_default: Duration,
    pub health_critical_threshold: f32,
    pub hunger_critical_threshold: f32,
    pub auto_reconnect: bool,
    pub max_reconnect_attempts: u32,
    pub reconnect_delay: Duration,
}

impl Default for AgentRuntimeConfig {
    fn default() -> Self {
        Self {
            decision_loop_interval: Duration::from_millis(100),
            perception_update_interval: Duration::from_millis(50),
            experience_batch_size: 100,
            experience_flush_interval: Duration::from_secs(5),
            max_concurrent_tasks: 3,
            task_timeout_default: Duration::from_secs(300),
            health_critical_threshold: 0.3,
            hunger_critical_threshold: 0.3,
            auto_reconnect: true,
            max_reconnect_attempts: 10,
            reconnect_delay: Duration::from_secs(5),
        }
    }
}

/// Commands sent to the agent runtime.
#[derive(Debug, Clone)]
pub enum AgentCommand {
    Start { server_address: String },
    Stop { graceful: bool },
    Suspend,
    Resume,
    AssignTask {
        task_id: TaskId,
        objective: String,
        priority: sena_core::identity::Priority,
        required_capabilities: Vec<Capability>,
        location: Option<WorldPosition>,
        deadline: Option<chrono::DateTime<chrono::Utc>>,
    },
    CancelTask { task_id: TaskId, reason: String },
    RequestHelp {
        help_type: sena_core::event::HelpType,
        description: String,
        location: WorldPosition,
        urgency: sena_core::event::Urgency,
        required_capabilities: Vec<Capability>,
    },
    OfferHelp { request_id: sena_core::identity::HelpRequestId },
    RequestHandoff { task_id: TaskId, target_agent: Option<AgentId>, reason: String },
    UpdateCapabilities { added: Vec<Capability>, removed: Vec<Capability> },
    ChangeRole { group_id: GroupId, role: sena_core::identity::AgentRole },
    SendMessage { target: sena_core::event::MessageTarget, message_type: sena_core::event::MessageType, payload: serde_json::Value },
    UpdateConfig { config: serde_json::Value },
    EmergencyStop { reason: String },
}

impl AgentRuntime {
    /// Create a new agent runtime.
    pub fn new(
        agent_id: AgentId,
        runtime_id: RuntimeId,
        server_id: ServerId,
        config: AgentRuntimeConfig,
        components: AgentComponents,
    ) -> Self {
        let (command_tx, command_rx) = mpsc::unbounded_channel();
        let (shutdown_tx, _) = watch::channel(false);

        let initial_state = AgentLocalState::new(agent_id, runtime_id, server_id);
        initial_state.capabilities = components.capabilities.clone();

        Self {
            agent_id,
            runtime_id,
            server_id,
            config: Arc::new(config),
            lifecycle: AgentLifecycle::new(),
            components,
            task_manager: TaskManager::new(),
            experience_recorder: ExperienceRecorder::new(),
            state: Arc::new(RwLock::new(initial_state)),
            command_tx,
            command_rx: Arc::new(RwLock::new(Some(command_rx))),
            shutdown_tx,
            decision_loop_handle: None,
            perception_handle: None,
            logger: ComponentLogger::new(&format!("agent-{}", agent_id)),
        }
    }

    /// Get the agent ID.
    pub fn agent_id(&self) -> AgentId {
        self.agent_id
    }

    /// Get the runtime ID.
    pub fn runtime_id(&self) -> RuntimeId {
        self.runtime_id
    }

    /// Get the server ID.
    pub fn server_id(&self) -> ServerId {
        self.server_id
    }

    /// Get the current lifecycle status.
    pub fn status(&self) -> sena_core::identity::AgentStatus {
        self.lifecycle.current_status()
    }

    /// Get a sender for commands.
    pub fn command_sender(&self) -> mpsc::UnboundedSender<AgentCommand> {
        self.command_tx.clone()
    }

    /// Get the current agent state.
    pub async fn state(&self) -> AgentLocalState {
        self.state.read().await.clone()
    }

    /// Start the agent runtime.
    pub async fn start(&mut self, server_address: String) -> Result<(), CoreError> {
        self.logger.info("Starting agent runtime", &[
            ("agent_id", &self.agent_id.to_string()),
            ("server", &server_address),
        ]);

        // Transition to initializing
        self.lifecycle.transition_to(sena_core::identity::AgentStatus::Initializing)?;

        // Initialize components
        self.components.initialize(&server_address).await?;

        // Transition to connecting
        self.lifecycle.transition_to(sena_core::identity::AgentStatus::Connecting)?;

        // Connect to server
        self.components.connect().await?;

        // Transition to connected
        self.lifecycle.transition_to(sena_core::identity::AgentStatus::Connected)?;

        // Start background tasks
        self.start_background_tasks().await?;

        // Transition to active
        self.lifecycle.transition_to(sena_core::identity::AgentStatus::Active)?;

        self.logger.info("Agent runtime started", &[
            ("agent_id", &self.agent_id.to_string()),
        ]);

        Ok(())
    }

    /// Stop the agent runtime.
    pub async fn stop(&mut self, graceful: bool) -> Result<(), CoreError> {
        self.logger.info("Stopping agent runtime", &[
            ("agent_id", &self.agent_id.to_string()),
            ("graceful", &graceful.to_string()),
        ]);

        self.lifecycle.transition_to(sena_core::identity::AgentStatus::Stopping)?;

        // Signal shutdown
        let _ = self.shutdown_tx.send(true);

        // Wait for background tasks
        if let Some(handle) = self.decision_loop_handle.take() {
            handle.abort();
        }
        if let Some(handle) = self.perception_handle.take() {
            handle.abort();
        }

        // Flush experience
        self.experience_recorder.flush().await;

        // Disconnect components
        self.components.disconnect().await?;

        self.lifecycle.transition_to(sena_core::identity::AgentStatus::Stopped)?;

        self.logger.info("Agent runtime stopped", &[
            ("agent_id", &self.agent_id.to_string()),
        ]);

        Ok(())
    }

    /// Start background processing tasks.
    async fn start_background_tasks(&mut self) -> Result<(), CoreError> {
        // Take the command receiver
        let command_rx = self.command_rx.write().await.take()
            .ok_or_else(|| CoreError::Internal("Command receiver already taken".to_string()))?;

        let shutdown_rx = self.shutdown_tx.subscribe();
        let state = self.state.clone();
        let task_manager = self.task_manager.clone();
        let components = self.components.clone();
        let experience_recorder = self.experience_recorder.clone();
        let config = self.config.clone();
        let logger = self.logger.clone();
        let agent_id = self.agent_id;

        // Decision loop
        let decision_loop_handle = tokio::spawn(async move {
            Self::decision_loop(
                agent_id,
                state,
                task_manager,
                components,
                experience_recorder,
                command_rx,
                shutdown_rx,
                config,
                logger,
            ).await;
        });

        self.decision_loop_handle = Some(decision_loop_handle);

        // Perception update loop
        let perception_state = self.state.clone();
        let perception_components = self.components.clone();
        let perception_config = self.config.clone();
        let perception_logger = self.logger.clone();

        let perception_handle = tokio::spawn(async move {
            Self::perception_loop(
                perception_state,
                perception_components,
                perception_config,
                perception_logger,
            ).await;
        });

        self.perception_handle = Some(perception_handle);

        Ok(())
    }

    /// Main decision loop.
    async fn decision_loop(
        agent_id: AgentId,
        state: Arc<RwLock<AgentLocalState>>,
        task_manager: TaskManager,
        components: AgentComponents,
        experience_recorder: ExperienceRecorder,
        mut command_rx: mpsc::UnboundedReceiver<AgentCommand>,
        mut shutdown_rx: watch::Receiver<bool>,
        config: Arc<AgentRuntimeConfig>,
        logger: ComponentLogger,
    ) {
        let mut interval = tokio::time::interval(config.decision_loop_interval);

        loop {
            tokio::select! {
                _ = interval.tick() => {
                    if *shutdown_rx.borrow() {
                        break;
                    }

                    if let Err(e) = Self::decision_tick(
                        agent_id,
                        &state,
                        &task_manager,
                        &components,
                        &experience_recorder,
                        &config,
                        &logger,
                    ).await {
                        logger.error("Decision loop error", &[("error", &e.to_string())]);
                    }
                }
                cmd = command_rx.recv() => {
                    if let Some(cmd) = cmd {
                        if let Err(e) = Self::handle_command(
                            agent_id,
                            &state,
                            &task_manager,
                            &components,
                            cmd,
                            &logger,
                        ).await {
                            logger.error("Command handling error", &[("error", &e.to_string())]);
                        }
                    } else {
                        break; // Channel closed
                    }
                }
                _ = shutdown_rx.changed() => {
                    if *shutdown_rx.borrow() {
                        break;
                    }
                }
            }
        }

        logger.info("Decision loop ended", &[("agent_id", &agent_id.to_string())]);
    }

    /// Single decision loop iteration.
    async fn decision_tick(
        agent_id: AgentId,
        state: &Arc<RwLock<AgentLocalState>>,
        task_manager: &TaskManager,
        components: &AgentComponents,
        experience_recorder: &ExperienceRecorder,
        config: &AgentRuntimeConfig,
        logger: &ComponentLogger,
    ) -> Result<(), CoreError> {
        // Update state from perception
        let mut state_guard = state.write().await;
        let perception = components.perceive().await?;
        state_guard.update_from_perception(perception);
        state_guard.last_update = chrono::Utc::now();
        state_guard.state_version += 1;
        drop(state_guard);

        // Check emergency/reflex conditions
        if let Some(reflex_action) = Self::check_reflexes(&state, components).await? {
            logger.debug("Reflex action triggered", &[("action", &reflex_action)]);
            components.execute_action(&reflex_action).await?;
            return Ok(());
        }

        // Get current task
        let task = task_manager.current_task().await;
        if task.is_none() {
            return Ok(()); // No task to process
        }

        // Retrieve relevant knowledge
        // TODO: Integrate with memory system

        // Generate candidate actions
        let candidates = Self::generate_candidates(&state, &task, components).await?;

        // Evaluate candidates
        let selected = Self::evaluate_candidates(&candidates, &state).await?;

        // Safety gate
        if let Some(action) = selected {
            let safety_result = components.safety_check(&action).await?;
            if !safety_result.passed {
                logger.warn("Action rejected by safety gate", &[
                    ("action", &action),
                    ("reason", &safety_result.rejection_reason.unwrap_or_default()),
                ]);
                return Ok(());
            }

            // Execute action
            let result = components.execute_action(&action).await?;

            // Record experience
            experience_recorder.record_action(
                agent_id,
                &action,
                &result,
            ).await?;

            // Update task progress
            task_manager.update_progress(&action, &result).await?;
        }

        Ok(())
    }

    /// Check for reflex/emergency conditions.
    async fn check_reflexes(
        state: &Arc<RwLock<AgentLocalState>>,
        components: &AgentComponents,
    ) -> Result<Option<String>, CoreError> {
        let state_guard = state.read().await;

        // Critical health
        if state_guard.health / state_guard.max_health < config.health_critical_threshold {
            return Ok(Some("emergency_heal".to_string()));
        }

        // Critical hunger
        if state_guard.hunger / state_guard.max_hunger < config.hunger_critical_threshold {
            return Ok(Some("emergency_eat".to_string()));
        }

        // Immediate threat
        if state_guard.threat_level >= sena_core::state::ThreatLevel::Critical {
            return Ok(Some("emergency_retreat".to_string()));
        }

        Ok(None)
    }

    /// Generate candidate actions.
    async fn generate_candidates(
        state: &Arc<RwLock<AgentLocalState>>,
        task: &Option<sena_core::state::GroupTaskState>,
        components: &AgentComponents,
    ) -> Result<Vec<String>, CoreError> {
        // TODO: Integrate with decision engine
        Ok(vec!["continue_task".to_string()])
    }

    /// Evaluate candidates and select best.
    async fn evaluate_candidates(
        candidates: &[String],
        state: &Arc<RwLock<AgentLocalState>>,
    ) -> Result<Option<String>, CoreError> {
        // TODO: Integrate with utility AI
        candidates.first().cloned()
    }

    /// Handle a command.
    async fn handle_command(
        agent_id: AgentId,
        state: &Arc<RwLock<AgentLocalState>>,
        task_manager: &TaskManager,
        components: &AgentComponents,
        command: AgentCommand,
        logger: &ComponentLogger,
    ) -> Result<(), CoreError> {
        match command {
            AgentCommand::AssignTask { task_id, objective, priority, required_capabilities, location, deadline } => {
                logger.info("Task assigned", &[
                    ("task_id", &task_id.to_string()),
                    ("objective", &objective),
                ]);
                task_manager.assign_task(task_id, objective, priority, required_capabilities, location, deadline).await?;
            }
            AgentCommand::CancelTask { task_id, reason } => {
                logger.info("Task cancelled", &[
                    ("task_id", &task_id.to_string()),
                    ("reason", &reason),
                ]);
                task_manager.cancel_task(&task_id, reason).await?;
            }
            AgentCommand::RequestHelp { .. } => {
                // TODO: Implement help request
            }
            AgentCommand::OfferHelp { .. } => {
                // TODO: Implement help offer
            }
            AgentCommand::RequestHandoff { .. } => {
                // TODO: Implement handoff request
            }
            AgentCommand::UpdateCapabilities { added, removed } => {
                let mut state_guard = state.write().await;
                for cap in added {
                    state_guard.capabilities.set(cap, sena_core::capability::Proficiency::new(50));
                }
                for cap in removed {
                    state_guard.capabilities.remove(&cap);
                }
            }
            AgentCommand::EmergencyStop { reason } => {
                logger.warn("Emergency stop", &[("reason", &reason)]);
                // Trigger immediate safety stop
            }
            _ => {}
        }
        Ok(())
    }

    /// Perception update loop.
    async fn perception_loop(
        state: Arc<RwLock<AgentLocalState>>,
        components: AgentComponents,
        config: Arc<AgentRuntimeConfig>,
        logger: ComponentLogger,
    ) {
        let mut interval = tokio::time::interval(config.perception_update_interval);

        loop {
            interval.tick().await;

            if let Ok(perception) = components.perceive().await {
                let mut state_guard = state.write().await;
                state_guard.update_from_perception(perception);
            }
        }
    }
}

/// Trait for agent components.
pub trait AgentComponents: Send + Sync + Clone {
    async fn initialize(&self, server_address: &str) -> Result<(), CoreError>;
    async fn connect(&self) -> Result<(), CoreError>;
    async fn disconnect(&self) -> Result<(), CoreError>;
    async fn perceive(&self) -> Result<PerceptionData, CoreError>;
    async fn execute_action(&self, action: &str) -> Result<ActionResult, CoreError>;
    async fn safety_check(&self, action: &str) -> Result<SafetyResult, CoreError>;
}

/// Perception data from the client.
#[derive(Debug, Clone)]
pub struct PerceptionData {
    pub position: WorldPosition,
    pub rotation: (f32, f32),
    pub health: f32,
    pub hunger: f32,
    pub inventory: InventoryState,
    pub nearby_entities: Vec<EntitySnapshot>,
    pub nearby_blocks: Vec<BlockSnapshot>,
}

/// Entity snapshot.
#[derive(Debug, Clone)]
pub struct EntitySnapshot {
    pub entity_id: u32,
    pub entity_type: String,
    pub position: WorldPosition,
    pub health: Option<f32>,
    pub is_hostile: bool,
}

/// Block snapshot.
#[derive(Debug, Clone)]
pub struct BlockSnapshot {
    pub position: WorldPosition,
    pub block_type: String,
    pub is_solid: bool,
}

/// Action result.
#[derive(Debug, Clone)]
pub struct ActionResult {
    pub success: bool,
    pub message: String,
    pub state_changes: Vec<StateChange>,
}

/// State change.
#[derive(Debug, Clone)]
pub struct StateChange {
    pub property: String,
    pub old_value: serde_json::Value,
    pub new_value: serde_json::Value,
}

/// Safety check result.
#[derive(Debug, Clone)]
pub struct SafetyResult {
    pub passed: bool,
    pub rejection_reason: Option<String>,
}