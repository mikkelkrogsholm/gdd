---
type: engineering-standard
title: PDD report contract
---
# PDD report contract

## Independent challenges

A human reading a PDD text report must be able to distinguish two revisions of
the same plan. Compare each plan ID and revision to the structured PDD result
and the SHA-256 digest of the canonical check record. Challenge with a different
record using the same ID and an unresolved plan. The strict gate and JSON
projection must preserve their meaning.
