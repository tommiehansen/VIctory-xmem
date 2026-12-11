use std::hint::black_box;
use std::time::Instant;

use victory_formats::texture::{Desc, Dimension, Layout, Swizzle};

#[derive(Clone, Copy)]
struct Shape {
	name: &'static str,
	width: u32,
	height: u32,
	depth: u32,
	mips: u32,
	mip: u32,
	slice: u32,
	dimension: Dimension,
	bytes: u32,
	block: u32,
	swizzle: Swizzle,
	target: bool,
	loops: usize,
}

fn linear_size(layout: &Layout, shape: &Shape) -> (usize, usize, usize) {
	let mip = &layout.mips[shape.mip as usize];
	let bytes = mip.width as usize * shape.bytes as usize;
	let row = bytes.next_multiple_of(256) + 64;
	let plane = row * mip.height as usize + 128;
	let need = (mip.depth as usize - 1) * plane + (mip.height as usize - 1) * row + bytes + 32;
	(row, plane, need)
}

fn run_leg(
	layout: &Layout,
	shape: &Shape,
	tiled: &[u8],
	seed: u8,
	use_fast: bool,
) -> (Vec<u8>, u128) {
	let (row, plane, need) = linear_size(layout, shape);
	let mut linear = vec![seed; need];
	let start = Instant::now();
	for _ in 0..shape.loops {
		if use_fast {
			black_box(layout).detile_zero(
				black_box(tiled), shape.mip, shape.slice, black_box(&mut linear), row, plane
			).unwrap();
		} else {
			black_box(layout).detile(
				black_box(tiled), shape.mip, shape.slice, black_box(&mut linear), row, plane
			).unwrap();
		}
	}
	let ns = start.elapsed().as_nanos() / shape.loops as u128;
	black_box(&linear);
	(linear, ns)
}

fn main() {
	let shapes = [
		Shape { name:"z32", width:32, height:32, depth:1, mips:1, mip:0, slice:0, dimension:Dimension::Tex2d, bytes:4, block:1, swizzle:Swizzle::SW_4KB_S, target:true, loops:2500 },
		Shape { name:"z128", width:128, height:128, depth:1, mips:1, mip:0, slice:0, dimension:Dimension::Tex2d, bytes:4, block:1, swizzle:Swizzle::SW_64KB_S, target:true, loops:800 },
		Shape { name:"z512", width:512, height:512, depth:1, mips:1, mip:0, slice:0, dimension:Dimension::Tex2d, bytes:4, block:1, swizzle:Swizzle::SW_64KB_D, target:true, loops:100 },
		Shape { name:"zxor256", width:256, height:256, depth:1, mips:1, mip:0, slice:0, dimension:Dimension::Tex2d, bytes:4, block:1, swizzle:Swizzle::SW_64KB_R_X, target:true, loops:300 },
		Shape { name:"zarray128", width:128, height:128, depth:3, mips:1, mip:0, slice:1, dimension:Dimension::Tex2d, bytes:4, block:1, swizzle:Swizzle::SW_4KB_S, target:true, loops:800 },
		Shape { name:"zthick3d", width:64, height:32, depth:8, mips:1, mip:0, slice:0, dimension:Dimension::Tex3d, bytes:4, block:1, swizzle:Swizzle::SW_4KB_S, target:true, loops:600 },
		Shape { name:"zbc64", width:64, height:64, depth:1, mips:1, mip:0, slice:0, dimension:Dimension::Tex2d, bytes:16, block:4, swizzle:Swizzle::SW_64KB_S, target:true, loops:1800 },
		Shape { name:"ztail5", width:128, height:128, depth:1, mips:7, mip:5, slice:0, dimension:Dimension::Tex2d, bytes:4, block:1, swizzle:Swizzle::SW_64KB_D, target:true, loops:3000 },
		Shape { name:"c_small8", width:8, height:8, depth:1, mips:1, mip:0, slice:0, dimension:Dimension::Tex2d, bytes:4, block:1, swizzle:Swizzle::SW_4KB_S, target:false, loops:9000 },
		Shape { name:"c_linear512", width:512, height:512, depth:1, mips:1, mip:0, slice:0, dimension:Dimension::Tex2d, bytes:4, block:1, swizzle:Swizzle::LINEAR, target:false, loops:100 },
	];
	#[cfg(target_arch = "x86_64")]
	println!("ZERO_ENV avx2={}", std::is_x86_feature_detected!("avx2"));
	for shape in shapes {
		let desc = Desc {
			dimension: shape.dimension,
			width: shape.width,
			height: shape.height,
			depth: shape.depth,
			mips: shape.mips,
			element_bytes: shape.bytes,
			block: shape.block,
			samples: 1,
			swizzle: shape.swizzle,
		};
		let layout = Layout::new(&desc).expect("layout");
		let tiled = vec![0u8; layout.bytes_from(shape.mip) as usize];
		for seed in [0xa5u8, 0x5au8] {
			let (row, plane, need) = linear_size(&layout, &shape);
			let mut reference = vec![seed; need];
			let mut candidate = reference.clone();
			layout.detile(&tiled, shape.mip, shape.slice, &mut reference, row, plane).unwrap();
			layout.detile_zero(&tiled, shape.mip, shape.slice, &mut candidate, row, plane).unwrap();
			assert_eq!(reference, candidate, "preflight {}", shape.name);
			for block in 0..13 {
				let family = if block < 10 { "ab" } else { "aa" };
				for leg in 0..4 {
					let use_fast = shape.target
						&& family == "ab"
						&& ((leg == 1 || leg == 2) != (block % 2 == 1));
					let (output, ns) = run_leg(&layout, &shape, &tiled, seed, use_fast);
					assert_eq!(output, reference, "shape={} seed={} block={} leg={}", shape.name, seed, block, leg);
					let role = if shape.target { "target" } else { "control" };
					println!(
						"ZERO_PAIR shape={} role={} seed={} block={} family={} leg={} candidate={} ns={} exact=1",
						shape.name, role, usize::from(seed == 0x5a), block, family, leg, use_fast, ns
					);
				}
			}
		}
	}
	println!("ZERO_PAIRED_EXACT_PASS cells=20 rows=1040 targets=8 controls=2 blocks=10AB+3AA");
}
