# Known Problems & Limitations

> **Honest assessment** — This document tracks all known issues, architectural decisions with trade-offs, and areas needing improvement. Updated per release.

---

## Critical (Blocking Production)

### 1. Safety Gate Not Formally Verified
**Severity:** Critical  
**Area:** `sena-safety/src/gate.rs`  
**Description:** The safety gate is the last line of defense before action execution. While it has comprehensive checks (preconditions, capabilities, permissions, risk, policy), it has not been formally verified.  
**Impact:** Potential for logic bugs that could allow unsafe actions through.  
**Mitigation:** Extensive unit tests, property-based testing, fuzzing planned.  
**Resolution Target:** M9 (Phase 4) - Formal verification with Kani/CBMC.

### 2. Knowledge Revocation Not Propagated Instantly
**Severity:** Critical  
**Area:** `sena-knowledge/src/revocation.rs`, `sena-memory/src/hierarchy.rs`  
**Description:** When knowledge is revoked at the global level, agents with cached copies continue using it until their next sync. No push-based invalidation exists.  
**Impact:** Agents may act on known-false knowledge for minutes/hours.  
**Mitigation:** Short cache TTLs, periodic forced sync.  
**Resolution Target:** M6 - Push-based revocation via event bus.

### 3. No Distributed Implementation
**Severity:** High  
**Area:** All crates  
**Description:** Entire system runs in a single process. No multi-node deployment, no leader election, no horizontal scaling.  
**Impact:** Cannot scale beyond ~20 agents; single point of failure.  
**Resolution Target:** M8 (Q2 2025) - gRPC/NATS-based distributed architecture.

---

## High (Significant Impact)

### 4. LLM Planner Unvalidated
**Severity:** High  
**Area:** `sena-llm/src/planner.rs`  
**Description:** Prompt engineering incomplete; structured output parsing fragile; no benchmark against hand-coded planners.  
**Impact:** May produce invalid plans, hallucinate actions, exceed token budgets.  
**Status:** Framework exists, integration untested.  
**Resolution Target:** M7 (Q1 2025) - Prompt engineering, benchmarks, fallback chains.

### 5. VLM Not Implemented
**Severity:** High  
**Area:** `sena-vlm/src/processor.rs`  
**Description:** Processor exists but no provider integration (GPT-4V, LLaVA, Claude Vision). No screenshot pipeline.  
**Impact:** Visual situation analysis unavailable; agents blind to visual context.  
**Resolution Target:** M7 (Q1 2025).

### 6. Strategy Learning Pipeline Untested
**Severity:** High  
**Area:** `sena-learning/src/`  
**Description:** Candidate generation, simulation testing, controlled rollout, rollback exist as code but have never run against real experiences.  
**Impact:** Learning loop may not converge; could promote harmful strategies.  
**Resolution Target:** M7 (Q1 2025) - Simulation harness, validation.

### 7. Combat AI Severely Limited
**Severity:** High  
**Area:** `sena-actions/src/combat_actions.rs`, `sena-threat/src/`  
**Description:** Only basic melee attack implemented. No ranged tactics, shield timing, combo attacks, kiting, priority targeting, or group coordination.  
**Impact:** Agents die to skeletons, creepers, ranged mobs; cannot handle boss fights.  
**Resolution Target:** M6-M7 - Combat tactics module, group coordination.

### 8. No Leader Election / Failover
**Severity:** High  
**Area:** `sena-group/src/group.rs`, `sena-swarm/src/registry.rs`  
**Description:** Group leader assigned manually at creation. If leader dies/disconnects, group has no automatic failover.  
**Impact:** Group coordination halts until manual intervention.  
**Resolution Target:** M6 - Automatic leader election, health-based failover.

---

## Medium (Degraded Experience)

### 9. Pathfinding in Complex Environments
**Severity:** Medium  
**Area:** `sena-navigation/src/pathfinder.rs`  
**Issues:**
- Struggles with multi-floor buildings (no 3D pathfinding)
- Cannot handle scaffolding, ladders, water currents optimally
- No dynamic replanning for moving obstacles
- Stuck detection threshold hardcoded  
**Impact:** Agents get stuck in villages, strongholds, nether fortresses.  
**Resolution Target:** M6-M7 - 3D pathfinding, dynamic replanning.

### 10. Inventory Management Simplistic
**Severity:** Medium  
**Area:** `sena-actions/src/inventory_actions.rs`, `sena-resource/src/`  
**Issues:**
- No auto-crafting chains (crafting table → furnace → anvil)
- No shulker box / bundle handling
- No smart sorting (by type, damage, enchantment)
- No "keep N stacks" logic for resources  
**Impact:** Agents fill inventory with junk, miss crafting opportunities.  
**Resolution Target:** M6 - Smart inventory module.

### 11. Cross-Group Coordination Limited
**Severity:** Medium  
**Area:** `sena-swarm/src/registry.rs`, `sena-group-communication/src/`  
**Issues:**
- Swarm-level coordination basic (only group registry)
- No resource sharing between groups
- No cross-group task dependencies
- Communication only within group, not swarm-wide  
**Impact:** Large-scale operations (10+ agents) inefficient.  
**Resolution Target:** M6-M8.

### 12. Knowledge Validation Thresholds Arbitrary
**Severity:** Medium  
**Area:** `sena-knowledge/src/validation.rs`, `sena-config/src/settings.rs`  
**Issues:**
- Confidence threshold (0.7) not empirically tuned
- No A/B testing of validation strictness vs. utility
- Trust vs. confidence separation not empirically validated  
**Impact:** May reject valid knowledge or accept false knowledge.  
**Resolution Target:** M7 - Empirical tuning, A/B framework.

### 13. Vector Search Not Implemented
**Severity:** Medium  
**Area:** `sena-retrieval/src/search.rs`  
**Description:** Only structured metadata search; no semantic similarity via embeddings.  
**Impact:** Cannot find "similar" experiences/knowledge without exact keyword match.  
**Resolution Target:** M7 - Embedding integration (candle, ONNX).

### 14. Communication Reliability Gaps
**Severity:** Medium  
**Area:** `sena-group-communication/src/delivery.rs`  
**Issues:**
- No message acknowledgment for critical messages (handoff, emergency)
- No retry with exponential backoff for failed deliveries
- No message ordering guarantees  
**Impact:** Critical coordination messages may be lost.  
**Resolution Target:** M6 - ACK/NAK protocol, persistent queues.

---

## Low (Nice to Have)

### 15. No Hot Reload for Config/Strategies
**Severity:** Low  
**Area:** `sena-config/src/loader.rs`, `sena-strategy/src/strategy.rs`  
**Description:** Requires agent restart for config changes, strategy updates, policy changes.  
**Impact:** Downtime for updates.  
**Resolution Target:** M9 - File watchers, atomic swap.

### 16. No Web Dashboard
**Severity:** Low  
**Area:** Not implemented  
**Description:** No real-time visualization of agents, groups, decisions, metrics.  
**Impact:** Debugging requires logs; no operational visibility.  
**Resolution Target:** M8 - React/Tauri dashboard.

### 17. Limited Error Recovery
**Severity:** Low  
**Area:** `sena-agent/src/runtime.rs`, `sena-decision/src/engine.rs`  
**Issues:**
- Some error paths leave agent in undefined state
- No automatic restart on panic (requires external supervisor)
- Decision engine can deadlock if all candidates fail safety  
**Resolution Target:** M6 - Supervision tree, circuit breakers.

### 18. No Benchmark Suite
**Severity:** Low  
**Area:** Not implemented  
**Description:** No automated performance regression detection.  
**Impact:** Performance regressions go unnoticed.  
**Resolution Target:** M6 - `cargo bench` integration, CI alerts.

### 19. No CI/CD Pipeline
**Severity:** Low  
**Area:** Not implemented  
**Description:** GitHub Actions not configured for test, fmt, clippy, audit.  
**Resolution Target:** M6 - Full CI/CD.

---

## Architectural Trade-offs (Not Bugs)

| Decision | Trade-off | Rationale |
|----------|-----------|-----------|
| **Rust-only core, AI optional** | More code, less magic | Deterministic, auditable, no API costs |
| **Event-driven + commands** | More boilerplate | Clear audit trail, replay, debugging |
| **Three-tier memory** | Complexity | Isolation, privacy, scalability |
| **Safety gate mandatory** | Latency (~1-5ms) | Non-negotiable safety |
| **LLM as planner only** | Less "intelligence" | Bounded risk, auditable |
| **SQLite default** | Not distributed | Simple, embedded, sufficient for <20 agents |
| **No reflection/macros heavy** | More verbose | Compile-time safety, fast compile |

---

## Resolved in This Version

| Issue | Resolution |
|-------|------------|
| No project structure | 40-crate workspace created |
| No configuration system | `sena-config` with profiles |
| No observability | Logging, metrics, tracing, decision traces |
| No protocol | `sena-protocol` with envelopes, schema, validation |
| No agent runtime | Full lifecycle, perception, tasks |
| No navigation | Pathfinding, movement, obstacles |
| No actions | 9 categories, executor, safety integration |
| No decision engine | Pipeline, candidates, utility AI |
| No AI integration | LLM/VLM framework, providers, orchestrator |
| No swarm/group | Registry, formation, tasks, assistance, handoff |
| No memory/learning | Hierarchy, experience, knowledge, retrieval, strategy |
| No storage | SQLite, migrations, backup, repositories |

---

## Reporting New Issues

Found a problem not listed? Please report:

1. **Check existing issues** first
2. **Use the issue template** (when available)
3. **Include:**
   - Crate(s) affected
   - Minimal reproduction
   - Expected vs actual behavior
   - Logs/traces (decision traces especially valuable)
   - Environment (Rust version, OS, Minecraft version)

---

*Last updated: 2024-12-01*  
*Next review: 2025-01-15*