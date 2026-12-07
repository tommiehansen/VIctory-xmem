# #633 contiguous postbuild candidate — 2026-12-07

Source a444469bd483515fb57c24899e15df5a4f58aec6, hwrt.rs blob e4ba3a2e69a332c734bbb3952e35d81104b50c58, qualification 601a0e1a3fedc969a954979dd3c03499815a12ac, CI47919457029. Parent public dc54a90cb2baa3d5d95766ca30d742dba7cb6fde. No public pin changes.

The already-qualified singleton remains unchanged. For 2..16 entries, prove same size/readback resources, aligned contiguous 8-byte offsets and GPU addresses (checked arithmetic); assemble sources in a 16-entry stack array. Eliminate heap-backed run, sources, pages and both barrier vectors; same single postbuild query, two transitions and readback copy, identical saved-count update. Every failed proof, large wave, disabled batching and alias/duplicate path retains original behavior. No claim of reduced GPU query count relative to existing batched path.

Native WARP compares exact original, existing singleton and new recorder; guard bytes and size outputs checked for contiguous n=1,2,5,8,16,17 and gapped n=5. 64 recordings per observation, 32 paired A/B and A/A blocks; preserve original singleton n=1/5 gate, 4 uniqueness and 16 monotonic planning gates. 29 strict A/B timing gates and seven A/A controls. No timing claims before completion. Existing #713 cursor CI47918634682 still running when checked.
