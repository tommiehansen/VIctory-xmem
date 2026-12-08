# PR reset inventory — 2026-12-08

Historical upstream records. Never merge historical branches into new main. Preserve original heads. Review sequentially; do not reopen old PRs. All open entries are closure targets, not a publication queue. Merged entries require source-equivalence audit on current main. Closed #773 permanently excluded. New PR only after fresh-base qualification.

|PR|Original state|Head branch|Head SHA|Title|
|---|---|---|---|---|
|[217](https://github.com/lobomfz/VIctory-xmem/pull/217)|open|perf/radv-shown-cursor|52b3ad4f443dd3030b7a9a2cc7346ad7ec3b85d4|Perf: RADV - Reuse the cached mapping cursor|
|[218](https://github.com/lobomfz/VIctory-xmem/pull/218)|merged|perf/bvh-arena-uav-batching|e81f49c7281bc065593fa6e147e3a8388c9b47af|Perf: HWRT - Batch independent BVH arena updates|
|[219](https://github.com/lobomfz/VIctory-xmem/pull/219)|merged|perf/bvh64-native-pointer|766997bb5a9fa8bd468772934aa1f03987f9fce2|Perf: HWRT - Encode the native BVH64 mirror base before shader execution|
|[220](https://github.com/lobomfz/VIctory-xmem/pull/220)|merged|perf/by-address-prefix-refresh|085634f710e02c4c5159f1c286159a12dd9ad4a6|Perf: GPU - Stop refreshing covered by-address copies|
|[221](https://github.com/lobomfz/VIctory-xmem/pull/221)|merged|perf/residency-migration-cadence|0b3d41517d7ef603d7793e73e73a6214afda482a|Perf: GPU - Defer residency candidate construction until a migration tick|
|[222](https://github.com/lobomfz/VIctory-xmem/pull/222)|open|perf/radv-dirty-range-sort|268c1737520d004154d46241c22218f7ebd6c79e|Perf: RADV - Skip sorting ordered dirty ranges|
|[223](https://github.com/lobomfz/VIctory-xmem/pull/223)|closed draft|experiment/bvh-shader-barrier|15fffc0b55e40b660570533be6f9af0133b991fe|Perf: HWRT - Try shader-scoped synchronization before native BVH tests|
|[224](https://github.com/lobomfz/VIctory-xmem/pull/224)|closed draft|experiment/bvh-batch-reveal|74941319b84e28a8041e3026b6f8434ba7535494|Perf: RADV - Try grouped guest-page reveals|
|[225](https://github.com/lobomfz/VIctory-xmem/pull/225)|closed draft|experiment/bvh-fresh-kernel|c60d663979f487460a6904198caef0914b335f9c|Perf: HWRT - Try a write-only kernel for fresh BVH arena updates|
|[227](https://github.com/lobomfz/VIctory-xmem/pull/227)|merged|perf/bvh-write-journal-cursor|28c280c4a58cb8537c6be3b81dd8dd90f4a7b463|Perf: HWRT - Walk BVH write notes in page order|
|[231](https://github.com/lobomfz/VIctory-xmem/pull/231)|merged|perf/cache-user-data-rows|966784d8ed1ddf758d90eef87b9c07b0e94b0605|Perf: Shader - Reuse shader user-data loads by constant-buffer row|
|[232](https://github.com/lobomfz/VIctory-xmem/pull/232)|merged|perf/guest-address-lowering|fdfc125376e2f46184a63f1c8e8371d89557ea4c|Perf: Shader - Shorten guest-memory descriptor selection for shader writes|
|[233](https://github.com/lobomfz/VIctory-xmem/pull/233)|closed|perf/radv-local-bo-list|d93da4ff8eac7851fcb208b6d61741fc407bb28e|Perf: RADV - Skip the unified-memory BO scan for a single owner|
|[240](https://github.com/lobomfz/VIctory-xmem/pull/240)|merged|experiment/bvh-fault-lookahead|d3d912f7efff9a11c395c61aa137ff21073a3e7e|Perf: HWRT - Prefill nearby guest BVH directory entries after demand faults|
|[241](https://github.com/lobomfz/VIctory-xmem/pull/241)|closed draft|experiment/host-send-ahead-limit|42d8f9c39585715c95d026466fa1cc4864d4954d|Perf: GPU - Make the host submission backlog limit configurable|
|[242](https://github.com/lobomfz/VIctory-xmem/pull/242)|closed draft|experiment/bvh-recent-residency-hints|d8702d8ccde9ed692ef04b3eebc8deb6d2f0dce9|Perf: HWRT - Expire stale VRAM heat hints from retained built BVHs|
|[243](https://github.com/lobomfz/VIctory-xmem/pull/243)|closed draft|experiment/skip-sentinel-memory-faults|2203f5c021e97c1cb812cd1edb22d7b2b2bc9f4d|Perf: Shader - Skip unserviceable shader memory fault reports on demand|
|[247](https://github.com/lobomfz/VIctory-xmem/pull/247)|merged|perf/batch-card-readback|9b660b751f99578a9b7714a1742f3e9c6fa77fcc|Perf: GPU - Batch contiguous GPU readback of guest memory|
|[248](https://github.com/lobomfz/VIctory-xmem/pull/248)|closed|perf/skip-staging-for-copied-textures|a7a2884ff54f205abb307ce524f674d312155ded|Perf: GPU - Skip staging for fully GPU-written texture uploads|
|[301](https://github.com/lobomfz/VIctory-xmem/pull/301)|merged|perf/t00-guest-memory-benchmark|fda8fa091a47e22b715c3f0e8b2fc29f53887db6|Feat: Benchmark - Compare guest-memory latency across access paths|
|[302](https://github.com/lobomfz/VIctory-xmem/pull/302)|merged|perf/t01-uniform-guest-loads|1fc613876a7796dc09ed331f83e6eac376e494f9|Perf: Shader - Use uniform handles for proven scalar guest loads|
|[303](https://github.com/lobomfz/VIctory-xmem/pull/303)|open|perf/t02-observe-page-access|0d36619b720ad447f8bb8d40e2656945695cb0a9|Feat: GPU - Observe physical-page access and rank eligible VRAM promotions|
|[304](https://github.com/lobomfz/VIctory-xmem/pull/304)|merged|perf/t05-descriptor-copy-spans|3c3c20ed485e2a2c91e71ec43c68a7f98bdbc2af|Perf: GPU - Maintain descriptor copy spans as slots change|
|[305](https://github.com/lobomfz/VIctory-xmem/pull/305)|merged|perf/t01-global-load-clusters|44f5b82d2dff916ad38acda1ecb250b0dce3d398|Perf: Shader - Share directory lookups across proven same-page guest-load clusters|
|[308](https://github.com/lobomfz/VIctory-xmem/pull/308)|open|perf/t07-record-refresh-front|6502c1857b804de2da8b0b30b8304a0205ec66cf|Perf: GPU - Reuse closed command lists’ wide refresh summaries|
|[309](https://github.com/lobomfz/VIctory-xmem/pull/309)|merged|perf/phase2-ray-hit-parity|70caaf5711c651521eb3e94577273e2abb55cae4|Test: HWRT - Compare native ray queries with guest traversal fixtures|
|[310](https://github.com/lobomfz/VIctory-xmem/pull/310)|merged|perf/phase3-bake-sources|83cfa8a30916ea5dbdc93786a1d45e79da96dbc3|Perf: GPU - Limit pre-bake work to prepared texture sources|
|[311](https://github.com/lobomfz/VIctory-xmem/pull/311)|merged|perf/phase3-hidden-alias-reuse|3b73abe8beec759fd0b4b64c6893a4abfc923179|Perf: RADV - Reuse identical hidden GPU-only alias records|
|[312](https://github.com/lobomfz/VIctory-xmem/pull/312)|open draft|perf/phase3-scoped-watch|d34f1cb433b891a84f6740ac2b644a8c7dedc916|Perf: GPU - Scope standalone ahead queries to covered page ranges|
|[313](https://github.com/lobomfz/VIctory-xmem/pull/313)|open|perf/phase3-frame-texture-budget|da258aba497b33049a274be866f0fedba300e317|Perf: GPU - Eliminate redundant texture streaming queue work|
|[322](https://github.com/lobomfz/VIctory-xmem/pull/322)|open|tools/benchmark-suite|d68eb98d9a27b679789dbe0443fe60c546fe1f78|Feat: Tools - Add standalone Rust synthetic benchmark suite|
|[351](https://github.com/lobomfz/VIctory-xmem/pull/351)|open|perf/shader-cluster-shifts-saddr|c3c3f663743d0f71e29bad1c478f78ac86a3cb43|Perf: GPU - Cluster shifted and strided vector guest loads|
|[352](https://github.com/lobomfz/VIctory-xmem/pull/352)|open|perf/shader-wide-smem-uniform-shifts|8dfee4322d34abd25b89ccbdd56e68b80a900dc3|Perf: GPU - Share wide SMEM page lookups|
|[356](https://github.com/lobomfz/VIctory-xmem/pull/356)|open draft|perf/adaptive-vram-pressure|283362df6df59432f650da185e20d779d1be8b97|Feat: GPU - Adapt guest VRAM room with hysteresis and delayed-release damping|
|[381](https://github.com/lobomfz/VIctory-xmem/pull/381)|open|codex/watch-clean-bitmap|628694f5f22b78aa0cdebb4342be27452703c955|Perf: GPU - Check clean guard ranges one bitmap word at a time|
|[399](https://github.com/lobomfz/VIctory-xmem/pull/399)|merged|perf/bitcode-opt-alloc-hash|6c77cd26175778eb3e94b3b6ce36b0904c5fc959|Perf: Shader - Eliminate per-block allocations and SipHash in bitcode::opt|
|[402](https://github.com/lobomfz/VIctory-xmem/pull/402)|open draft|perf/structure-flat-defs-bdd-scratch|e4391d3a3c2238e6c074910755b58f537f2eec22|Perf: Shader - Eliminate duplicate IDOMs, hash lookups, and BDD scratch allocations|
|[404](https://github.com/lobomfz/VIctory-xmem/pull/404)|closed|perf/ir-build-unspill-alloc|481ed08485a37514d3367cb2bcf7f8ed85a0331c|Perf: Shader - Cut per-instruction allocations and map lookups in IR|
|[408](https://github.com/lobomfz/VIctory-xmem/pull/408)|open draft|perf/texture-scoped-barriers|fd5767fbe8951517566311563c73815bba63a7c3|Perf: GPU - Forward texture enhanced barriers as resource-scoped host barriers|
|[429](https://github.com/lobomfz/VIctory-xmem/pull/429)|open draft|perf/rt-freed-gathered|e87baf38630821b742c7e0db97caaeaec2c3d915|Perf: HWRT - Batch structure invalidation and adapt address indexing|
|[452](https://github.com/lobomfz/VIctory-xmem/pull/452)|open draft|perf/rt-remap-snapshots|139bd0cd7837ce7f6ad35124e96fdc229efe559a|Perf: HWRT - Reuse immutable BLAS remap snapshots|
|[467](https://github.com/lobomfz/VIctory-xmem/pull/467)|merged|codex/reuse-guest-pages|013d6a3cb133ded9996f8c6011aff3349dbfa26e|Perf: Shader - Reuse guest page-directory lookups across provable offsets|
|[469](https://github.com/lobomfz/VIctory-xmem/pull/469)|open|codex/mesh-output-counts|755d41d801029b91c9f169af6dd954e9d65c26f0|Perf: Shader - Experiment with fixed mesh output limits and index initialization|
|[528](https://github.com/lobomfz/VIctory-xmem/pull/528)|merged|fix/shell-switch-policy|f289c1e6a6f015d009c9ec2621e7b66ddad205a8|Fix: Xtask - Recognize documented launcher switch reads|
|[539](https://github.com/lobomfz/VIctory-xmem/pull/539)|merged|codex/benchmark-source-policy|05d8bb6c7497d30f9eebbaa3d20e10a6cf8d6d83|Fix: Xtask - Admit portable Vulkan benchmark sources|
|[545](https://github.com/lobomfz/VIctory-xmem/pull/545)|merged|review-split/402-mechanical|ccfd8463fef495ec0629b4814cb9fa0dce324765|Perf: Shader - Isolate structural tables and dominator reuse|
|[546](https://github.com/lobomfz/VIctory-xmem/pull/546)|merged|review-split/404-cfg-fix|201e3166e905dc5b5ad849673bc5d48463b8a2e5|Fix: Shader - Prune unreachable CFG blocks before SSA|
|[547](https://github.com/lobomfz/VIctory-xmem/pull/547)|merged|review-split/404-perf-only|13599691e0129fda41dcda72a33e25ecae1642bc|Perf: Shader - Isolate IR allocations and preserve diagnostics|
|[565](https://github.com/lobomfz/VIctory-xmem/pull/565)|open|perf/packed-bc7-bmi2|11197f46d6d15f407913e741d10f58c41001483c|Perf: Formats - Port packed BMI2 BC7 reconstruction with XMEM rotation fix|
|[568](https://github.com/lobomfz/VIctory-xmem/pull/568)|open|tools/benchmark-vulkan-upstream|53e7ddcad63790036ff190fdc6dfe2f7c273b6d3|Feat: Tools - Integrate Benchmark Suite with production Vulkan and Nextgen CI|
|[572](https://github.com/lobomfz/VIctory-xmem/pull/572)|merged|perf/descriptor-lock-cache-lines|a09c8bd9cdba3094f24fabcf5f77e7890228ad59|Perf: GPU - Isolate hot descriptor lock stripes on cache lines|
|[574](https://github.com/lobomfz/VIctory-xmem/pull/574)|open draft|perf/rdna-half-local-wave32|e622fd4b02dfea9e86b87dd5eca1868b0777da36|Perf: Shader - Experiment with exact half-local Wave32 on RDNA|
|[579](https://github.com/lobomfz/VIctory-xmem/pull/579)|open|perf/idle-dynamic-reclamation|19c66a600cb95147ecf9f718705e8c0a6adcb638|Perf: GPU - Reclaim resources held by released dynamic descriptor slots|
|[580](https://github.com/lobomfz/VIctory-xmem/pull/580)|open|perf/guard-placeholder-region-cache|de8eeb5ef7083d6d7dad57755ef435456f927f51|Perf: GPU - Avoid repeated placeholder queries within uncommitted regions|
|[581](https://github.com/lobomfz/VIctory-xmem/pull/581)|open|perf/write-watch-reservation-hints|3aebe86a6d004b667d0a92ba2c5e505424a2ebf1|Perf: GPU - Avoid known cross-reservation write-watch queries|
|[582](https://github.com/lobomfz/VIctory-xmem/pull/582)|open|perf/remap-borrowed-runs|07ce1a9ebad83012fa882c5e6fb5070b5dd1496d|Perf: HLE - Avoid remap run allocations inside mapping locks|
|[584](https://github.com/lobomfz/VIctory-xmem/pull/584)|open draft|test/exact-dxil-folds|8103eb819b46406db45dbf31678e9848da3b7635|Perf: Shader - Exact integer DXIL simplifications|
|[585](https://github.com/lobomfz/VIctory-xmem/pull/585)|open draft|test/dominant-heap-refresh|cc602bfbb2e88234a74eaad500dbf71969288920|Perf: GPU - Experiment with opt-in priority for large refresh copy parts|
|[586](https://github.com/lobomfz/VIctory-xmem/pull/586)|open draft|test/native-packed-fp16|f3e3a3d440f111eb33b7f6fe539b1ff7512fc3ac|Perf: Shader - Experiment with native packed FP16 chains on RDNA|
|[590](https://github.com/lobomfz/VIctory-xmem/pull/590)|merged|fix/sdk-incomplete-install-583|cd1b5d37bbfe469b18ab955f6aeb3c45473283cb|Fix: Setup - Recover incomplete Windows SDK installations|
|[592](https://github.com/lobomfz/VIctory-xmem/pull/592)|merged|fix/gameinput-synthetic-tests-357|bd38ce49b6efaaf3d0ff91297c5a83ef6211d5db|Test: HLE - Isolate GameInput fixtures from host input settings|
|[595](https://github.com/lobomfz/VIctory-xmem/pull/595)|open draft|perf/hwrt-quant24-snapshot|c511a0a87da044ff14dd4fac125a30b6e2a0c3f6|Perf: HWRT - Decode Quant24 vertices with exact CPU vectorization|
|[598](https://github.com/lobomfz/VIctory-xmem/pull/598)|open draft|perf/phase8-exact-loop-hoist-20261205|d92b12a84af1188020920c12404e5dc55c1dcf8d|Perf: Shader - Hoist exact invariant integer arithmetic out of natural loops|
|[599](https://github.com/lobomfz/VIctory-xmem/pull/599)|open|perf/phase8-thin-split-20261205|4e6dfd69202d659e798884fcda4ca3009992316e|Perf: GPU - Parallelize translation of eligible large thin command lists|
|[601](https://github.com/lobomfz/VIctory-xmem/pull/601)|open|perf/phase10-resolved-production-20261205|6011185e00a53d29cba91ff02cef9099ae18da23|Perf: GPU - Resolve eligible copied compute texture records at bind time|
|[602](https://github.com/lobomfz/VIctory-xmem/pull/602)|open draft|perf/phase8-rt-geometry-current-20261205|4a81cd84f3444c70828af9ea23a334df0b921a08|Perf: HWRT - Avoid temporary layout allocations during refits|
|[603](https://github.com/lobomfz/VIctory-xmem/pull/603)|merged|fix/dstorage-source-diagnostics-470|2f5153a5f04406242e2bffc8b0ba12b6882a7691|Fix: DStorage - Identify source files when decompression fails|
|[604](https://github.com/lobomfz/VIctory-xmem/pull/604)|open draft|perf/phase8-gpu-detile-upstream-20261205|a539786ed564a3344d42099292d68b98ffe7437f|Perf: GPU - Experimental GPU texture detiling with CPU fallback|
|[606](https://github.com/lobomfz/VIctory-xmem/pull/606)|open draft|perf/phase12-descriptor-local-reuse-20261205|716f22ef5a837617eb67c06ad9f4e62c21eaa933|Perf: Shader - Experiment with block-local descriptor reuse|
|[608](https://github.com/lobomfz/VIctory-xmem/pull/608)|open draft|perf/phase12-event-dirty-shadows-20261205|1ce55c1d14bb42d4749595420f9d66510f1bbe76|Perf: GPU - Prototype event-driven resident shadow dirty queue|
|[609](https://github.com/lobomfz/VIctory-xmem/pull/609)|merged|fix/mingw-pathcch-453|d08ca7843d5cefff3ad43c2a9b8c48a2b49430b4|Fix: VKD3D - Build with older MinGW PathCch headers|
|[610](https://github.com/lobomfz/VIctory-xmem/pull/610)|merged|fix/setup-tool-diagnostics-479|9e04126e9e0a6ed71d0b202f37f63d4916df082a|Fix: Setup - Recognize distro WIDL tools and explain missing dependencies|
|[617](https://github.com/lobomfz/VIctory-xmem/pull/617)|open draft|perf/phase12-semantic-relocation-production-20261205|0af94d7afcdb415eb4593197fe52b05382ee5943|Perf: Shader - Experiment with single-walk heap relocation scans|
|[618](https://github.com/lobomfz/VIctory-xmem/pull/618)|open draft|perf/phase12-owned-geometry-generations-20261205|2bbf09d06d18dd6e21c089243f5765925f121587|Perf: Defer immutable geometry generation uploads to first submitted reader|
|[620](https://github.com/lobomfz/VIctory-xmem/pull/620)|merged|fix/configurable-swap-limit-451|91e9a8d34dc624d038d481963026699c8d387ddb|Run: Make the per-session swap limit configurable|
|[630](https://github.com/lobomfz/VIctory-xmem/pull/630)|open draft|perf/phase12-semantic-lane-batch-20261205|9f1d386c5c2e73b8021cacdf3261f1b2424b14a8|Perf: Shader - Batch independent split-wave lane reads|
|[631](https://github.com/lobomfz/VIctory-xmem/pull/631)|merged|docs/distrobox-audio-loading-619|42bd39b21f8b210030f0ca8ab0a52155927fc502|Docs: Troubleshoot infinite story loading in Arch Distrobox|
|[633](https://github.com/lobomfz/VIctory-xmem/pull/633)|open draft|perf/hwrt-wave-command-graph-20261205|9736bcd5dc71edbd637067dda4ee1e5d889867cf|Perf: HWRT - Reuse ordered build-wave scratch and batch compacted-size queries|
|[634](https://github.com/lobomfz/VIctory-xmem/pull/634)|open draft|perf/hwrt-sanitize-graph-20261205|2024aaf265fea33152f40992527debe52452e90b|Perf: HWRT - Fuse compatible production geometry sanitation dispatches|
|[645](https://github.com/lobomfz/VIctory-xmem/pull/645)|open|prc/stride-buffer-lifetime-20261205|8f757814dd7c28bf3f1f8ce202d6493a74006544|Fix: GPU - Retain every rebound stride table until list reset|
|[646](https://github.com/lobomfz/VIctory-xmem/pull/646)|open|perf/bounded-relative-vgpr-20261205|60c334c8371cb1c86ead7f93e102dee4fc4b77d5|Perf: Shader - Bound relative VGPR addressing before SSA expansion|
|[647](https://github.com/lobomfz/VIctory-xmem/pull/647)|open|perf/empty-edge-20261206|ef0dd14ba96acd360f07a04ee57be4beda12ad93|Perf: Shader - Opt-in empty-edge CFG elimination with exact execution coverage|
|[648](https://github.com/lobomfz/VIctory-xmem/pull/648)|open draft|perf/loop-abort-join-20261206|25d0a843488ac92f368a63801d7bd944f748c94c|Perf: Shader - Join proven compute loop exits without changing safety aborts|
|[650](https://github.com/lobomfz/VIctory-xmem/pull/650)|open draft|perf/batch-list-recycle-20261206|169bd74fa1617eba2a74eeee9b9369ed83fc3a59|Perf: Batch completed host-list recycling|
|[651](https://github.com/lobomfz/VIctory-xmem/pull/651)|open|perf/phase13-mapping-views-20261206|62e9f08e59edda437335b8bb58d818ad7bae8218|Perf: Batch contiguous XMEM page-view registration|
|[652](https://github.com/lobomfz/VIctory-xmem/pull/652)|open draft|perf/phase13-announced-shadow-feed-20261206|8c0b33db69e626c9503ade1ad3113b978e411e55|Perf: Credit announced shadow writes with independent freshness validation|
|[653](https://github.com/lobomfz/VIctory-xmem/pull/653)|open draft|perf/phase13-vulkan-texture-compute-20261206|ef184eef90667f5d9eb149a4f7bfaa78be490b12|Feat: Optional direct Vulkan texture compute substage|
|[655](https://github.com/lobomfz/VIctory-xmem/pull/655)|open|perf/phase13-linear-texture-stream-20261206|dcbc7c9a6b104f146ad86969774caf9530a88b80|Perf: Texture - Stream proven tight linear uploads directly into staging|
|[656](https://github.com/lobomfz/VIctory-xmem/pull/656)|open|perf/phase13-mesh-lane-count-20261206|5917d4af18b73e1954f88cbfebfe6bdb7bbe1348|Perf: Mesh - Fold literal Wave32 lane counts to the console lane index|
|[657](https://github.com/lobomfz/VIctory-xmem/pull/657)|open|perf/phase13-direct-twin-copy-20261206|c32f9c82935e91e9b3fb5608018044f6aac34b99|Perf: Texture - Bypass intermediate buffer for compatible committed twin copies|
|[659](https://github.com/lobomfz/VIctory-xmem/pull/659)|open|perf/phase13-bc-band-stream-20261206|c1ec4ace244832bb8df6b49e97309ca564ab231b|Perf: Texture - Stream Large BC tile bands into mapped staging|
|[660](https://github.com/lobomfz/VIctory-xmem/pull/660)|open|perf/phase13-mesh-wave64-count-20261206|e61fdabe4d2dde49e845274f71c8f39a7e28bb27|Perf: Mesh - Replace literal Wave64 half-mask counts with clamped lane arithmetic|
|[662](https://github.com/lobomfz/VIctory-xmem/pull/662)|open|fix/committed-texture-prelude-alias-20261206|dc104d6330671fb8bd94de96183fc4977746b726|Fix: GPU - Avoid aliasing barriers for independently committed texture uploads|
|[663](https://github.com/lobomfz/VIctory-xmem/pull/663)|open|btd/dr7-mesh-cost-profile-20261206|bc6757a004a4ffa114ef2dd75eb9288816713738|Diagnostics: Rank mesh pipeline costs using fence-retired GPU timestamps|
|[664](https://github.com/lobomfz/VIctory-xmem/pull/664)|open draft|up/btd-position-first-clip-20261206|ef1fd4f05123c1767f7136a55e5c778a48060ab9|Perf: Shader - Defer mesh attributes until conservative primitive visibility is known|
|[670](https://github.com/lobomfz/VIctory-xmem/pull/670)|open draft|up/btd-early-reject-20261206|276f3409971f54366daba5d1fbd92101571d5da7|Perf: Shader - Scoped early depth rejection for read-only mesh pixel shaders|
|[672](https://github.com/lobomfz/VIctory-xmem/pull/672)|open|up/btd-compute-wait-coverage-20261206|bc5aed05433801018a9f19e3a5f98a309e46cbd2|Perf: GPU - Elide adjacent identical compute UAV waits|
|[691](https://github.com/lobomfz/VIctory-xmem/pull/691)|open draft|prc/dr14-hwrt-foundation-clean-20261206|e6f13947fe984f48ece345c4341dc6abc3ac85ec|Perf: HWRT - Lift proven software traversal loops to native ray queries|
|[692](https://github.com/lobomfz/VIctory-xmem/pull/692)|open|perf/single-record-indirect-gpu-reservation-20261206|3f6c13bba82c253bcdd5610706b032f62cfa7fa1|Perf: GPU - Specialize single-record indirect argument clamps without LDS|
|[693](https://github.com/lobomfz/VIctory-xmem/pull/693)|open|perf/native-fixed-resource-abi-foundation-20261206|209dcaa04452c0e0a7569bad2d8a72f448e071bf|Perf: GPU - Introduce bounded native fixed compute resource ABI|
|[695](https://github.com/lobomfz/VIctory-xmem/pull/695)|open|perf/native-texture-pair-20261206|52740260b07f3723394543c734dabdda05663a50|Perf: Shader - Eliminate translation of paired fixed texture descriptors|
|[697](https://github.com/lobomfz/VIctory-xmem/pull/697)|open|perf/native-dynamic-texture-20261206|fe2d41ab89d52cd09f1fc3073b53e54583d0b67a|Perf: Shader - Native root-indexed compute texture ABI|
|[703](https://github.com/lobomfz/VIctory-xmem/pull/703)|open|prc/dr14-direct-scratch-upload|60def30d248898f3c98131cbf3533eaa5612836a|Perf: GPU - Avoid redundant CPU snapshots for placed scratch uploads|
|[704](https://github.com/lobomfz/VIctory-xmem/pull/704)|open|prc/dr14-immutable-native-abi|df75766a732b8ae0e0e8e695b585aad8235be7a7|Perf: GPU - Reuse immutable native raw resource proofs and descriptor entries|
|[705](https://github.com/lobomfz/VIctory-xmem/pull/705)|open|prc/dr14-cold-resource-materialization|0f9d2f80211cdb0688b2a95c18320a1e486e67dd|Perf: GPU - Materialize missing native raw descriptors directly from exact proofs|
|[707](https://github.com/lobomfz/VIctory-xmem/pull/707)|open|prc/dr14-retained-texture-leases|f68cad7680e4edb6e9e6242d5b7f88e2a341e932|Perf: GPU - Retain exact native texture leases across recording operations|
|[708](https://github.com/lobomfz/VIctory-xmem/pull/708)|open|prc/dr14-compiled-resource-plan-ordinals|19f8809a59ba794bff0a0ad0a76bae78e469003f|Perf: GPU - Compile resource plans and use direct payload ordinals|
|[710](https://github.com/lobomfz/VIctory-xmem/pull/710)|open|prc/dr14-shared-readback-arena|af8e787fc08b5fce3432bbeebaac09ebafa614fb|Perf: GPU - Share recording-owned texture readback buffers|
|[712](https://github.com/lobomfz/VIctory-xmem/pull/712)|open|prc/dr14-raw-first-group|06b988d67d95523c2f99cf27e848e479e71555cb|Perf: GPU - Eliminate first native raw resource group allocations|
|[713](https://github.com/lobomfz/VIctory-xmem/pull/713)|open draft|fix/hwrt-meshlet-retention-658|47a8af08a834df20f4656b24a2b5abc8ee5d55b0|Fix: HWRT - Bound decoded meshlet upload retention|
|[714](https://github.com/lobomfz/VIctory-xmem/pull/714)|open draft|fix/hwrt-lean-address-retention|fc421cd859258e32adc9400c59ae684329f5daf2|Fix: HWRT - Invalidate lean builder addresses on title frees|
|[715](https://github.com/lobomfz/VIctory-xmem/pull/715)|open|prc/dr14-direct-shadow-fill|f73e2606eea8558c5e7f66bd2b9c5a434454e7a4|Perf: GPU - Eliminate intermediate transfers for initial shadow fills|
|[716](https://github.com/lobomfz/VIctory-xmem/pull/716)|open|prc/dr14-texture-upload-arena|89b161dbccf902d9f115be892ec2f8a5c8434452|Perf: Texture - Share recording-owned upload allocations and deferred fills|
|[717](https://github.com/lobomfz/VIctory-xmem/pull/717)|open|prc/dr14-buffer-binding|643b50ea4305b89559bc6c3d06c2d34480f6cddf|Perf: GPU - Skip texture preparation for buffer SRV and UAV bindings|
|[719](https://github.com/lobomfz/VIctory-xmem/pull/719)|open|prc/dr14-placed-copy-snapshot|c2d24030c558112b8e039a66f6579090621f4166|Perf: GPU - Share adjacent placed copy source snapshots|
|[720](https://github.com/lobomfz/VIctory-xmem/pull/720)|open|prc/dr14-full-depth-clear|2e342648365f4098a78b99f731f7adf3a33ae740|Perf: GPU - Eliminate dead twin copies before full depth clears|
|[721](https://github.com/lobomfz/VIctory-xmem/pull/721)|open|prc/dr14-mutation-payload|3acb078621bfef43207a4155b47c9b66c948a924|Perf: GPU - Publish native constant payloads only after mutation|
|[722](https://github.com/lobomfz/VIctory-xmem/pull/722)|open|prc/dr16-two-record-clamp-stacked|a33225ea229c7ae6c1cf72857d0ef44f7bbabc0b|Perf: GPU - Specialize two-record indirect argument clamps|
|[723](https://github.com/lobomfz/VIctory-xmem/pull/723)|open|prc/dr14-full-depth-copy|1f462aa109f1555192545ec029faff121d8e68fe|Perf: GPU - Eliminate dead twin copies before full depth copies|
|[724](https://github.com/lobomfz/VIctory-xmem/pull/724)|open|prc/dr14-direct-texture-readback|549015229292e72dea966976b3f87ef34aa0c179|Perf: GPU - Direct placed texture source and readback transfers|
|[725](https://github.com/lobomfz/VIctory-xmem/pull/725)|open|prc/dr14-frame-pass-claim|c506a716ce70f562871e347a1385fc1a7f570f8a|Perf: GPU - Avoid contended writes on repeated frame pass claims|
|[726](https://github.com/lobomfz/VIctory-xmem/pull/726)|open|prc/dr14-raster-inline-state|21e60925555a01bdbce93fccedfcc50aff642576|Perf: GPU - Skip redundant raster state with inline viewport and scissor storage|
|[727](https://github.com/lobomfz/VIctory-xmem/pull/727)|open|prc/dr14-card-fill-runs|9dbc0154a61bd56989218654c31b55940b9f56af|Perf: GPU - Coalesce adjacent card-backed upload fills|
|[728](https://github.com/lobomfz/VIctory-xmem/pull/728)|open|prc/dr14-card-shadow-span|8dc986f7edeecd7691d81fd916d26b4144c18453|Perf: GPU - Pull first-fill card shadow spans in one batch|
|[729](https://github.com/lobomfz/VIctory-xmem/pull/729)|open|prc/dr14-twin-inline-publication|7c986ab539a4c0338a83e8216e947bc46b0abc8e|Perf: GPU - Avoid idle depth twin publication scans|
|[730](https://github.com/lobomfz/VIctory-xmem/pull/730)|open|prc/dr17-borrow-view|298c956d05a9131f39e6b2625a2f52a145daae87|Perf: GPU - Avoid cloning descriptor views on intern hits|
|[731](https://github.com/lobomfz/VIctory-xmem/pull/731)|open draft|prc/dr14-lazy-table-snapshot|facb75692530cb74c7ae9e66bde66ddfd9db521b|Perf: GPU - Defer copied descriptor tables until required|
|[732](https://github.com/lobomfz/VIctory-xmem/pull/732)|open|up/prc-dr18-sampler-table-20261207|5534e77c4d05d137dc9fab85b5bf6e559776fc90|Perf: Descriptors - Reuse resolved sampler table heaps|
|[742](https://github.com/lobomfz/VIctory-xmem/pull/742)|open|perf/shadow-ia-active-slots-20261207|29dca71c4f4619d28d25838b56699d950d62c641|Perf: GPU - Eliminate redundant shadow input assembly preparation|
|[743](https://github.com/lobomfz/VIctory-xmem/pull/743)|open|perf/pipeline-device-facts-20261207|735234282606f37fcd1cc57a0634f2c97f85dd30|Perf: GPU - Reuse immutable pipeline device facts|
|[744](https://github.com/lobomfz/VIctory-xmem/pull/744)|open|perf/root-binding-address-20261207|919a0a65642f8939bb351b4e0a51b75b1a9cef56|Perf: GPU - Eliminate redundant root binding address queries|
|[745](https://github.com/lobomfz/VIctory-xmem/pull/745)|open|perf/root-table-publication-20261207|600b9116d0d5206eeb5c7e32fe1a603956774b73|Perf: GPU - Reuse exact root table publication|
|[746](https://github.com/lobomfz/VIctory-xmem/pull/746)|open|perf/signed-bfe-lowering-20261207|4bef496dcf4f6c6823da3b10ec423b8023875594|Perf: Shader - Simplify signed vector bitfield extraction|
|[747](https://github.com/lobomfz/VIctory-xmem/pull/747)|open|fix/checkerboard-ambient-uav-20261207|d0f809ebc635b69453452a3e1791cdfb1f1c8502|Fix: GPU - Select the correct checkerboard ambient UAV|
|[748](https://github.com/lobomfz/VIctory-xmem/pull/748)|open|pr/dr20-align-shift|4c6edae6efa03e3a55cedbce12b1bfce36257c6c|Perf: Shader - Simplify align bit and byte shifts|
|[749](https://github.com/lobomfz/VIctory-xmem/pull/749)|open|pr/dr20-dynamic-perm|3b144ebc2ad4fa68f5852543f34318f68aba4fcf|Perf: Shader - Simplify dynamic byte permutations|
|[751](https://github.com/lobomfz/VIctory-xmem/pull/751)|open|pr/dr21-root-serialization-cache|4539dc6edf03ae89af6dd4f66eb8e95f9939dbc4|Perf: Pipeline - Cache serialized root signatures|
|[752](https://github.com/lobomfz/VIctory-xmem/pull/752)|open|pr/dr21-native-high-multiply|fc79de71edda193e583f8d33fd9cbedfd9b0dd16|Perf: Shader - Emit native high multiply results|
|[753](https://github.com/lobomfz/VIctory-xmem/pull/753)|open|pr/dr21-typed-null-srv|77c1ceb4ca2632bea9c40793f0f640b0ef9ae5d1|Perf: GPU - Eliminate native raw buffer bounds checks with typed null views|
|[754](https://github.com/lobomfz/VIctory-xmem/pull/754)|open|pr/dr21-pipeline-book-digest|bf6003a38f5f8be7a9841f1ccfc19deb6ee25113|Perf: Pipeline - Reuse shader digest in pipeline book|
|[755](https://github.com/lobomfz/VIctory-xmem/pull/755)|open draft|pr/dr21-relay-direct-prefix|1900b9ad3f0355ea70734a825a0b4cb78fbdf606|Perf: GPU - Process completed relay flights directly|
|[756](https://github.com/lobomfz/VIctory-xmem/pull/756)|open draft|perf/hwrt-meshlet-decode-foundation-20261207|8366dc639d0097da88f24f9dc1fce0603d56ef8c|Perf: HWRT - Accelerate exact meshlet index decoding|
|[757](https://github.com/lobomfz/VIctory-xmem/pull/757)|merged|pr/dr21-bench-ground-wait|85d04af3ea3751116476415e9eee8496283ad77d|Fix: Benchmark - Allow bounded cold-cache ground wait|
|[758](https://github.com/lobomfz/VIctory-xmem/pull/758)|open|pr/dr21-native-carry-chain|0a5fc28ff677c5676619fe5f1abb200fae932586|Perf: Shader - Emit native carry results for multiword addition|
|[760](https://github.com/lobomfz/VIctory-xmem/pull/760)|open|pr/dr23-sync-fence-retirement|1c080bd1f58cfbdb765fa3099db14a571363ad57|Fix: GPU - Retire synchronous submissions only after fence completion|
|[761](https://github.com/lobomfz/VIctory-xmem/pull/761)|open|pr/dr23-barrier-lifetime|c557250fdc715388872cf1c571c5d9e0bcf2c77a|Perf: GPU - Preserve barrier resource lifetimes and bypass redundant translation|
|[762](https://github.com/lobomfz/VIctory-xmem/pull/762)|open draft|pr/dr23-lane-direct-head|4fea5b950892dcecced646684379eccf442b334c|Perf: GPU - Process lane head jobs directly|
|[763](https://github.com/lobomfz/VIctory-xmem/pull/763)|open|pr/dr23-vector-cbv-row-fusion|b6f0c2cb1eb95b50100ecc00dab5ea795fc48219|Perf: Shader - Fuse redundant vector CBV row reads|
|[764](https://github.com/lobomfz/VIctory-xmem/pull/764)|open|pr/dr23-cross-row-cbv|40090dde4372cf46f5a60b130289f668b20a95c8|Perf: Shader - Reuse CBV rows across vector boundaries|
|[765](https://github.com/lobomfz/VIctory-xmem/pull/765)|open|pr/dr23-raw-srv-row-fusion|5741e5ffb1da030463fc6bc9679a8c8c2ba4e9ae|Perf: Shader - Reuse raw SRV rows across instructions|
|[766](https://github.com/lobomfz/VIctory-xmem/pull/766)|open|pr/dr23-canonical-cbv|37da98303495fbb9ae4cdc17c10d36c565654215|Perf: Shader - Canonicalize scalar CBV row reads|
|[767](https://github.com/lobomfz/VIctory-xmem/pull/767)|open|pr/dr23-queued-fence-ownership|3d0007a80bf0f721d24cb3d8c9f38b2ca2b87e6d|Perf: GPU - Retain queued fence ownership without redundant work|
|[768](https://github.com/lobomfz/VIctory-xmem/pull/768)|open|pr/dr23-sample-mask|5500afb2696a4eea6ed443c17551728f28d04f69|Fix: GPU - Preserve Sample Mask coverage on supported draw paths|
|[769](https://github.com/lobomfz/VIctory-xmem/pull/769)|open draft|pr/dr27-scalar-cbv|c741a00220bdf09548b0feee7d3427ba16fe89b8|Perf: Shader - Batch Scalar CBV Rows With Exact Wraparound Fallback|
|[773](https://github.com/lobomfz/VIctory-xmem/pull/773)|closed draft|pr/dr34-mixed-runtime-admission-20261207|6349577d4b1019989513724370b0eca12934e67c|Perf: GPU - Share immutable mixed native resource snapshots|
|[774](https://github.com/lobomfz/VIctory-xmem/pull/774)|open|btd/dr40-stencil-only-layout-20261207|cd64a6e57db568a302d261de7b62e89ba6946333|Perf: GPU - Retain immutable stencil copy footprints|
|[776](https://github.com/lobomfz/VIctory-xmem/pull/776)|open|pr/dr38-empty-single-inline-20261207|400ffc93131442d7f482f498e7c0a521eb15bd5d|Perf: GPU - Omit proven empty command lists and inline singleton submissions|
|[777](https://github.com/lobomfz/VIctory-xmem/pull/777)|open|pr/dr37-wide-exclusive-lease-20261207|84bb62e942d226283ecbef1ee35b75c283e98790|Perf: GPU - Expand exact native raw admission and exclusive descriptor leases|
|[778](https://github.com/lobomfz/VIctory-xmem/pull/778)|open|dev2/dr37-exact-normalized-split-20261207|65203b38feea463349bd73e8b1c54f43dc02e799|Perf: Shader - Accelerate exact normalized format conversion with split reciprocals|
|[779](https://github.com/lobomfz/VIctory-xmem/pull/779)|open|btd/dr46-query-singleton-runs-20261207|7928a992fc39271ff6ef87f0f2e61cb246d6d30f|Perf: GPU - Batch adjacent query resolves and singleton writes|
|[784](https://github.com/lobomfz/VIctory-xmem/pull/784)|open draft|pr/native-binary-query-replay-20261207|59fb50e50ca46276f980253d2f49c0842b6557b3|Perf: GPU - Retain native binary query recordings and ordered results|
|[788](https://github.com/lobomfz/VIctory-xmem/pull/788)|open|pr/native-semantic-copy-20261207|cfeed73a7d2c1a49e71b2adf90650d3585c3a5c4|Native Copy: Exact semantic buffer transfer and compact fallback|
|[790](https://github.com/lobomfz/VIctory-xmem/pull/790)|open|pr/native-fill-exact-immutable-descriptor|e795b0c9f869d34468d648170eb5d4778e32bb6a|Native Fill: exact semantic buffer fill with immutable descriptor lifetime|
|[795](https://github.com/lobomfz/VIctory-xmem/pull/795)|open|btd/dr61-certified-guest-upstream-20261208|a6bba2af604f3a1bc2529982e2c669d923fc9024|Perf: Draw - Eliminate certified guest depth draws|
