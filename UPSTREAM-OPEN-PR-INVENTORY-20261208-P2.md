# Upstream PR snapshot — page 2

Open PR inventory, 2026-12-08. `OWN` = tommiehansen, `EXTERNAL` = explicit restored work/reserved subject (see audit), `REVIEW` = adjacent/overlapping work requiring exact scope review, `SCREEN` = no direct match identified from title/subject screening, not verified disjoint. Head prefix is from live API. Drafts included. [Scope decisions](UPSTREAM-OWNERSHIP-AUDIT-20261208.md).

| PR | Author | Head | State | Scope | Title |
|---|---|---|---|---|---|
| #638 | Raptorbk45 | 575ea49b6b6d | Ready | REVIEW | feat(pipeline): VICTORY_PIPELINE_WAIT_MS sets how long a frame waits for new host pipelines (500 ms by default, as before) |
| #637 | Raptorbk45 | b42982aa0538 | Ready | REVIEW | perf(pipeline): start a host pipeline when a list being recorded binds it (VICTORY_PIPELINE_KICK, VICTORY_PIPELINE_BOOST; off by default) |
| #624 | chefulano | e4db6f214a0f | Ready | REVIEW | fix(gpu): accumulate full 5s frame totals in Meter stats |
| #615 | goldfishdev | 2968591c9626 | Ready | REVIEW | gpu: VICTORY_POOL_TIGHT=0 places textures at 64 KiB multiples again |
| #613 | Danneman92 | aefe5d904eda | Ready | REVIEW | victory-gpu: VICTORY_KEEP_SHOWN=0 to go back to the room-gated keep |
| #612 | lynxnathan | 01fff9c66ab9 | Draft | REVIEW | feat(loader): opt-in extra title recording workers |
| #611 | SoRadGaming | d1f194496de5 | Ready | REVIEW | gpu: copy the title's streamed geometry once to the card (VICTORY_GEOMETRY_ON_CARD) |
| #607 | GustawMatuszewski | c0f541fbd440 | Draft | SCREEN | framegen: native frame generation of the title's own 1920x1080 frames (VICTORY_FIDELITYFX_FRAMEGEN_NATIVE=1, experimental) |
| #596 | t-jonesy | e2dc08994917 | Ready | REVIEW | um: stop the page ping-pong and split the kick (VICTORY_RESIDENCY_STICKY, VICTORY_KICK_SPLIT; both off by default) |
| #589 | jyksityisyys | ece2d14fc124 | Ready | SCREEN | dualsense: Controller speaker support. |
| #578 | Serph91P | 3618215bfe02 | Ready | SCREEN | feat(replay): --check names the commands that make bad or unstable texels |
| #577 | Serph91P | b232c2df58c3 | Ready | SCREEN | feat(replay): --bytes shows what a capture holds of a buffer |
| #576 | Serph91P | 08df8d9aa8b7 | Ready | SCREEN | feat(replay): name each draw's pipeline state in --flow-draws |
| #562 | TreXito | 41ca9c209542 | Ready | REVIEW | Page residency: streamed pages wait before the seen moves, read ones stay off |
| #556 | maple-quartz18 | 87f15d9c077b | Ready | REVIEW | feat(shader): translate native GFX10 geometry shaders |
| #555 | just-another-dude84 | 9003f4a92b47 | Ready | REVIEW | texture: capture picked textures ahead of submission (VICTORY_PICK_REFRESH_AHEAD) |
| #549 | chefulano | ea227bc38232 | Ready | REVIEW | fix(warm): fix warm --used, add --route-file, scope shader repair |
| #543 | RhaegonGrey | 9cad413dba0f | Ready | REVIEW | Texture flickering huge improvement. More tests by other setups needed. |
| #542 | ManGuyNY | a9b98a16c779 | Ready | REVIEW | perf(shader): keep branches per lane around reads of running lanes |
| #534 | cerealfordinner | a9684dac2f5b | Ready | REVIEW | descriptor: use a per-slot reader-writer lock (BrLock) for VIEWS |
| #533 | cerealfordinner | 73f6835fa7c2 | Ready | REVIEW | memory: memo fast path for the builder (VICTORY_MEMO=0 turns it off) |
| #531 | cerealfordinner | 1ec2d810bac6 | Ready | REVIEW | shader: counted-loop counter elision (wrap-safe) |
| #519 | shaun9111 | 531986ea5773 | Ready | SCREEN | fsr: default exposure settings for 3.1 fallback |
| #518 | ChainedTears | 392823f286ac | Ready | REVIEW | feat(shader): record places, record ranges and guest load clusters on by default |
| #504 | Benflex1 | 3d773a309c7c | Ready | SCREEN | shader: retranslate example checks translations against a session's |
| #501 | maple-quartz18 | a29f14ca03f3 | Draft | REVIEW | gpu: reclaim draining texture blocks under memory pressure |
| #500 | lynxnathan | 953d32b89fe5 | Draft | SCREEN | input: the pad's triggers and the menus the mouse drives |
| #497 | PimpMastre | a9ef503ebc34 | Ready | REVIEW | dsp: compute the coprocessor's convolutions (room reverbs, the phone speaker) on a thread of their own |
| #496 | arutkowski00 | 597e5957a8bb | Ready | SCREEN | fix(gpu): time the look-again cap of away textures by the frame |
| #489 | cerealfordinner | cad3ed4462c0 | Ready | REVIEW | feat(perf): page-granular texture detile for watched memory |
| #488 | DeyolGit | acb8a2fc55cd | Ready | SCREEN | Fixed build warnings |
| #483 | ChainedTears | 22965ad2a1ce | Ready | REVIEW | fix(radv): keep device-local memory out of a small APU carve-out |
| #481 | skalel | a94bb2df7ae0 | Ready | REVIEW | victory-gpu: VICTORY_RESERVE_RELEASE gives the render targets' room back once the world settles, keeping 512 MiB over them |
| #474 | LOCKhart07 | 58aa134dff12 | Ready | SCREEN | Memory report: say how full the texture blocks are and how many queued textures wait for room |
| #473 | LOCKhart07 | 2387d6f3ffb1 | Draft | SCREEN | shader: a store through a counter view writes its one integer channel |
| #472 | mirrox1337 | d2976c247a38 | Ready | SCREEN | aspect: ultrawide camera and field of view (VICTORY_ASPECT, VICTORY_FOV) |
| #471 | Duckbuster | 6e77315bd840 | Ready | SCREEN | fix(tools): read session-fps from the per-frame present timing lines |
| #468 | LOCKhart07 | 27a168313d04 | Draft | REVIEW | Hardware ray tracing 1/7: the translator lifts the title's structure walks to ray queries (VICTORY_HW_RT, off by default) |
| #464 | Rockstar-1998 | 826dcf8ae72d | Ready | SCREEN | victory: add VICTORY_LOAD_DLLS / VICTORY_HOST_EXE_DIR host DLL hook |
| #455 | lucamzanon | bca57f8f8812 | Ready | REVIEW | hle: apu: decode Opus on dedicated worker threads (VICTORY_APU_ASYNC, port from ReVIctory) |
| #448 | PoleTransformer | d7b1642692d2 | Ready | SCREEN | menu: allow keyboard input on certain menus |
| #445 | Spel0 | d64aa6bcbf99 | Draft | REVIEW | draw: clamp only the ray-traced shadow dispatches alone (fixes 3–4 frame shadow flicker) |
| #440 | TreXito | b0d7eae4bf8e | Ready | SCREEN | loader: replace whole-byte insertq with a stub of moves at its first fault |
| #411 | CorvetteCole | 95d738a468b1 | Ready | REVIEW | dxil-spirv: read and write 2 to 4 dwords of a byte-address buffer through one untyped pointer (VKD3D_UNTYPED_VEC_SSBO, off by default) |
| #406 | jyksityisyys | d73b129bed3c | Ready | SCREEN | DualSense: PS5 controller icon support |
| #401 | h-dowd | 728df1e3b8bf | Ready | SCREEN | panel: VICTORY_PANEL_LOG=1 logs the HUD's numbers at each refresh |
| #398 | lucalocastro | 44d6f0ad1bba | Draft | REVIEW | residency: test bounded page exchange at the title VRAM cap |
| #397 | lucalocastro | 56ce551c1090 | Ready | REVIEW | Experiment with adaptive CPU read-ahead on UMA faults |
| #393 | cerealfordinner | 34ee22c7374a | Ready | REVIEW | pool: reuse pieces the card is through with; rest staging 250 ms |
| #392 | lucalocastro | 8105929cf1fa | Ready | REVIEW | Scope UMA migration locks by pool and protect closing pool IDs |
| #391 | cerealfordinner | 91651c9d95cf | Ready | SCREEN | setup: fetch mesa from the release tarball and apply patches idempotently |
| #389 | TuxArchi | 1244e08d136c | Ready | SCREEN | panel: any key for the settings menu, and save on close |
| #386 | Citizen07 | 329c5ce7afa5 | Ready | SCREEN | display: HDR10 with the interface over the HDR scene |
| #384 | MikeSouza1 | 2d8700dc4617 | Ready | SCREEN | run: honor VICTORY_FSR_HOST on Series S and allow FrameGen with it |
| #378 | maple-quartz18 | 7c6534a1fd48 | Ready | SCREEN | hle: accept HelixSR FSR 4.1 provider version |
| #374 | LOCKhart07 | c0d942d56352 | Draft | REVIEW | Hardware ray tracing: drop host structures of console structures the title wrote over (VICTORY_HW_RT_REUSE=1, off by default, on #342) |
| #369 | BeanieMen | 06d53869d9db | Ready | REVIEW | Perf: memo fast path, residency + scheduler tunables (+19% avg, +19% 1% lows on RX 6800 XT) |
| #368 | lucamzanon | 1d068d742299 | Ready | REVIEW | gpu: shadow: remember up to 16 whole-taken views under one lock, index carded copies, and cut per-refresh allocations |
| #364 | lucamzanon | 69cb81107819 | Ready | REVIEW | gpu: pool: reuse GPU-completed texture pieces by fence instead of waiting 5 s |
| #361 | Bushyon | 9914284978d9 | Ready | REVIEW | bench: benchmark your own settings, not only PortWatch's |
| #342 | LOCKhart07 | a70bd85f3001 | Ready | REVIEW | Hardware ray tracing and card memory: #262, #274, #306, #323 and #328 together, current with main |
| #337 | loyodea | d9822858b50d | Ready | SCREEN | run: support systems without a systemd user manager |
| #328 | LOCKhart07 | 449410c7e729 | Ready | REVIEW | Hardware ray tracing: empty sparse blocks of long-lived structures and give them back (VICTORY_HW_RT_PACK=1, off by default, on #323) |
| #323 | LOCKhart07 | d6e977b0b63d | Ready | REVIEW | Hardware ray tracing: build idle updatable structures again as compact ones (VICTORY_HW_RT_DEMOTE=1, off by default, on #306) |
| #306 | LOCKhart07 | 9bba82dbbc2d | Ready | REVIEW | Card memory: send buffers used again, structures in shared blocks, textures placed tight (on #262) |
| #274 | LOCKhart07 | d766d8b438a0 | Ready | REVIEW | Hardware ray tracing: run the title's structure builder only where the title reads its result (VICTORY_HW_RT_LEAN_BUILDER=1, off by default) |
| #267 | ultimatebash | ff53c6270870 | Ready | REVIEW | RX 6750 XT: 12 GB VRAM/RAM stability and texture reserve |
| #262 | LOCKhart07 | 2b2151a18612 | Ready | REVIEW | Hardware ray tracing: lift the structure walks to ray queries, host structures by a builder tap (VICTORY_HW_RT=1, off by default) |
| #216 | skalel | 624d18ca10bf | Ready | SCREEN | victory-gpu: a vram line every 5 s: how the card is shared and what letting copies go costs |
| #210 | PedroRBC | fdd0e23b605d | Ready | SCREEN | run.sh: update automatically before every run (AUTO_UPDATE) |
| #207 | HeroOfOlympus | 93073c812521 | Ready | SCREEN | run.sh: Wayland/HDR environment and keep-awake while playing |
| #205 | HeroOfOlympus | 209acd491213 | Ready | SCREEN | Linux desktop: HDR10 swap chain, fullscreen monitor choice, output resolution |
| #203 | Lciarallo | 508d2494a299 | Ready | REVIEW | descriptor: use per-slot reader-writer lock (BrLock) for VIEWS |
| #182 | edupode | aa481c147bdd | Ready | SCREEN | Mods folder, and F8 cheats from Xbox Game Trainer |
| #179 | DecayingEagle | 749ef47193ab | Draft | SCREEN | gameinput: add opt-in periodic combined-pad reports |
| #178 | DecayingEagle | 9aed30d82ace | Ready | SCREEN | fsr: support Native AA at the selected output resolution |
| #175 | Ekabusto | c28834ad3c30 | Ready | REVIEW | apu: Opus packets decoded by a thread of the connection, not in the title's call |
| #149 | Arvi23 | 8c862ac362e9 | Ready | REVIEW | run: the title's audio threads at real-time priority while it plays |
| #130 | skalel | 8d2308b58164 | Ready | SCREEN | launcher.py: an optional GTK 4 launcher, with Auto as a run.sh layer under presets and run.conf |
| #123 | hnpf | 12de76b61725 | Ready | SCREEN | input: fix radial wheel mouse/scroll, X/Y actions, and scope zoom bindings |
| #116 | kekonn | ab9223373fb1 | Ready | SCREEN | Add a Nix flake for building and running |
| #106 | luniiya | d676e937f8f3 | Ready | REVIEW | dstorage: adaptive read-ahead map for streaming files + HUD telemetry |
| #26 | R0dbar | 1601c0ea1467 | Ready | SCREEN | Audit fixes |
| #9 | PhialsBasement | 2758bc2f99a9 | Ready | SCREEN | Keyboard and mouse: gta6-mnk-mod in process (the 0 key) |
| #3 | tbarnavon | 79b1ec53f0b8 | Ready | REVIEW | Host lists reset many times are let go instead of pooled (VICTORY_LIST_RESETS_MOST) |
