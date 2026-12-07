# DR — Exact normalized-format shortcut, bounded 60–120 min candidate (2026-12-07)

Lead: consider independent Dev2/PR assignment when existing obligations permit. User wants genuinely new, short-scope changes, not more research into active architectures. No competing lower.rs ownership, no disruption of #769/other qualified shader pins. No title FPS claim, no upstream publication before actual qualification.

## Concrete target and external provenance

[XMEM format_load](https://github.com/lobomfz/VIctory-xmem/blob/8c4e6633098326b94873f86140974306824b0cce/crates/victory-shader/src/emit/lower.rs#L11713), [norm_quotient/exact_norm](https://github.com/lobomfz/VIctory-xmem/blob/8c4e6633098326b94873f86140974306824b0cce/crates/victory-shader/src/emit/lower.rs#L11857). Exact normalized field conversion expands into integer arithmetic, shifts, rounding, selects, float conversion and scale; 11/12-bit widths use the larger exact_norm algorithm. Existing source explicitly documents physical GPU errors with ordinary reciprocal multiply and material-ID round trips. Do not replace with naive multiply or native UNORM fetch without exactness.

Research inspiration: Fabian Giesen, [Exact UNORM8 to float](https://fgiesen.wordpress.com/2024/11/06/exact-unorm8-to-float/); Nicolas Brisebarre and Jean-Michel Muller, [Correctly Rounded Multiplication by Arbitrary Precision Constants](https://doi.org/10.1109/TC.2007.70813). The exact restricted-domain power-of-two split below was independently evaluated for XMEM, not copied implementation code. Credit both in PR Why; no borrowed FPS claim.

## Candidate A — power-of-two split (primary)

For unsigned magnitude a in [0,2^w-1], 1 <= w <= 16, let d=2^w-1:
- scale = 2^(-w), exactly representable.
- tail = RN32(1/(2^w*d)), precomputed constant.
- x = exact float32(a).
- result = RN32(RN32(x*scale) + RN32(x*tail)). x*scale is exact in this domain. Also tested fused tail FMA for unsigned; not required.
- SNORM signed width 2..16: w=width-1, use signed conversion; clamp lowest code to -1.0; preserve zero, endpoints and existing destination handling. Initially implement unsigned only if ownership/time limited.

No data-dependent loop, extra memory, resource change, FP64 runtime, or fused-FMA requirement. Four source-level arithmetic/conversion operations (cast, two multiplies, add) before packing/end handling, instead of many operations in current integer construction. Actual final AMD ISA/throughput and title coverage unknown.

Constants scale/tail as FP32 hex bits: w8 3b800000/37808081; w10 3a800000/35802008; w11 3a000000/34801002; w12 39800000/33800801; w16 37800000/2f800080. Preserve full precision; never allow reassociation into x*(scale+tail). Verify DXIL, VKD3D SPIR-V, final ACO; if compiler cannot enforce expression semantics keep old integer path. No assumption that host shader floats match CPU.

Independent local C oracle (GCC 14.2.0 x86-64, -O2 -ffp-contract=off -fno-fast-math): exact rational RN-even integer significand construction, exhaustive unsigned 131070 codes across widths1..16 and signed 131068 across widths2..16, **262138/262138 bit exact**. Fused unsigned 131070/131070; naive unsigned reciprocal 5631 failures; -ffast-math split 15869 combined failures. Fast math is a known blocker, not a permitted approximation. Existing implementation output still needs direct A/B parity. See reproducible test below.

## Candidate B — remove normalization/requantization entirely (independent, census first)

For exact UNORM a/d, with d=2^w-1 and w1..16, uint(RN32(RN32(a/d)*d)) == a, all 131070 codes passed independently using exact rational FP32 bits. XMEM comment in norm_quotient explicitly mentions vertex-color alpha material indices. If an actual translated shader exclusively decodes then multiplies by the same exactly representable d and truncates unsigned, replace just that SSA chain with original extracted integer field; preserve other consumers and any intermediate observable float. Exact type/width, no saturation, modifiers, different precision, signed conversion, alternate constants or intervening computation. Search actual known shader corpus first; stop if no meaningful activation. No claim current title has that exact chain until census. Existing waterfall loops already collapse proven forms (resource.rs:188), not a new task.

## Qualification / delivery

Single owner, two independent candidates, no shared PR unless justified. Aim one bounded 60–120 minute sprint per candidate, not a guaranteed CI deadline. Prioritize a census of actual format_load occurrences by known pipeline and hot capture; compare final GFX1100/GFX1200/GFX1201 Wave32/64 ISA including unaffected and fallback, exact WARP exhaustive width tests (packed channels, D16 casts, sign/endpoints/offset/stride, mixed formats), physical AMD exactness when available; preserve real production path semantics. If exactness or final compile metrics regress, reject or narrow. Verify representative activation, not synthetic-only performance extrapolation. Public PR credit per PR-FORMAT.md. No edits to active production by DR.

## Reproducible CPU oracle

Compile: cc -O2 -ffp-contract=off -fno-fast-math probe.c -lm -o probe && ./probe

```c
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

static uint32_t bits(float x){ uint32_t b; memcpy(&b, &x, 4); return b; }

static uint32_t reference(uint32_t a, uint32_t d){
    if(!a) return 0;
    int e = 0;
    uint64_t t = a;
    while(t < d){ t <<= 1; --e; }
    uint64_t n = (uint64_t)a << (23 - e);
    uint64_t q = n / d, r = n % d;
    if(2*r > d || (2*r == d && (q & 1))) ++q;
    if(q == (1u << 24)){ q >>= 1; ++e; }
    return ((uint32_t)(e + 127) << 23) | ((uint32_t)q & 0x7fffff);
}

static float candidate(float a, float hi, float lo){ return a * hi + a * lo; }

int main(void){
    unsigned unsigned_count = 0, signed_count = 0, failures = 0, naive_failures = 0, fma_failures = 0, roundtrip_failures = 0;
    for(int w=1;w<=16;w++){
        uint32_t d = (1u << w) - 1;
        float hi = ldexpf(1.0f, -w), lo = (float)(1.0 / ((double)d * (1u << w)));
        for(uint32_t a=0;a<=d;a++){
            uint32_t ref = reference(a,d);
            failures += bits(candidate((float)a,hi,lo)) != ref;
            fma_failures += bits(fmaf((float)a,lo,(float)a*hi)) != ref;
            naive_failures += bits((float)a*(float)(1.0/d)) != ref;
            float original; memcpy(&original, &ref, 4);
            roundtrip_failures += (uint32_t)(original * (float)d) != a;
            unsigned_count++;
        }
        if(w<16){
            for(int a=-(int)d-1;a<=(int)d;a++){
                uint32_t ref = a<=-(int)d ? 0xbf800000 : reference(a<0?-a:a,d) | (a<0?0x80000000u:0);
                float out = a<=-(int)d ? -1.0f : candidate((float)a,hi,lo);
                failures += bits(out)!=ref;
                signed_count++;
            }
        }
        printf("width=%d hi=%08x lo=%08x cumulative_errors=%u\n",w,bits(hi),bits(lo),failures);
    }
    printf("UNORM=%u SNORM=%u total=%u errors=%u fused_tail_errors=%u naive_unsigned_errors=%u roundtrip_errors=%u\n",unsigned_count,signed_count,unsigned_count+signed_count,failures,fma_failures,naive_failures,roundtrip_failures);
    return failures || fma_failures || roundtrip_failures;
}
```

Actual output: UNORM=131070 SNORM=131068 total=262138 errors=0 fused_tail_errors=0 naive_unsigned_errors=5631 roundtrip_errors=0.
