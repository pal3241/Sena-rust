# Sena Clean-Slate Rebuild — Azalea-Primary Design

Status: Approved by owner — rebuild everything (2026-12-05)
Date: 2026-12-05
Source specs: `Docs/part 1.txt` through `Docs/Part 9.txt`
Supersedes: the uncommitted Parts 5–9 implementation currently in `crates/`
(preserved on a backup branch before any deletion)

## 1. Intent and why

Sena is a multi-agent Minecraft system: individual agents, groups, swarms, a
Hive coordinator, memory/knowledge, and a mandatory safety layer. The current
workspace grew organically into ~40 crates, removed Azalea when it would not
build on stable Rust, replaced it with a simulated client, and now does not
compile as a whole.

The owner wants a clean-slate rebuild that follows the documented architecture
precisely, with **Azalea as the primary Minecraft client** rather than an
optional or simulated backend.

Why now:

- The current tree does not pass `cargo check --workspace`.
- The client layer is simulated; no real Minecraft connection exists.
- Parts 5–9 were partially implemented under time pressure and drifted from
  the documented contracts.
- Patching would preserve accidental coupling and half-finished APIs.

This design replaces the implementations, not the documented architecture.
`Docs/` remains the specification. `KNOWN_PROBLEMS.md` remains the issue
source of truth.

## 2. Goals

- One Rust workspace that builds and tests on the installed nightly toolchain.
- Azalea 0.16 (`0.16.0+mc26.1`) is the only production Minecraft client
  backend.
- Azalea stays isolated behind the documented `MinecraftClientAdapter`
  boundary; core crates never import Azalea types.
- Every world-affecting action goes through the Action lifecycle and the
  mandatory Safety Gate; every action is auditable.
- Implement Parts 1–9 in their documented dependency order, with honest
  maturity labels.
- `cargo fmt --check`, `cargo check --workspace`, and `cargo test --workspace`
  pass at the end of every phase; clippy is added as a gate where practical.
- Preserve the current uncommitted work on a backup branch before deleting it.

## 3. Non-goals

- The 100-Year Simulator (postponed by the docs until Sena and its
  documentation are complete).
- Distributed multi-node runtime, cross-machine leader election, or complex
  distributed storage in the first build.
- Online model training, hot reload, web/Discord dashboard, public-server
  stress testing.
- Full Microsoft authentication in the first vertical slice; offline auth
  first.
- Adding new workspace members beyond the 39 current crates; documented
  responsibilities are mapped into existing crates.
- Claiming server verification without a controlled test server.

## 4. Anti-goals

- A core crate importing Azalea internals.
- Any action path that bypasses the Safety Gate.
- A failed real action silently falling back to a simulated success.
- Marking a quality gate PASS without running it.
- Reintroducing circular crate dependencies.
- Keeping dead code “for reference” inside the rebuilt tree; the backup branch
  is the reference.

## 5. Constraints

- Termux on Android, `aarch64-linux-android`.
- Stable `rustc 1.100.1` is the default; nightly `1.100.0` is installed at
  `/data/data/com.termux/files/usr/opt/rust-nightly` and is not on `PATH`.
- Azalea requires nightly and edition 2024; the version must be pinned.
- Builds are slow on the device; the dependency graph must stay lean and
  phases must compile independently.
- No controlled Minecraft server is confirmed yet. Azalea version choice may
  change with the server's Minecraft version.
- The docs are the contract; where a doc leaves an implementation choice open,
  the choice is recorded in this design or the implementation plan.

## 6. Approaches considered

**A. Patch the current workspace.** Rejected. It is broken, contains duplicate
and half-rewritten types, and hides coupling that caused the removal of
Azalea. Patching would make the docs fit the code instead of the reverse.

**B. Rebuild only the client layer.** Rejected by the owner. It would leave
the rest of the workspace in its current drifted state.

**C. Clean-slate workspace rebuild, Azalea primary, phased vertical slices.**
Chosen. The docs already define the layers, crate boundaries, contracts, and
implementation order. We build each layer against those contracts and prove it
with tests before moving up.

## 7. Target architecture

### 7.1 Layers and crates

Scope is the **entire current workspace**: all 39 crates already listed in the
root `Cargo.toml` are rebuilt from scratch. This is not a client-only rebuild
and not a subset. The docs-only crate names that do not currently exist
(`sena-app`, `sena-hive`, `sena-hive-memory`, `sena-evaluator`,
`sena-scheduler`, `sena-task`, `sena-planner`, `sena-neural`, `sena-combat`,
`sena-survival`) are mapped into existing crates rather than added as new
workspace members. Part 1 explicitly allows early-stage merges where splitting
adds complexity.

| Layer | Current crates |
|---|---|
| Foundation | `sena-core`, `sena-protocol`, `sena-config`, `sena-observability`, `sena-storage` |
| Client & runtime | `sena-client`, `sena-perception`, `sena-navigation`, `sena-agent`, `sena-policy`, `sena-safety`, `sena-actions`, `sena-action-planner` |
| Intelligence | `sena-intelligence`, `sena-decision`, `sena-behavior`, `sena-fsm`, `sena-utility`, `sena-llm`, `sena-vlm`, `sena-ai-provider`, `sena-ai-orchestrator`, `sena-threat`, `sena-risk` |
| Group & Hive | `sena-swarm`, `sena-group`, `sena-group-task`, `sena-assistance`, `sena-handoff`, `sena-group-communication`, `sena-resource`, `sena-group-memory`, `sena-group-evaluator` |
| Memory & knowledge | `sena-memory`, `sena-experience`, `sena-knowledge`, `sena-retrieval`, `sena-learning`, `sena-strategy` |

Mapping for docs-only responsibilities:

| Documented name | Rebuilt into |
|---|---|
| `sena-app` | `sena-agent` runtime entrypoint / example binary |
| `sena-hive` | `sena-swarm` coordinator module |
| `sena-hive-memory` | `sena-memory` hive tier |
| `sena-evaluator` | `sena-group-evaluator` / `sena-learning` |
| `sena-scheduler`, `sena-task` | `sena-actions` scheduler + `sena-agent` task manager |
| `sena-planner` | `sena-action-planner` + `sena-decision` |
| `sena-neural` | `sena-llm` / `sena-ai-provider` local-model support |
| `sena-combat`, `sena-survival` | `sena-actions` combat/survival modules |

### 7.2 Dependency rules

- `sena-core` has no Sena dependencies. It owns identity, task/action
  contracts, events/commands, capabilities, errors, and the client adapter
  trait.
- `sena-protocol` depends on `sena-core`; it owns envelopes, schema versions,
  serialization, validation, and correlation IDs.
- `sena-config`, `sena-observability`, and `sena-storage` depend on
  core/protocol only.
- `sena-client` is the only crate allowed to depend on Azalea. It implements
  the core adapter trait.
- `sena-safety` depends on core/protocol/policy. `sena-actions` depends on
  core/protocol/safety/client. No lower crate depends on `sena-agent`.
- Group/Hive crates communicate through protocol events and commands, not by
  reading each other's internal state.
- No dependency cycles. A cycle is a design error, not something to solve with
  `Arc<Mutex<...>>`.

### 7.3 Minecraft client adapter (Azalea)

The trait lives in `sena-core` so actions and runtime never depend on the
Azalea crate:

```rust
#[async_trait]
pub trait MinecraftClientAdapter: Send + Sync {
    async fn connect(&self, config: &ClientConfig) -> Result<ConnectionInfo, ClientError>;
    async fn disconnect(&self) -> Result<(), ClientError>;
    async fn observe(&self) -> Result<WorldObservation, ClientError>;
    async fn execute(&self, command: ClientCommand) -> Result<ClientCommandResult, ClientError>;
    fn connection_state(&self) -> ConnectionState;
}
```

- `ClientCommand` is typed: move, mine, attack, interact, use item, chat,
  drop/pickup, container operations. No raw packets, no LLM strings.
- `WorldObservation` carries a timestamp and sequence number. Stale data is
  marked stale, never treated as current.
- `AzaleaClientAdapter` owns:
  - a captured `azalea::Client` handle,
  - an observation cache updated by the Azalea event handler,
  - the client runner task and a cancellation token,
  - the connection state machine.
- Connection lifecycle follows Part 5: `DISCONNECTED → CONNECTING →
  AUTHENTICATING → JOINING_WORLD → SYNCHRONIZING → READY`, with bounded
  reconnect/backoff and state reconciliation after reconnect.
- `execute` maps typed commands to Azalea operations (`chat`, `start_mining`,
  `start_goto`, `attack`, `entity_interact`, `block_interact`, `start_use_item`)
  and returns structured evidence. It must not report success merely because a
  command was sent.
- Offline authentication is the first milestone. Microsoft auth is a later
  increment.
- No simulated production backend. Tests use a `MockClientAdapter`; the real
  adapter is exercised against a controlled server when one is available.

### 7.4 Action and safety pipeline

Follows Part 5 exactly:

```text
Decision Engine
  -> Action Proposal
  -> Action Planner
  -> Precondition & Capability Validation
  -> Safety Gate (mandatory)
  -> Action Scheduler / Resource Lock
  -> Action Executor
  -> Minecraft Client Adapter
  -> World Observation / Action Result
  -> Experience Recorder
```

- Contracts in `sena-core`: `ActionRequest`, `ActionPlan`, `ActionStep`,
  `ActionResult`, `ActionStatus`, `ResourceClaim`, `Evidence`.
- `sena-action-planner` validates and turns candidates into plans.
- `sena-safety` returns `ALLOW`, `REJECT`, `DEFER`, or `REQUIRE_APPROVAL`.
  There is no bypass, including for modules or AI providers.
- `sena-actions` owns scheduling, resource locks, cancellation, timeouts, and
  execution. Terminal states never return to `RUNNING`; retries create new
  attempts.
- Every transition emits an audit event with `trace_id`, `action_id`,
  `agent_id`, and `task_id`.

### 7.5 Agent runtime and decision

- Agent lifecycle and decision loop from Part 1.
- FSM, Behavior Tree, Utility AI, Decision Engine, Threat/Risk, and optional
  AI planners from Part 4.
- Emergency/reflex checks run before normal task work.
- Task ownership is versioned; stale owners cannot execute actions.
- LLM/VLM are optional planners. Core behavior works without any external AI.

### 7.6 Group, Swarm, and Hive

- Part 2: registry, dynamic formation, group task board, assistance, handoff,
  communication, resource coordination, group memory/evaluation.
- Part 6: global goals, Global Task Network, authoritative ownership, leases,
  priority/preemption, leader failover, resource ledger, collective
  experience.
- Single-process first. Events/commands are designed so transport can be
  replaced later without changing domain logic.

### 7.7 Memory and knowledge

- Part 3: agent/group/hive memory hierarchy; episodic, semantic, procedural,
  social, and strategy memory; experience capture; candidate knowledge;
  validation; provenance; confidence vs trust; revocation; retrieval;
  strategy learning.
- SQLite storage with migrations, backup/restore, and schema version checks.
- External input is untrusted until validated; knowledge poisoning protection
  is part of the design, not an afterthought.

### 7.8 Gameplay and modules

- Part 8: survival, gathering, mining, exploration, combat, inventory,
  equipment, crafting. Each module consumes fresh observations, proposes typed
  actions through the Decision Engine, and accepts cancellation/emergency stop.
- Part 5 module system: manifests, lifecycle, permissions, module context,
  resource claims, event subscriptions. Modules never access the client
  socket or packet transport directly.
- Part 9: group operations, roles, cooperative mining/gathering, exploration,
  combat, rescue, resource sharing, split/merge/recovery, after-action review.

### 7.9 Config, observability, storage, AI

- Config: layered TOML defaults → local file → environment; secrets separate;
  safety policy cannot be changed through untrusted input.
- Observability: structured tracing, metrics, decision/task/group traces,
  error reporting, runtime diagnostics.
- Storage: SQLite via `sqlx` with migrations; repository interfaces; backup and
  restore procedures.
- AI: provider abstraction, orchestrator, fallback, timeouts, circuit
  breakers; optional and never in the direct Minecraft control path.

## 8. Toolchain and build

- All workspace commands run through a small wrapper that puts the nightly
  toolchain first on `PATH` (no rustup on this device).
- `.cargo/config.toml` sets `rustflags = ["-Znext-solver=no"]`. The installed
  nightly's new trait solver fails to infer `generic_const_exprs` constants in
  `azalea-core`/`azalea-entity` (E0284); the old solver compiles Azalea 0.16.
- Pin Azalea exactly; document the Minecraft version it targets.
- Keep a stable-compatible subset where possible, but the workspace gate is
  nightly because `sena-client` is part of it.
- CI (when added) uses the same pinned nightly and the same wrapper.

## 9. Phases and acceptance

| Phase | Scope | Acceptance |
|---|---|---|
| 0. Safety net & feasibility | Backup branch; new rebuild branch; workspace skeleton; nightly wrapper; Azalea compile spike on Android | Azalea `cargo check` succeeds, or a precise failure report stops the rebuild before more code is written |
| 1. Foundation | `sena-core`, `sena-protocol`, `sena-config`, `sena-observability`, `sena-storage` | Unit tests; `cargo fmt --check`, `cargo check`, `cargo test` green |
| 2. Azalea client slice | Adapter trait, `sena-client` implementation, connection lifecycle, observation, typed commands | Mock contract tests; optional controlled-server test; no simulated fallback |
| 3. Action & safety slice | Action contracts, planner, scheduler, Safety Gate, executor, cancellation, emergency stop | Property/unit tests for no-bypass, terminal-state, resource-lock invariants |
| 4. Agent runtime & decision | Agent lifecycle, decision loop, FSM/BT/Utility, task ownership | Runtime integration test with mock client |
| 5. Intelligence & AI | Threat/risk/policy, providers, orchestrator, optional LLM/VLM | Provider contract tests; core works with AI disabled |
| 6. Group & Hive | Part 2 group systems and Part 6 GTN/ownership/failover inside `sena-swarm`, `sena-group`, `sena-group-task`, `sena-assistance`, `sena-handoff`, `sena-group-communication`, `sena-resource` | Task-ownership, handoff, lease, and failover tests |
| 7. Memory & knowledge | Part 3 hierarchy, experience, knowledge, retrieval, learning, strategy inside `sena-memory`, `sena-experience`, `sena-knowledge`, `sena-retrieval`, `sena-learning`, `sena-strategy` | Storage/migration/revocation tests |
| 8. Gameplay & group ops | Parts 8 and 9 inside `sena-actions`, `sena-perception`, `sena-navigation`, `sena-group-*` | Module and group-operation tests; server verification marked separately |
| 9. Verification & release | Part 7 gates, security, backup/restore, health, CI, release | Gate evidence recorded; unresolved items remain in `KNOWN_PROBLEMS.md` |

The first implementation plan covers **Phases 0–3**. That proves the riskiest
part (Azalea on Android) and the mandatory safety/action path before the rest
of the workspace is built.

## 10. Verification

- Gate A: `cargo fmt --check`
- Gate B: `cargo clippy --workspace --all-targets -- -D warnings` (where the
  current toolchain permits)
- Gate C: `cargo check --workspace` and `cargo build --workspace`
- Gate D: `cargo test --workspace`
- Gate E: integration and contract tests
- Gate F: dependency/security review, secret scan, unsafe-code review, policy
  tests
- Gate G: controlled Minecraft test-server verification
- Gate H: release/version/migration/rollback checks

A gate not run or not passed is `BLOCKED` or `NOT VERIFIED`, never `PASS`.
Every claim in a report cites the command and its result.

## 11. Migration and repository strategy

1. Commit the current uncommitted work to a `backup/pre-rebuild-2026-12-05`
   branch. The backup is a safety net, not a build target.
2. Create `rebuild/azalea-primary` from the docs commit on `main`.
3. Remove the old `crates/` tree on the rebuild branch. The backup branch
   remains the reference.
4. Build the new workspace phase by phase.
5. Only after the owner accepts the relevant phases, merge the rebuild branch
   into `main` and push to `origin/main`.

The design document is committed on the rebuild branch first.

## 12. Open decisions

- **Minecraft version**: Azalea 0.16 targets MC 26.1. If the target server is
  1.21.11 or 1.21.8, pin Azalea 0.15.1 or 0.14.0 instead. This does not block
  Phases 0–1.
- **Authentication**: offline first; Microsoft device-code flow later.
- **Server availability**: a controlled test server is needed for Gate G. Until
  then, server verification is `NOT VERIFIED`.
- **Crate merges**: Part 1 permits early merges. The plan will name any merge
  explicitly rather than silently changing the documented layout.

## 13. Resolved builder questions

These were raised by a fresh reviewer and settled before implementation:

1. **`execute` contract.** `execute` is completion-oriented: it returns only
   after the effect is observed in the world, or the command fails/times out.
   `ClientCommandResult::success` never means "packet dispatched". Cancellation
   is `ClientCommand::Stop`; the executor sends it on timeout/cancel and the
   adapter also stops in-flight work if its `execute` future is dropped.
   Pathfinding and mining report completion from Azalea state, not from the
   call returning `Ok`.
2. **Crate set.** The 39 crates in the root `Cargo.toml` are the baseline;
   docs-only names are mapped into them (§7.1).
3. **Client events.** The first slice is poll-based (`observe` +
   `connection_state`). An event subscription may be added later; it is not
   part of the first adapter contract.
4. **`REQUIRE_APPROVAL` in a headless build.** Fails closed: the action is
   `Rejected` with reason `approval unavailable`. An operator approval
   channel is a later phase; permissive fallback is forbidden.
5. **Server and auth.** Phase 2 is mock-only; Gate G is `NOT VERIFIED` until
   a controlled offline-mode server exists. The Azalea pin is confirmed by
   the Phase 0 compile spike.

## 14. Risks

- **Azalea on Android**: it may fail to compile on `aarch64-linux-android`.
  Phase 0 is a hard gate; if it fails, the rebuild stops with the exact error
  instead of building a client that cannot run.
- **Azalea ECS complexity**: observation extraction (position, inventory,
  entities, blocks) is more involved than command sending. Phase 2 starts with
  position/health/inventory and adds richer observations incrementally.
- **Nightly drift**: the installed nightly is older than the stable compiler.
  Pin Azalea and record the toolchain version; do not auto-update mid-build.
- **Scope**: a full Parts 1–9 rebuild is multi-session. Phases exist to keep
  each step verifiable and to avoid another half-built workspace.
- **Server-version mismatch**: the client may compile and connect but be
  rejected by an older server. The version decision must be confirmed before
  Gate G.
