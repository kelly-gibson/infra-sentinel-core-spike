//! sentinel — SPIKE
//!
//! Exploration scaffold for Sentinel-Core (SENTINEL-SPEC §4.1, §5.4): the
//! validating chokepoint between Logic and the kernel. Two pieces:
//!   1. `validate_manifest` — the manifest check, which must be obviously
//!      correct on inspection (§5.4), the way ELF parsing is not.
//!   2. `topology` — the authoritative process graph (§4.1), held in
//!      fixed-capacity tables with no allocator and no external crates.
//! Throwaway prototyping code; Logic and the kernel ABI are out of scope.

#![cfg_attr(not(test), no_std)]
#![allow(dead_code)]

/// Mirror of SENTINEL §5.1 / §5.4. Consolidate into a `halos-abi` crate later.
pub mod abi {
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub struct ProcessId(pub u64);

    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
    pub struct Epoch(pub u64);

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    pub enum ProgramAbi {
        SystemVAmd64,
        HalosNative { root_frame_size: u32, initial_state: u32 },
    }

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    pub enum SegmentPerms {
        ReadOnly,
        ReadWrite,
        ReadExecute,
    }

    #[derive(Copy, Clone, Debug)]
    pub struct Segment {
        pub virt_addr: u64,
        pub file_size: u64,
        pub mem_size: u64,
        pub source_offset: u64,
        pub perms: SegmentPerms,
    }

    pub const MAX_SEGMENTS: usize = 16;

    #[derive(Copy, Clone, Debug)]
    pub struct Manifest {
        pub abi: ProgramAbi,
        pub entry_point: u64,
        pub segment_count: usize,
        pub segments: [Option<Segment>; MAX_SEGMENTS],
        pub stack_size: u64,
    }
}

/// Validation outcome. Each variant names exactly one violated condition, so the
/// validator reads as a checklist (§5.4).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ValidationError {
    SegmentCountOverflow,
    MemSmallerThanFile,
    SegmentsOverlap,
    EntryNotInExecutableSegment,
    StackTooLarge,
    AbiNotHostable,
}

/// Largest process stack Core will admit (placeholder bound for the spike).
pub const MAX_STACK_BYTES: u64 = 8 * 1024 * 1024;

/// Validate a Berth-produced manifest. Must be cheap and self-evidently correct.
///
/// SPIKE TODO (§5.4, v0.4): for every present segment check `mem_size >=
/// file_size`; reject any pair of overlapping `[virt_addr, virt_addr+mem_size)`
/// ranges; require `entry_point` to fall inside a ReadExecute segment; for
/// SystemVAmd64 require `stack_size <= MAX_STACK_BYTES`; reject `HalosNative`
/// until that path ships (AbiNotHostable). W^X needs no check — it is
/// unrepresentable in `SegmentPerms`.
pub fn validate_manifest(m: &abi::Manifest) -> Result<(), ValidationError> {
    let _ = m;
    todo!("spike: structural manifest checks")
}

/// Authoritative process topology (§4.1): structure only, no interpretation.
pub mod topology {
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub struct NodeId(pub u64);

    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub enum LifecycleState {
        Loading,
        Running,
        Crashed,
        Restarting,
        Dead,
    }

    /// Typed relationship between nodes. Core stores these but does not interpret
    /// the difference — that is Logic's job.
    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    pub enum EdgeKind {
        Link,
        Monitor,
        DependsOn,
        MemberOf,
        Observes,
    }

    #[derive(Copy, Clone, Debug)]
    pub struct Node {
        pub id: NodeId,
        pub state: LifecycleState,
    }

    #[derive(Copy, Clone, Debug)]
    pub struct Edge {
        pub from: NodeId,
        pub to: NodeId,
        pub kind: EdgeKind,
    }

    pub const MAX_NODES: usize = 64;
    pub const MAX_EDGES: usize = 256;

    /// Fixed-capacity graph — no allocator, mirroring the spec's
    /// `[Option<_>; N]` discipline.
    pub struct Topology {
        nodes: [Option<Node>; MAX_NODES],
        edges: [Option<Edge>; MAX_EDGES],
        node_count: usize,
        edge_count: usize,
    }

    impl Topology {
        pub const fn new() -> Self {
            Self {
                nodes: [None; MAX_NODES],
                edges: [None; MAX_EDGES],
                node_count: 0,
                edge_count: 0,
            }
        }

        /// SPIKE TODO (§7 structural invariants): insert a node; reject a
        /// duplicate NodeId or a full table.
        pub fn create_node(&mut self, _node: Node) -> Result<(), ()> {
            todo!("spike: insert with dup / full checks")
        }

        /// SPIKE TODO: insert an edge only if both endpoints exist — the
        /// no-dangling-edge invariant.
        pub fn create_edge(&mut self, _edge: Edge) -> Result<(), ()> {
            todo!("spike: insert with endpoint-existence check")
        }
    }

    impl Default for Topology {
        fn default() -> Self {
            Self::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::abi::*;
    use super::*;

    fn seg(virt: u64, file: u64, mem: u64, perms: SegmentPerms) -> Segment {
        Segment { virt_addr: virt, file_size: file, mem_size: mem, source_offset: 0, perms }
    }

    fn manifest_with(segments: &[Segment], entry: u64) -> Manifest {
        let mut arr = [None; MAX_SEGMENTS];
        for (i, s) in segments.iter().enumerate() {
            arr[i] = Some(*s);
        }
        Manifest {
            abi: ProgramAbi::SystemVAmd64,
            entry_point: entry,
            segment_count: segments.len(),
            segments: arr,
            stack_size: 64 * 1024,
        }
    }

    /// SPIKE TARGET — the validator accepts a well-formed manifest and rejects
    /// each malformed case with the matching error. Un-ignore as you implement.
    #[test]
    #[ignore = "spike: implement validate_manifest"]
    fn validator_accepts_good_and_rejects_each_fault() {
        let code = seg(0x40_0000, 0x1000, 0x1000, SegmentPerms::ReadExecute);
        let data = seg(0x60_0000, 0x100, 0x200, SegmentPerms::ReadWrite);
        let good = manifest_with(&[code, data], 0x40_0000);
        assert_eq!(validate_manifest(&good), Ok(()));

        let bad = manifest_with(&[seg(0x40_0000, 0x200, 0x100, SegmentPerms::ReadOnly)], 0x40_0000);
        assert_eq!(validate_manifest(&bad), Err(ValidationError::MemSmallerThanFile));

        let no_exec = manifest_with(&[data], 0x99_9999);
        assert_eq!(
            validate_manifest(&no_exec),
            Err(ValidationError::EntryNotInExecutableSegment)
        );
    }
}
