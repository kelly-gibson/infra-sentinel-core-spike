# sentinel — spike

Exploration spike for Sentinel-Core (SENTINEL-SPEC §4.1, §5.4): the validating
chokepoint between Logic and the kernel. **Throwaway prototyping code.**
This exploration serves to prototype the shape of the manifest, the process
topology graph residing in sentinel-core, and the manifest validation op within sentinel-core.

## Spike question
Two parts:
1. Can Core's manifest validation be written so its correctness is self-evident
   on inspection? (§5.4) (a flat checklist of structural conditions, each with
   its own error variant).
2. Can the process topology (Node/Edge/Group/Domain, §4.1) enforce its
   structural invariants (no dangling edges, valid containment) with
   `#![no_std]` fixed-capacity storage and no external crates?

## Why it matters
Core is the security pivot: it is the only user-space holder of the construct
capability, and its manifest check is the second of the two independent
validations standing between a parser exploit and a constructed address space.
"Obviously correct on inspection" is a design requirement, so the validator is
worth prototyping to confirm it reads that way.

## What "answered" looks like
- `validator_accepts_good_and_rejects_each_fault` passes, one case per rejection
  path.
- A fixed-capacity `Topology` that rejects duplicate nodes and dangling edges.
- Findings feed the `capability` / `lifecycle` ADRs and the manifest-soundness
  verification target (SENTINEL §9).

## Scope
- In: `validate_manifest`, the `topology` graph skeleton and its invariants.
- Out: Sentinel-Logic and supervision policy, the kernel primitive ABI, IPC.

## Run
```
cargo test
cargo test -- --ignored
```

## Status
Phase: Exploration / Prototyping. Exploratory and discardable. ADRs are the
durable output, which will be tracked in a corresponding issue.
