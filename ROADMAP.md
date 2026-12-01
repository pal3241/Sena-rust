# Sena Development Roadmap

> **Living document** — Updated per milestone. Dates are estimates.

---

## Milestone Overview

| Milestone | Target | Focus |
|-----------|--------|-------|
| **M1: Foundation** | ✅ Done | Core architecture, types, protocols, config, observability |
| **M2: Agent Runtime** | ✅ Done | Lifecycle, perception, navigation, actions, safety, decision |
| **M3: Intelligence Core** | ✅ Done | FSM, Behavior Tree, Utility AI, LLM/VLM framework |
| **M4: Swarm & Group** | ✅ Done | Registry, formation, tasks, assistance, handoff, resources |
| **M5: Memory & Learning** | ✅ Done | Hierarchy, experience, knowledge, retrieval, strategy |
| **M6: Integration & Testing** | 🔄 **In Progress** | End-to-end tests, simulation, multi-agent scenarios |
| **M7: AI Integration** | Q1 2025 | LLM providers, VLM, prompt engineering, validation |
| **M8: Distributed & Dashboard** | Q2 2025 | Multi-process, gRPC, web UI, remote monitoring |
| **M9: Production Hardening** | Q3 2025 | Security audit, chaos testing, compliance, release automation |

---

## M6: Integration & Testing (Current Sprint)

### Goals
- Full agent lifecycle working in real Minecraft server
- Multi-agent scenarios validated
- Performance baselines established
- CI/CD pipeline operational

### Tasks

| Task | Owner | Status | Target |
|------|-------|--------|--------|
| Integration test harness | | 🔄 | Week 1 |
| Single-agent survival test (1hr+) | | ⏳ | Week 1 |
| 3-agent mining crew scenario | | ⏳ | Week 2 |
| 5-agent combat + support scenario | | ⏳ | Week 2 |
| Decision latency benchmarks (<100ms) | | ⏳ | Week 2 |
| Memory usage profiling (5 agents, 1hr) | | ⏳ | Week 3 |
| CI/CD with cargo test, fmt, clippy | | ⏳ | Week 3 |
| Documentation: API docs + architecture guide | | ⏳ | Week 4 |

### Test Scenarios

```
Scenario 1: Solo Survival
├── Spawn → gather wood/stone → craft tools → build shelter → survive night
├── Metrics: decision latency, memory growth, error recovery

Scenario 2: Mining Crew (3 agents)
├── Agent A: Scout/locate ore
├── Agent B: Mine/collect
├── Agent C: Supply/deposit
├── Metrics: coordination efficiency, handoff success, resource rate

Scenario 3: Combat Squad (5 agents)
├── 2 Defenders (melee/ranged)
├── 1 Medic (heal/food)
├── 1 Scout (threat detection)
├── 1 Commander (coordination)
├── Metrics: survival rate, threat response time, assistance success

Scenario 4: Exploration Party (4 agents)
├── Map generation, structure location, biome cataloging
├── Metrics: coverage rate, discovery sharing, navigation efficiency
```

---

## M7: AI Integration (Q1 2025)

### LLM Provider Integration

| Provider | Model | Status | Use Case |
|----------|-------|--------|----------|
| Ollama | Llama 3.1 8B/70B | ⏳ Local, free, privacy | Primary planning |
| OpenAI | GPT-4o / o1 | ⏳ Cloud, best reasoning | Complex planning |
| Anthropic | Claude 3.5 Sonnet | ⏳ Cloud, safety-focused | High-risk decisions |
| NVIDIA NIM | Nemotron 3 Ultra | ⏳ Enterprise, fast | High-throughput |

### LLM Planner Tasks
- [ ] Prompt engineering for structured JSON output
- [ ] Few-shot examples for Minecraft planning
- [ ] Plan validation & repair loop
- [ ] Fallback chaining (local → cloud)
- [ ] Token budget enforcement
- [ ] Circuit breaker integration

### VLM Integration
- [ ] Screenshot capture pipeline (5s interval)
- [ ] Provider: GPT-4V, LLaVA, Claude Vision
- [ ] Structured output: mobs, blocks, hazards, structures
- [ ] Confidence calibration
- [ ] Fusion with structured perception

### Prompt Engineering
- [ ] System prompts per role (planner, analyzer, strategist)
- [ ] Dynamic context injection (state, memory, task)
- [ ] Output schema enforcement (JSON Schema)
- [ ] Hallucination detection (cross-reference with state)

---

## M8: Distributed & Dashboard (Q2 2025)

### Architecture

```
┌─────────────┐     gRPC      ┌─────────────┐
│  Coordinator │◄────────────►│  Agent Node  │
│  (Leader)    │               │  (Worker)    │
└──────┬──────┘               └──────┬──────┘
       │                             │
       │         ┌─────────────┐     │
       └────────►│  Web Dashboard │◄────┘
                 │  (React/WS)    │
                 └────────────────┘
```

### Components

| Component | Technology | Purpose |
|-----------|------------|---------|
| **Coordinator** | Rust + tonic | Global state, task scheduling, leader election |
| **Agent Node** | Rust | Runs agent runtime, reports to coordinator |
| **Message Bus** | NATS / Redis Streams | Event streaming, pub/sub |
| **State Store** | etcd / Redis | Distributed consensus, config |
| **Dashboard** | React + Tauri / Web | Real-time viz, control, debugging |
| **API Gateway** | Axum / Actix | REST + WebSocket for external access |

### Features
- [ ] Multi-process agent deployment
- [ ] Leader election (Raft via etcd)
- [ ] Hot agent migration between nodes
- [ ] Real-time agent/group visualization
- [ ] Live decision trace inspection
- [ ] Remote command/control (pause, redirect, emergency stop)
- [ ] Historical replay (decision traces, metrics)
- [ ] Alerting (health, performance, safety violations)

---

## M9: Production Hardening (Q3 2025)

### Security
- [ ] **Prompt injection protection** - Input sanitization, output validation
- [ ] **Memory poisoning defense** - Quarantine, provenance verification
- [ ] **Safety gate formal verification** - Model checking (Kani/CBMC)
- [ ] **Dependency audit** - `cargo audit`, `cargo deny`
- [ ] **Supply chain** - Signed releases, SBOM generation

### Reliability
- [ ] **Chaos engineering** - Network partitions, server restarts, OOM
- [ ] **Graceful degradation** - LLM down → local only; DB down → memory only
- [ ] **Hot reload** - Config, strategies, policies without restart
- [ ] **Backup/restore** - Automated, tested, point-in-time recovery

### Compliance
- [ ] **Server rule adherence** - Anti-cheat compatibility, rate limiting
- [ ] **Rate limiting** - Per-agent, per-group, global
- [ ] **Audit logging** - Immutable decision/action log
- [ ] **GDPR/privacy** - No PII, local-only option

### Release Engineering
- [ ] **Semantic versioning** - Automated from conventional commits
- [ ] **Changelog generation** - Automated from PRs
- [ ] **Release artifacts** - Binaries, Docker images, crates.io publish
- [ ] **Rollback procedure** - One-click, tested

---

## Long-Term Vision (2025+)

| Area | Vision |
|------|--------|
| **Autonomy** | Agents operate for weeks without human intervention |
| **Learning** | Continuous improvement from experience across servers |
| **Ecosystem** | Plugin system for custom actions, sensors, strategies |
| **Federation** | Cross-server knowledge sharing (opt-in) |
| **Human-AI Teaming** | Natural language collaboration with players |

---

## Tracking

| Metric | Target | Current |
|--------|--------|---------|
| Decision latency (p99) | < 50ms | TBD |
| Memory per agent | < 100MB | TBD |
| Uptime (single agent) | > 24h | TBD |
| Multi-agent coordination | > 90% task success | TBD |
| Safety gate false negatives | 0 | TBD |
| Test coverage | > 80% | TBD |
| Build time | < 5 min | TBD |

---

## How to Contribute

See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

**Priority areas for community help:**
1. **Simulation framework** - Headless Minecraft-like environment for testing
2. **LLM prompt library** - Curated prompts for different planning scenarios
3. **Mod compatibility layer** - Capability mapping for popular modpacks
4. **Dashboard UI** - React components for agent visualization
5. **Documentation** - Tutorials, API reference, architecture deep-dives

---

## Versioning

```
v0.1.0  - Foundation complete (current)
v0.2.0  - Integration tested, single-agent stable
v0.3.0  - Multi-agent scenarios working
v0.4.0  - LLM/VLM integrated
v0.5.0  - Distributed deployment
v1.0.0  - Production ready
```

---

*Last updated: 2024-12-01*
*Next review: 2025-01-15*