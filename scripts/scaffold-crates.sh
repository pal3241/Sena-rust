#!/usr/bin/env bash
set -euo pipefail

# Rebuild the 39 workspace members as clean-slate skeletons.
# Run from the repository root after the old crates/ tree has been removed.

crates=(
  sena-core sena-protocol sena-config sena-observability sena-agent
  sena-client sena-perception sena-navigation sena-actions sena-policy
  sena-safety sena-decision sena-intelligence sena-fsm sena-behavior
  sena-utility sena-llm sena-vlm sena-ai-provider sena-ai-orchestrator
  sena-threat sena-risk sena-action-planner sena-swarm sena-group
  sena-group-task sena-assistance sena-handoff sena-group-communication
  sena-resource sena-group-memory sena-group-evaluator sena-memory
  sena-experience sena-knowledge sena-retrieval sena-learning sena-strategy
  sena-storage
)

for name in "${crates[@]}"; do
  mkdir -p "crates/${name}/src"
  cat > "crates/${name}/Cargo.toml" <<EOF
[package]
name = "${name}"
version.workspace = true
edition.workspace = true
license.workspace = true
rust-version.workspace = true

[dependencies]
EOF
  printf '//! %s — clean-slate rebuild.\n' "${name}" > "crates/${name}/src/lib.rs"
done

echo "Scaffolded ${#crates[@]} crates."
