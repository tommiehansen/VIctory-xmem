# Dev DR LIV — continuation (2026-12-07)
Allocation: Native Occlusion 40%, Depth 35%, PSO 20%, #709 5%. [DR LII evidence](https://github.com/tommiehansen/VIctory-xmem/blob/c972a1c4c92680e6b55b25b3891aae5b487dc494/DR-L-CONTINUATION-DEV-CHECKPOINT.md). [DR LI evidence at previous exact checkpoint](https://github.com/tommiehansen/VIctory-xmem/blob/9e2a4a6c1cbb1f15a57d9d1ee0ee8ecbac5f0623/DR-L-CONTINUATION-DEV-CHECKPOINT.md). [Previous full checkpoint](DR-L-DEV-CHECKPOINT.md) preserves all source pins/history; [XLVIII](DR-XLVIII-DEV-CHECKPOINT.md), [policy](ACTIVE-CHECKPOINT.md). Frozen #774 and #779 standalone 7928a992 CI47885620020 8/8 untouched. Zero positive median, exact graphics and ownership. No physical GPU/capture requirement.

## Native Occlusion
- PR scoped ACK received: tracking/pr-completion DR38-OCCLUSION-RESULT-WRITE-REVIEW.md DR XLV. Dev sole implementation; PR publication only after qualification. Require split/duplicate/last owner, bounded descriptor pressure, explicit unsupported replay, exact timing.
- Earlier rejected 7bc80110 CI47904350134 and d358ee5a CI47904480415 timing failures preserved in exact DR LI checkpoint above; no equivalent reruns.
- FROZEN 82bd4376 CI47905170927 8/8 per mode +16/16, peak -73.989232% record/-60.192284% total. Prior exact pin and evidence preserved in DR LI checkpoint.
- Reject a3b35caf CI47905252219 9/9 exact per mode, 14/16 timing; pool lifetime retained in qualified successor. Earlier complete evidence in DR LI checkpoint.
- FROZEN 993af8a7083460d182f166febc286643e34957e4 CI47906152019 job146931115098 PASS normal/diagnostics, 11/11 per mode, all 16 timing gates; actual split wait and overlapping fallback 3 replays, 5->3->2->0 shared owner/upload lifetime, ABI signal choice. Peak record -83.506307%, total -68.891930%. PR handoff updated and #784 remains PR-owned; use exact pin not branch head.
- REJECT 5cfc39e03b07f1b712bc4e6e6d60c5106e5ccbad CI47906644013 12/12 each mode but 11/16 timing: off kind0 count1/8 total +3.459695%/+2.034541%; on kind0 count1/8 total +2.610921%/+2.312951%, kind1 count1 record +3.878160%. No equivalent retry.
- Reject a1ff6597 CI47916044251 7/11 on and 332d114a CI47916721192 8/12 on; four old refcounts, fixed by active replay lease/body separation in qualified successor. See DR LII evidence.
- DR LII rejected ca90e335/2e31e02d compile errors fixed in 99f3bc63 CI47920079684: 13/13 per mode and exhausted heap/lifetime exact, 15/16 timing FAIL off kind0 singleton +1.073781%. Full prior evidence in DR LII link.
- FROZEN 24e351587fde867c6e14ac51dac741b3936476dd CI47921906991 job146986873296 SUCCESS hosted Windows/WARP: normal/diagnostics compile, 14/14 per mode, ABI/overflow/mixed exact, 16/16 strict recording+total gates. Off singleton kind0/1 record -9.648251/-7.769231%, total -3.903117/-2.701829%; on record -13.980305/-5.168733%, total -0.768512/-4.537328%. Peak -84.523309% record/-68.327879% total. Compact 7->3 words, front/destination lifetime, exhausted descriptor retirement and body lag exact. Delivered to PR handoff commit4217a53a. No further edits to pin.
- PR #784 Draft/mergeable head13b2392556111d1dd73c62e886618ab9f5a2720a: all nine changed source blobs identical to frozen 24e35158; PR owns integration/Ready. No changes to PR by Dev.
- Fused f23ca053 CI47867613986 15/21, fa18536c CI47872186840 rejected. ad0e0edb CI47920307921 16/21 FAIL, 1048576 stencil states and pixels/queries/vertices exact. Peak -94.961259%. Fail count64 stale all-visible +0.367967%/+36600ns GPU, stale all-hidden -0.156430%/+1850ns; count256 stable all-visible -0.048177%/+12450ns, stale all-hidden +0.111718%/+113650ns, stale mixed +0.241312%/+377300ns. No waiver. Arena/callback/external backing explicit exclusions remain.

- DR LIV 738578180cd01feeb9c6f697e5d7792f057d20a7 CI47926932000 SUPERSEDED (unowned raw ranges too broad); guarded successor 5589e89f579b9b3bdc881d7106e9d91e4676c5ce CI47927254341 running. Typed checked copy instead of opaque closure; retain original global ordering, range checks every execution, replay only both entire ranges within owned query buffers; three fresh copies, exact query/sentinels, unclassified callbacks and arena still excluded. No blanket safety claim.
- Fused 97480e1a00b917d05b856c63024bf1a5dc3f4648 CI47927547590 running: same certified producer/consumer in one ordered command body, complete rebinding, no wait/Close/reset between; mandatory outputs and all existing 21 gates retained, no title activation claim.

## Depth Twin
795e175f CI47903324641 full13/16 independent13/16 FAIL, all 131072 legal states, DSV ownership and exact copy/alias tests pass. Prior exact failures in DR LII checkpoint.
1415b34f CI47904015277 full14/16 independent13/16 FAIL, exact ownership. Phase audit showed submission dominates and no consistent bind/record cause; prior detailed results preserved in DR LII checkpoint.

80c755f2 CI47918105244 REJECT full12/16 independent10/16, no state-only mechanism. Full D24 flags1 split +1.258163%, flags2 nonsplit +0.590822%, no-twin nonsplit/split +2.847778/+0.354080%. DR LIII aa8d89e2c8119ebc33267363f4f5a4ae620d874e CI47922482087 full14/16 independent12/16 FAIL, 131072 exact; coherent owners, batched copy barriers, immutable footprints. Full no-twin +1.603525/+0.307928%; independent D24 flags2 split +0.355133%, D32 writable split +1.577312%, no-twin nonsplit/split +1.931890/+1.818573%. Peak full -16.794292%. Windows/WARP Rust1.100.1, hosted CPU unspecified. No qualification.

205952044aca9cb049d4ef1a84a6c741bf2cba09 CI47927321066 running: private stencil through-buffer COMMON->COPY_DEST implicit promotion; preserve actual COPY_DEST->COPY_SOURCE and COPY_SOURCE->COMMON dependencies, unchanged baseline and all tests. Does not directly eliminate no-twin or D32 overhead.

## PSO Ownership
5897ee3e CI47903276910 11/14 FAIL; 048942d5 CI47903780655 13/14 FAIL depth-write split +0.160965%, 131072 exact; prior exact evidence in DR LII checkpoint.

aca333f7 CI47918127536 REJECT 9/14. DR LIII 4d4d5894a9c96abb719baf40d11bc618fb34bbdf CI47922511831 12/14 FAIL depth_write nonsplit +0.792731%, split +0.256482%; exact131072 and first-owner test, peak -12.675979%. Windows/WARP Rust1.100.1 hosted CPU unspecified. Retain prior pins, no waiver.

00e2978c7f50db0db795786c796f08cde25d9ede CI47927351611 running: same independently tested stencil promotion, not proof of depth-write improvement.

## Other obligations
#709 new reporter existing-capture offer: shader/CBV offsets, TAA history/jitter/reprojection/motion constants requested through PR/DR [handoff](DR37-709-CAPTURE-HANDOFF.md) a3bc40d4. No gameplay or new capture request; preserve coverage/LOD and credit Milkhaus-tech. Prior PR-owned Sample Mask, Barrier Lifetime, Sync Fence Retirement, Queued Fence, Lane Direct Head, #751/#754/#755/#743/#744/#747 and #271/#281/parked obligations retained in prior checkpoint. No FPS inference. Recheck all current runs after updates and process completed results.
