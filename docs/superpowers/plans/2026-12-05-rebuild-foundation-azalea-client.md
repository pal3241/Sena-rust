# Sena Foundation + Azalea Client Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rebuild the foundation crates and a real Azalea-backed Minecraft client with the mandatory action/safety path, producing a workspace that compiles and tests on the installed nightly toolchain.

**Architecture:** Clean-slate rebuild of all 39 current workspace members. Only `sena-client` depends on Azalea; everything else uses the `MinecraftClientAdapter` trait in `sena-core`. Actions flow through planner → safety gate → scheduler → executor → adapter. This is Plan 1 of N; later plans cover agent runtime, intelligence, group/hive, memory, gameplay, and release.

**Tech Stack:** Rust (edition 2021, Azalea crate requires edition 2024 only inside the dependency), nightly `1.100.0`, Tokio, Serde, `sqlx` SQLite, `tracing`, Azalea `0.16.0` (Minecraft 26.1).

**Spec:** `docs/superpowers/specs/2026-12-05-sena-rebuild-design.md`

## Global Constraints

- Workspace members: exactly the 39 crates currently listed in the root `Cargo.toml`. Do not add or remove members in this plan.
- All cargo commands run through `scripts/cargo-nightly` (puts `/data/data/com.termux/files/usr/opt/rust-nightly/bin` first on `PATH`).
- Azalea is a dependency of `sena-client` only. No other crate may import `azalea`.
- Every world-affecting action passes through `sena-safety`; no bypass path.
- A failed real action must never be reported as a simulated success.
- Every task ends with `cargo fmt --check`, `cargo check`, and `cargo test` for the affected crates, plus a commit.
- Do not mark a gate PASS without the command output.

## Review Focus

- **Azalea on Android:** a compile or link failure on `aarch64-linux-android` stops the rebuild; do not paper over it with a stub.
- **Connect/reconnect races:** a command issued while `connection_state` is not `Ready` must fail, not queue forever.
- **Stale observations:** after reconnect, old position/inventory/entity data must be marked stale until refreshed.
- **Action terminal states:** `Succeeded`, `Failed`, `Cancelled`, `TimedOut`, `Rejected`, and `Interrupted` never return to `Running`.
- **Safety bypass:** modules, AI providers, and tests must not construct an executor that skips the gate.

---

### Task 0: Workspace bootstrap, nightly wrapper, Azalea feasibility gate

**Files:**
- Modify: `Cargo.toml`
- Create: `scripts/cargo-nightly`
- Create: `crates/<name>/Cargo.toml` and `crates/<name>/src/lib.rs` for all 39 members
- Create: `.gitignore` entries for `target/`

**Interfaces:**
- Produces: `scripts/cargo-nightly` accepting the same arguments as `cargo`.
- Produces: a workspace where `scripts/cargo-nightly check --workspace` succeeds with stub crates.

- [ ] **Step 1: Confirm the Azalea spike**

Run: `tail -30 /data/data/com.termux/files/usr/tmp/opencode/azalea-spike.log`
Expected: `Finished` line. If the spike failed, stop and report the exact error before deleting any crate.

- [ ] **Step 2: Remove the old crate tree**

Run: `git rm -r crates`
Expected: the backup branch `backup/pre-rebuild-2026-12-05` still contains the old code.

- [ ] **Step 3: Create the 39 crate skeletons**

Use the exact member list from the backup branch's root `Cargo.toml`. Each `Cargo.toml` uses `version.workspace = true`, `edition.workspace = true`, `license.workspace = true`; each `src/lib.rs` contains a crate-level doc comment. No inter-crate dependencies yet.

- [ ] **Step 4: Add the nightly wrapper**

`scripts/cargo-nightly`:

```bash
#!/usr/bin/env bash
set -euo pipefail
export PATH="/data/data/com.termux/files/usr/opt/rust-nightly/bin:$PATH"
exec cargo "$@"
```

- [ ] **Step 5: Verify**

Run: `chmod +x scripts/cargo-nightly && scripts/cargo-nightly check --workspace`
Expected: PASS for all 39 stub crates.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml scripts/cargo-nightly crates
git commit -m "build: bootstrap clean-slate workspace with nightly wrapper"
```

---

### Task 1: `sena-core` identity, errors, capabilities, state

**Files:**
- Create: `crates/sena-core/src/lib.rs`, `identity.rs`, `error.rs`, `capability.rs`, `state.rs`, `event.rs`
- Test: inline `#[cfg(test)]` modules

**Interfaces:**
- Produces: `AgentId`, `GroupId`, `TaskId`, `ActionId`, `ModuleId`, `TraceId` UUID newtypes with `new()`, `from_uuid()`, `as_uuid()`, `Display`.
- Produces: `CoreError` with `InvalidInput`, `NotFound`, `Conflict`, `PolicyRejected`, `CapabilityMissing`, `Client`, `Storage`, `Serialization`, `NotImplemented`, `Internal`.
- Produces: `Capability` (string-backed enum) and `CapabilitySet` with `contains`/`insert`.
- Produces: `WorldPosition { x: f64, y: f64, z: f64, dimension: Dimension }`, `BlockPosition { x: i32, y: i32, z: i32 }`, `ItemIdentifier(String)`, `Dimension::{Overworld, Nether, End, Custom(String)}`.
- Produces: `AgentState`, `InventoryState`, `EquipmentState`, `HealthState` with safe defaults.

- [ ] **Step 1: Write failing tests** for ID roundtrip/Display, capability set membership, and default agent state.
- [ ] **Step 2: Run tests to verify they fail** with `scripts/cargo-nightly test -p sena-core`.
- [ ] **Step 3: Implement the types.**
- [ ] **Step 4: Run tests to verify they pass.**
- [ ] **Step 5: Commit** `feat(core): add identity, errors, capabilities, and state contracts`.

---

### Task 2: `sena-core` action and client contracts

**Files:**
- Create: `crates/sena-core/src/action.rs`, `client.rs`
- Modify: `crates/sena-core/src/lib.rs`

**Interfaces:**
- Produces: `ActionStatus` with `is_terminal()`; `ActionRequest`, `ActionPlan`, `ActionStep`, `ActionResult`, `ResourceClaim`, `Evidence`, `RiskLevel`, `Priority`, `FailurePolicy`.
- Produces: `MinecraftClientAdapter` async trait exactly as in the design doc.
- Produces: `ClientConfig`, `ConnectionState`, `ConnectionInfo`, `ClientCommand`, `ClientCommandResult`, `ClientError`, `WorldObservation`, `EntityObservation`, `BlockObservation`.
- Produces: `ClientCommand` variants: `Chat`, `MoveTo`, `MineBlock`, `AttackEntity`, `InteractEntity`, `UseItem`, `DropItem`, `Stop`.

- [ ] **Step 1: Write failing tests** proving terminal states cannot transition back to `Running` and that `ClientCommand` roundtrips through serde.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement the contracts.**
- [ ] **Step 4: Run tests to verify they pass.**
- [ ] **Step 5: Commit** `feat(core): add action lifecycle and client adapter contracts`.

---

### Task 3: `sena-protocol` envelopes and serialization

**Files:**
- Create: `crates/sena-protocol/src/lib.rs`, `envelope.rs`, `event.rs`, `command.rs`, `serialization.rs`, `validation.rs`

**Interfaces:**
- Consumes: `sena-core` IDs and `CoreError`.
- Produces: `MessageEnvelope { message_id: Uuid, correlation_id: Option<Uuid>, schema_version: SchemaVersion, kind: MessageKind, payload: serde_json::Value }`.
- Produces: `EventMessage`, `CommandMessage`, `SchemaVersion` with `CURRENT`.
- Produces: `encode<T: Serialize>(&T) -> Result<Vec<u8>, CoreError>` and `decode<T: DeserializeOwned>(&[u8]) -> Result<T, CoreError>` using JSON.
- Produces: `validate_envelope(&MessageEnvelope) -> Result<(), CoreError>` rejecting unknown future schema versions.

- [ ] **Step 1: Write failing tests** for envelope roundtrip, future-version rejection, and missing correlation ID on a response message.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement the protocol.**
- [ ] **Step 4: Run tests to verify they pass.**
- [ ] **Step 5: Commit** `feat(protocol): add message envelopes, serialization, and validation`.

---

### Task 4: `sena-config` safe layered settings

**Files:**
- Create: `crates/sena-config/src/lib.rs`, `settings.rs`, `loader.rs`, `secrets.rs`, `validation.rs`

**Interfaces:**
- Consumes: `sena-core`.
- Produces: `SenaConfig { minecraft: MinecraftConfig, agent: AgentConfig, safety: SafetyConfig, storage: StorageConfig, observability: ObservabilityConfig, ai: AiConfig }`.
- Produces: `load_config(path: Option<&Path>) -> Result<SenaConfig, CoreError>` with defaults → TOML file → `SENA_` environment overrides.
- Produces: `SecretString` that redacts `Debug`/`Display`.
- Produces: `validate_config(&SenaConfig) -> Result<(), CoreError>` refusing `safety.enabled = false` and invalid ranges.

- [ ] **Step 1: Write failing tests** for defaults, TOML override, env override, secret redaction, and safety-disabled rejection.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement the config loader.**
- [ ] **Step 4: Run tests to verify they pass.**
- [ ] **Step 5: Commit** `feat(config): add layered settings and secret handling`.

---

### Task 5: `sena-observability` logging, metrics, traces

**Files:**
- Create: `crates/sena-observability/src/lib.rs`, `logging.rs`, `metrics.rs`, `trace.rs`

**Interfaces:**
- Consumes: `sena-core`, `sena-config`.
- Produces: `init_observability(&ObservabilityConfig) -> Result<(), CoreError>`.
- Produces: `ComponentLogger::new(component: &str)` with `info`, `warn`, `error` taking `&[(&str, &str)]`.
- Produces: `TraceContext { trace_id: TraceId, span_id: Uuid }` and `DecisionTrace`/`ActionTrace` records.

- [ ] **Step 1: Write failing tests** for trace ID propagation and logger field redaction.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement observability.**
- [ ] **Step 4: Run tests to verify they pass.**
- [ ] **Step 5: Commit** `feat(observability): add structured logging, metrics, and traces`.

---

### Task 6: `sena-storage` SQLite schema and repositories

**Files:**
- Create: `crates/sena-storage/src/lib.rs`, `database.rs`, `repository.rs`, `backup.rs`, `migrations/0001_initial.sql`

**Interfaces:**
- Consumes: `sena-core`, `sena-protocol`, `sena-config`.
- Produces: `Database::connect(url: &str) -> Result<Database, CoreError>` running migrations.
- Produces: `TaskRepository`, `ActionRepository`, `ExperienceRepository`, `KnowledgeRepository` traits with `insert`, `get`, `list`.
- Produces: `backup_to(path: &Path)` using SQLite `VACUUM INTO`.

- [ ] **Step 1: Write failing tests** for in-memory migration, task insert/get, and backup file creation.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement the database layer.**
- [ ] **Step 4: Run tests to verify they pass.**
- [ ] **Step 5: Commit** `feat(storage): add SQLite migrations and repositories`.

---

### Task 7: `sena-client` Azalea connection lifecycle

**Files:**
- Create: `crates/sena-client/src/lib.rs`, `adapter.rs`, `connection.rs`
- Test: `crates/sena-client/tests/connection_state.rs`

**Interfaces:**
- Consumes: `MinecraftClientAdapter`, `ClientConfig`, `ConnectionState`, `ClientError` from `sena-core`.
- Produces: `AzaleaClientAdapter::new()`, implementing `MinecraftClientAdapter`.
- Produces: `ConnectionManager` with `state()`, `transition(next)`, and bounded exponential backoff `next_retry_delay(attempt)`.

- [ ] **Step 1: Write failing tests** for legal/illegal connection transitions and backoff bounds.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement `ConnectionManager`.**
- [ ] **Step 4: Implement `connect`/`disconnect` using `ClientBuilder::new().set_handler(...).start(account, address)` in a spawned task; capture `azalea::Client` through a `tokio::sync::watch` channel with a timeout.**
- [ ] **Step 5: Run tests and `scripts/cargo-nightly check -p sena-client`.**
- [ ] **Step 6: Commit** `feat(client): add Azalea connection lifecycle`.

---

### Task 8: `sena-client` observations and typed commands

**Files:**
- Create: `crates/sena-client/src/observation.rs`, `command.rs`, `mock.rs`
- Modify: `crates/sena-client/src/adapter.rs`

**Interfaces:**
- Consumes: `WorldObservation`, `ClientCommand`, `ClientCommandResult`.
- Produces: `ObservationCache` with `snapshot()`, `mark_stale()`, `sequence()`.
- Produces: `MockClientAdapter` implementing the trait for tests.
- Produces: `execute` mapping `Chat` → `client.chat`, `MoveTo` → `client.start_goto(BlockPos)`, `MineBlock` → `client.start_mining(BlockPos)`, `AttackEntity` → `client.attack(entity)`, `InteractEntity` → `client.entity_interact(entity)`, `UseItem` → `client.start_use_item()`.

- [ ] **Step 1: Write failing tests** for stale observation marking and `MockClientAdapter` command recording.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement the cache and mock.**
- [ ] **Step 4: Implement command mapping; use `Client::query_self`/component queries for position, health, and inventory, and `EntityFinder` for nearby entities.**
- [ ] **Step 5: Run tests and `scripts/cargo-nightly check -p sena-client`.**
- [ ] **Step 6: Commit** `feat(client): add observations and typed command execution`.

---

### Task 9: `sena-policy` and `sena-safety` gate

**Files:**
- Create: `crates/sena-policy/src/lib.rs`, `policy.rs`, `permissions.rs`
- Create: `crates/sena-safety/src/lib.rs`, `gate.rs`, `checks.rs`
- Test: inline tests

**Interfaces:**
- Consumes: `ActionRequest`, `ActionPlan`, `Capability`, `RiskLevel`.
- Produces: `PolicyEngine::evaluate(&ActionRequest, &ActionPlan) -> PolicyDecision`.
- Produces: `SafetyGate::new(Arc<PolicyEngine>)`, `SafetyGate::evaluate(&ActionRequest, &ActionPlan, &SafetyContext) -> SafetyDecision`.
- Produces: `SafetyDecision::{Allow, Reject { reason }, Defer { reason }, RequireApproval { reason }}`.

- [ ] **Step 1: Write failing tests** for reject-on-missing-capability, reject-on-policy-deny, require-approval-on-high-risk, and allow-on-safe-action.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement policy and safety.**
- [ ] **Step 4: Run tests to verify they pass.**
- [ ] **Step 5: Commit** `feat(safety): add policy engine and mandatory safety gate`.

---

### Task 10: `sena-actions` scheduler and executor

**Files:**
- Create: `crates/sena-actions/src/lib.rs`, `scheduler.rs`, `executor.rs`, `resource_lock.rs`

**Interfaces:**
- Consumes: `MinecraftClientAdapter`, `ActionRequest`, `ActionPlan`, `ActionResult`, `SafetyGate`.
- Produces: `ActionScheduler::submit(request, plan)`, `ActionScheduler::cancel(action_id)`.
- Produces: `ActionExecutor::new(Arc<dyn MinecraftClientAdapter>, Arc<SafetyGate>)`, `execute(&ActionPlan) -> ActionResult`.
- Produces: `ResourceLockManager` with `acquire`, `release`, and conflict detection.

- [ ] **Step 1: Write failing tests** for conflicting resource claims, cancellation, timeout, and terminal-state immutability.
- [ ] **Step 2: Run tests to verify they fail.**
- [ ] **Step 3: Implement the scheduler and executor.**
- [ ] **Step 4: Run tests to verify they pass.**
- [ ] **Step 5: Commit** `feat(actions): add scheduler, resource locks, and executor`.

---

### Task 11: Minimal agent vertical slice

**Files:**
- Create: `crates/sena-agent/src/lib.rs`, `runtime.rs`
- Create: `crates/sena-action-planner/src/lib.rs`, `planner.rs`
- Test: `crates/sena-agent/tests/vertical_slice.rs`

**Interfaces:**
- Consumes: `MinecraftClientAdapter`, `SafetyGate`, `ActionExecutor`, `MockClientAdapter`.
- Produces: `AgentRuntime::new(config, client, executor)`, `AgentRuntime::tick() -> Result<AgentTick, CoreError>`.
- Produces: `ActionPlanner::plan(&ActionRequest) -> Result<ActionPlan, CoreError>`.

- [ ] **Step 1: Write a failing integration test:** mock client → connect → observe → plan `MoveTo` → safety allow → execute → assert mock recorded the move and result is `Succeeded`.
- [ ] **Step 2: Run test to verify it fails.**
- [ ] **Step 3: Implement the planner and runtime tick.**
- [ ] **Step 4: Run test to verify it passes.**
- [ ] **Step 5: Commit** `feat(agent): add planner and minimal runtime vertical slice`.

---

### Task 12: Workspace verification and phase report

- [ ] **Step 1: Run `scripts/cargo-nightly fmt --check`.**
- [ ] **Step 2: Run `scripts/cargo-nightly check --workspace`.**
- [ ] **Step 3: Run `scripts/cargo-nightly test --workspace`.**
- [ ] **Step 4: Record exact results in `KNOWN_PROBLEMS.md` or a phase report; mark unrun gates `NOT VERIFIED`.**
- [ ] **Step 5: Commit** `test: verify foundation and Azalea client phase`.

---

## Later plans

Plan 2: agent runtime, FSM/BT/utility, decision engine, task ownership.
Plan 3: intelligence, AI providers, threat/risk.
Plan 4: group/swarm/hive coordination.
Plan 5: memory/knowledge/experience.
Plan 6: gameplay systems and group operations.
Plan 7: verification, release, CI, server tests.
