# Sena — Multi-Agent Minecraft Bot Framework

> **A Rust-based multi-agent system for Minecraft with collective intelligence, swarm coordination, and autonomous behavior.**

[![Build Status](https://img.shields.io/badge/build-passing-brightgreen)]()
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)]()
[![Rust](https://img.shields.io/badge/rust-1.80%2B-orange)]()
[![Architecture](https://img.shields.io/badge/architecture-clean%20slate-purple)]()

---

## Overview

Sena is a **from-scratch** multi-agent Minecraft bot framework built in Rust. Unlike traditional single-bot approaches, Sena implements a **three-tier intelligence hierarchy**:

| Tier | Scope | Capabilities |
|------|-------|--------------|
| **Individual** | Single agent | FSM, Behavior Tree, Utility AI, pathfinding, local decision-making |
| **Group** | 2-8 agents | Dynamic formation, task division, assistance, handoff, shared memory |
| **Collective** | All agents | Global knowledge, strategy learning, cross-group coordination, validated knowledge propagation |

**Core Philosophy:** *Rust handles control & execution; AI assists planning; Safety gates every action; Agents remain autonomous.*

---

## Features

### Agent Runtime
- **Lifecycle management**: Created → Initializing → Connecting → Active → Stopping/Stopped
- **Perception pipeline**: Entity tracking, block awareness, threat detection, player observation
- **Navigation**: Pathfinding with obstacle avoidance, dynamic replanning, stuck detection
- **Actions**: 50+ action types (movement, mining, gathering, crafting, combat, survival, inventory, communication)
- **Safety gate**: Mandatory validation (preconditions, capabilities, permissions, risk, policy) before every action

### Intelligence Systems
| System | Purpose | Fallback |
|--------|---------|----------|
| **FSM** | Agent lifecycle & status | None (core) |
| **Behavior Tree** | Complex task execution | FSM |
| **Utility AI** | Action selection via scoring | Hardcoded priorities |
| **LLM Planner** | High-level strategic planning | Utility AI + Behavior Tree |
| **VLM** | Visual situation analysis | Structured perception |

### Swarm & Group Coordination
- **Dynamic group formation** based on capabilities, distance, workload, risk
- **Group task board** with dependencies, ownership, priorities
- **Help & assistance** system (combat, resources, navigation, rescue)
- **Task handoff** with full context transfer and atomic ownership transfer
- **Resource coordination** (reservation, transfer, shared storage)
- **Group memory** separate from global hive memory

### Memory & Learning
- **Three-level hierarchy**: Agent (episodic/semantic/procedural) → Group → Global Hive
- **Experience capture** with context reconstruction
- **Knowledge extraction** → validation → promotion pipeline
- **Provenance tracking** with source attribution
- **Strategy versioning** with controlled rollout & rollback
- **Knowledge revocation** & quarantine for safety

### Safety & Policy
- **Mandatory safety gate** on every action (no bypass)
- **Policy engine** with priorities (safety > behavior > resource > communication)
- **Risk assessment** per action (health, hunger, threats, equipment, distance)
- **Permission system** with agent/group/global levels
- **Circuit breakers** & rate limiting for AI providers

---

## Quick Start

### Prerequisites
- Rust 1.80+
- Minecraft server (1.19+ recommended)
- Optional: Ollama/OpenAI API for LLM features

### Installation

```bash
git clone https://github.com/pal3241/Sena-rust.git
cd Sena-rust
cargo build --release
```

### Configuration

Create `config/sena.toml`:

```toml
[minecraft]
server_address = "localhost"
server_port = 25565
username = "SenaBot"
auth_type = "offline"
view_distance = 10

[agent]
max_agents = 5
decision_loop_interval_ms = 100

[llm]
enabled = false  # Set true and configure provider for AI planning

[safety]
max_action_risk = "moderate"
pvp_allowed = false
```

### Running

```bash
# Development profile (relaxed safety, debug logging)
cargo run --profile dev

# Production profile
cargo run --profile production
```

### Profiles

| Profile | Use Case |
|---------|----------|
| `development` | Local testing, relaxed limits |
| `production` | Stable deployment, strict safety |
| `testing` | Fast CI, minimal resources |
| `single_player` | One agent, no group overhead |
| `multi_agent` | 20+ agents, optimized |
| `headless_server` | No GUI, TLS enabled |

---

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      SENA HIVE                               │
│  ┌─────────────────┐  ┌─────────────────┐  ┌─────────────┐  │
│  │ Global Memory   │  │ Global Tasks    │  │ Swarm       │  │
│  │ Knowledge Base  │  │ Scheduler       │  │ Registry    │  │
│  └────────┬────────┘  └────────┬────────┘  └──────┬──────┘  │
│           │                    │                   │          │
│  ┌────────▼────────────────────▼──────────────────▼──────┐   │
│  │              SWARM / GROUP LAYER                       │   │
│  │  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────────┐  │   │
│  │  │ Mining  │ │ Combat  │ │Explorers│ │  Logistics  │  │   │
│  │  │ Group   │ │ Group   │ │ Group   │ │   Group     │  │   │
│  │  └────┬────┘ └────┬────┘ └────┬────┘ └──────┬──────┘  │   │
│  └───────│───────────│───────────│────────────│──────────┘   │
│          │           │           │            │              │
│  ┌───────▼───────────▼───────────▼────────────▼──────────┐   │
│  │                    AGENT RUNTIME                        │   │
│  │  Perception → State → Decision → Safety → Execution    │   │
│  │     FSM      Behavior Tree    Utility AI    LLM/VLM     │   │
│  └────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────┘
```

### Crate Structure (40 crates)

```
sena-core           # Identities, events, commands, state, errors
sena-protocol       # Envelopes, serialization, validation, schema
sena-config         # Settings, loader, validation, profiles
sena-observability  # Logging, metrics, tracing, diagnostics
sena-agent          # Runtime, lifecycle, components, tasks
sena-client         # Azalea adapter, connection, perception, actions
sena-perception     # Processor, world state, entity/block tracking, threats
sena-navigation     # Pathfinder, movement, obstacles, path follower
sena-actions        # Executor + 9 action categories
sena-policy         # Engine, rules, evaluator
sena-safety         # Gate, validator, risk, permissions
sena-decision       # Engine, pipeline, candidates, evaluator
sena-intelligence   # Orchestrator, local, AI coordination
sena-fsm            # Machine, states, transitions
sena-behavior       # Tree, nodes (sequence/selector/priority/parallel), blackboard
sena-utility        # AI, scoring, curves
sena-llm            # Planner, structured output, validation
sena-vlm            # Processor, analysis
sena-ai-provider    # Ollama, OpenAI, Anthropic + circuit breaker, rate limiter
sena-ai-orchestrator# Router, budget, fallback
sena-threat         # Assessor, detector, profiles
sena-risk           # Evaluator, factors
sena-action-planner # Planner, executor, validator
sena-swarm          # Registry, formation, lifecycle
sena-group          # Group, membership, coordination, status
sena-group-task     # Board, assignment, dependencies, ownership
sena-assistance     # Request, matching, dispatch, lifecycle
sena-handoff        # Request, context, transfer, validation, rollback
sena-group-comm     # Message, routing, delivery, priority
sena-resource       # Inventory, reservation, transfer, allocation
sena-group-memory   # Experience, storage, retrieval, sharing
sena-group-evaluator# Metrics, evaluation, strategy, reports
sena-memory         # Hierarchy, lifecycle, access
sena-experience     # Capture, record, reconstruction, outcome
sena-knowledge      # Candidate, extraction, validation, provenance, revocation
sena-retrieval      # Query, ranking, compatibility, search
sena-learning       # Evaluator, candidate, testing, rollout, rollback
sena-strategy       # Strategy, version, execution, evaluation
sena-storage        # Database, migrations, backup, repository
```

---

## Roadmap

### Phase 1: Core Stability (Current)
- [x] Core types, events, commands, protocol
- [x] Configuration system with profiles
- [x] Observability (logging, metrics, tracing, decision traces)
- [x] Agent runtime with lifecycle, perception, task management
- [x] Azalea client adapter with action executor
- [x] Perception processing (entities, blocks, threats)
- [x] Navigation (pathfinding, movement, obstacles)
- [x] Action system (executor + 9 categories)
- [x] Policy engine with safety gate
- [x] Decision engine with pipeline
- [x] FSM, Behavior Tree, Utility AI
- [x] LLM/VLM integration framework
- [x] AI provider abstraction (Ollama, OpenAI, Anthropic)
- [x] Threat assessment & risk evaluation
- [x] Action planner with validation
- [x] Swarm registry, formation, lifecycle
- [x] Group management, task board, assistance, handoff
- [x] Resource coordination, group communication
- [x] Group memory, evaluator
- [x] Memory hierarchy, experience, knowledge engine
- [x] Retrieval, learning, strategy management
- [x] SQLite storage with migrations, backup

### Phase 2: Integration & Testing (Next)
- [ ] **Integration tests** for full agent lifecycle
- [ ] **Simulation harness** for deterministic testing
- [ ] **Multi-agent scenarios** (mining crew, combat squad, exploration party)
- [ ] **LLM provider integration** (Ollama local, OpenAI remote)
- [ ] **VLM integration** (screenshot pipeline, visual analysis)
- [ ] **Performance benchmarks** (decision latency, memory usage)
- [ ] **Stress testing** (10+ agents, complex scenarios)
- [ ] **Documentation** (API docs, architecture guides, tutorials)

### Phase 3: Advanced Features
- [ ] **Distributed deployment** (multi-process, gRPC/TCP)
- [ ] **Web dashboard** (real-time agent/group visualization)
- [ ] **Discord/Telegram integration** (remote monitoring/commands)
- [ ] **Modded server support** (Forge/Fabric capability mapping)
- [ ] **Advanced learning** (meta-learning, curriculum)
- [ ] **Cross-server knowledge transfer** (federated learning)
- [ ] **Natural language interface** (chat → task translation)

### Phase 4: Production Hardening
- [ ] **Formal verification** of safety gate
- [ ] **Chaos engineering** (network partitions, server crashes)
- [ ] **Security audit** (prompt injection, memory poisoning)
- [ ] **Compliance** (server rule adherence, anti-cheat compatibility)
- [ ] **Release automation** (semantic versioning, changelogs)

---

## Known Problems & Limitations

### Architecture
| Issue | Severity | Status |
|-------|----------|--------|
| **No distributed implementation yet** | High | Phase 3 |
| Single-process only; no multi-machine support | | |
| **No formal verification of safety gate** | Critical | Phase 4 |
| Safety logic tested but not formally proven | | |
| **Memory growth unbounded** | Medium | Planned |
| No automatic cleanup of old experiences/knowledge without manual config | | |

### Agent Runtime
| Issue | Severity | Status |
|-------|----------|--------|
| **Azalea version coupling** | Medium | Ongoing |
| Tied to specific Azalea version; updates may break adapter | | |
| **No combat AI beyond basic melee** | High | Planned |
| No ranged combat tactics, no shield timing, no combo attacks | | |
| **Pathfinding in complex structures** | Medium | Planned |
| Struggles with multi-floor buildings, scaffolding, water currents | | |
| **Inventory management simplistic** | Medium | Planned |
| No smart sorting, auto-crafting chains, shulker box handling | | |

### Intelligence
| Issue | Severity | Status |
|-------|----------|--------|
| **LLM planning not battle-tested** | High | Phase 2 |
| Prompt engineering incomplete; structured output parsing fragile | | |
| **VLM not implemented** | High | Phase 2 |
| Processor exists but no provider integration (GPT-4V, LLaVA, etc.) | | |
| **Strategy learning untested** | High | Phase 2 |
| Candidate generation, testing, rollout pipelines exist but unvalidated | | |
| **Knowledge validation thresholds arbitrary** | Medium | Planned |
| No empirical tuning of confidence/trust thresholds | | |

### Swarm/Group
| Issue | Severity | Status |
|-------|----------|--------|
| **No leader election protocol** | Medium | Planned |
| Leader assigned manually; no automatic failover | | |
| **Task assignment not optimal** | Medium | Planned |
| Greedy capability matching; no global optimization | | |
| **Cross-group coordination limited** | Medium | Planned |
| Swarm-level coordination basic; no resource sharing between groups | | |
| **Communication reliability** | Medium | Planned |
| No message acknowledgment/retry for critical messages | | |

### Memory & Knowledge
| Issue | Severity | Status |
|-------|----------|--------|
| **Vector search not implemented** | Medium | Planned |
| Only structured metadata search; no semantic similarity | | |
| **Knowledge revocation propagation** | High | Phase 2 |
| Revoked knowledge may persist in agent caches until sync | | |
| **Experience replay not implemented** | Medium | Planned |
| No batch learning from historical data | | |

### Infrastructure
| Issue | Severity | Status |
|-------|----------|--------|
| **No CI/CD pipeline** | High | Phase 2 |
| GitHub Actions not configured | | |
| **No benchmark suite** | Medium | Phase 2 |
| No automated performance regression detection | | |
| **Limited error recovery** | Medium | Planned |
| Some error paths leave agent in undefined state | | |
| **No hot-reload for config/strategies** | Low | Planned |
| Requires restart for most changes | | |

---

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Run tests: `cargo test --workspace`
4. Check formatting: `cargo fmt --check`
4. Lint: `cargo clippy --workspace -- -D warnings`
5. Commit: `git commit -m 'Add amazing feature'`
6. Push: `git push origin feature/amazing-feature`
7. Open a Pull Request

### Code Standards
- Rust 2021 edition
- `cargo fmt` / `cargo clippy` clean
- Documentation for all public APIs
- Tests for new functionality
- Safety-first: all actions must pass safety gate

---

## License

Licensed under either of:
- MIT license ([LICENSE-MIT](LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))

at your option.

---

## Acknowledgments

- **Azalea** - The excellent Rust Minecraft client library
- **Bevy ECS** - Entity Component System powering Azalea
- **Tokio** - Async runtime
- **Serde** - Serialization framework
- **Tracing** - Structured logging & diagnostics
- **SQLx** - Async SQL toolkit

---

## Support

- **Issues**: [GitHub Issues](https://github.com/pal3241/Sena-rust/issues)
- **Discussions**: [GitHub Discussions](https://github.com/pal3241/Sena-rust/discussions)
- **Security**: Report vulnerabilities privately via GitHub Security Advisories

---

*Built with ❤️ in Rust for the Minecraft automation community.*