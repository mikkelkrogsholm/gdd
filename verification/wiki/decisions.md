---
type: engineering-standard
title: GDD decision contracts
description: Decisions that must survive a change to the validator.
tags: [gdd, pdd, verification]
---
# GDD decision contracts

The project maintainer asked for GDD to model and check its own decisions. The stated behavior comes from the validation and agent protocols. The two independent checks cover different questions. [Verus](../gdd-graph.md#gdd-node-rule.kernel) checks the decision functions for all inputs in their contracts. [Rust tests](../gdd-graph.md#gdd-node-rule.routes) challenge the facts that reach those functions. A successful run grants no authority to accept a change.

## Strict evidence gate

At least one required method must be present. Every required result, the model and readiness must pass, with no gaps, for strict success. A known failure dominates uncertainty. A planning run can succeed before evidence exists.

A failing method and an unknown method in either order must give failure. An empty set must give unknown. See [the action](../gdd-graph.md#gdd-node-action.gate) and [the challenge](../gdd-graph.md#gdd-node-scenario.gate).

## Current evidence

Check the selected plan, model, implementation, code revision, provenance and coverage. Only applicable results can affect the decision. Unresolved identity blocks a positive result.

Reusing a successful receipt after changing the implementation or immutable check plan must give unknown. See [the action](../gdd-graph.md#gdd-node-action.evidence) and [the challenge](../gdd-graph.md#gdd-node-scenario.evidence).

## Authorization

Deny host prohibitions, applicable scope violations and applicable rejections. An ambiguous identity cannot gain authority. In explicit mode there must be exactly one applicable approval.

An applicable rejection must prevent a grant even with an approval and a standing mandate. See [the action](../gdd-graph.md#gdd-node-action.authority) and [the challenge](../gdd-graph.md#gdd-node-scenario.authority).

## Parallel writes

Distinct, unordered packages conflict when they overlap on a write resource or share a workspace. Serialization in either direction prevents this specific conflict.

Two unordered writers in one workspace conflict even if they declare different files. See [the action](../gdd-graph.md#gdd-node-action.conflict) and [the challenge](../gdd-graph.md#gdd-node-scenario.conflict).

## Dependency checks

Follow calls forward for context and in reverse for potential consumers. A cycle must terminate. Check the observed sets independently on small graphs.

A three-action chain with a back edge must preserve the transitive caller and terminate. See [the action](../gdd-graph.md#gdd-node-action.impact) and [the challenge](../gdd-graph.md#gdd-node-scenario.impact).
