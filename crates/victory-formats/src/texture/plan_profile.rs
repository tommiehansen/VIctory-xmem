use super::*;
use std::hint::black_box;
use std::time::Instant;

#[derive(Clone, Copy)]
struct Shape {
	name: &'static str,
	desc: Desc,
	mip: u32,
}

fn plan_once(layout: &Layout, mip: u32) -> (usize, Option<usize>) {
	let m = &layout.mips[mip as usize];
	let n = layout.desc.element_bytes as usize;
	let bytes = m.width as usize * n;
	let mut runs = Vec::new();
	if let Some(flips) = &layout.flips {
		let mut first_linear = 0;
		let mut first_tiled = layout.column(flips, m, 0) as usize;
		for x in 1..m.width {
			let offset = layout.column(flips, m, x) as usize;
			let at = x as usize * n;
			if offset != first_tiled + (at - first_linear) {
				runs.push((first_tiled, first_linear, at - first_linear));
				first_tiled = offset;
				first_linear = at;
			}
		}
		runs.push((first_tiled, first_linear, bytes - first_linear));
	}
	let (body, _last) = runs.split_at(runs.len().saturating_sub(1));
	let chunk_size = body.first().map(|run| run.2).filter(|&size| {
		body.iter()
			.all(|&(offset, _, len)| len == size && offset.is_multiple_of(size))
	});
	let result = (runs.len(), chunk_size);
	black_box(&runs);
	result
}

fn desc(dimension: Dimension, width: u32, height: u32, depth: u32,
	mips: u32, element_bytes: u32, swizzle: Swizzle) -> Desc {
	Desc { dimension, width, height, depth, mips, element_bytes, block: 1, samples: 1, swizzle }
}

#[test]
#[ignore]
fn profile_column_plan_construction() {
	let shapes = [
		Shape { name: "small_8", desc: desc(Dimension::Tex2d, 8, 8, 1, 1, 4, Swizzle::SW_4KB_S), mip: 0 },
		Shape { name: "small_32", desc: desc(Dimension::Tex2d, 32, 32, 1, 1, 4, Swizzle::SW_4KB_D), mip: 0 },
		Shape { name: "medium_128", desc: desc(Dimension::Tex2d, 128, 128, 1, 1, 4, Swizzle::SW_64KB_D), mip: 0 },
		Shape { name: "large_1024", desc: desc(Dimension::Tex2d, 1024, 512, 1, 1, 4, Swizzle::SW_64KB_D), mip: 0 },
		Shape { name: "tail_mip5", desc: desc(Dimension::Tex2d, 128, 128, 1, 7, 4, Swizzle::SW_64KB_D), mip: 5 },
		Shape { name: "xor_256", desc: desc(Dimension::Tex2d, 256, 256, 1, 1, 4, Swizzle::SW_64KB_R_X), mip: 0 },
		Shape { name: "array_slice1", desc: desc(Dimension::Tex2d, 128, 128, 3, 1, 4, Swizzle::SW_4KB_S), mip: 0 },
		Shape { name: "thick_3d", desc: desc(Dimension::Tex3d, 64, 32, 8, 1, 4, Swizzle::SW_4KB_S), mip: 0 },
		Shape { name: "bc_64", desc: desc(Dimension::Tex2d, 64, 64, 1, 1, 16, Swizzle::SW_64KB_D), mip: 0 },
		Shape { name: "linear_512", desc: desc(Dimension::Tex2d, 512, 512, 1, 1, 4, Swizzle::LINEAR), mip: 0 },
	];
	for shape in shapes {
		let layout = Layout::new(&shape.desc).unwrap();
		let loops = if shape.desc.width >= 512 { 500usize }
			else if shape.desc.width >= 64 { 2000 }
			else { 20000 };
		let mut values = [0u128; 7];
		let mut run_count = 0usize;
		let mut chunk = None;
		for sample in &mut values {
			let started = Instant::now();
			for _ in 0..loops {
				let outcome = black_box(plan_once(black_box(&layout), shape.mip));
				run_count = outcome.0;
				chunk = outcome.1;
			}
			*sample = started.elapsed().as_nanos() / loops as u128;
		}
		values.sort_unstable();
		println!("PLAN_PROFILE,{},{},{},{},{}", shape.name, values[3], run_count,
			chunk.map_or(0, |v| v), loops);
	}
}
