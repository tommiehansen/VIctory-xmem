use std::hint::black_box;
use std::time::Instant;
use victory_formats::texture::{Desc, Dimension, Layout, Swizzle};

#[derive(Clone, Copy)]
struct Shape {
	name: &'static str,
	dimension: Dimension,
	width: u32,
	height: u32,
	depth: u32,
	mips: u32,
	mip: u32,
	slice: u32,
	element_bytes: u32,
	swizzle: Swizzle,
}

fn profile( shape: Shape ){
	let desc = Desc {
		dimension: shape.dimension,
		width: shape.width,
		height: shape.height,
		depth: shape.depth,
		mips: shape.mips,
		element_bytes: shape.element_bytes,
		block: 1,
		samples: 1,
		swizzle: shape.swizzle,
	};
	let layout = Layout::new(&desc).expect("valid texture layout");
	let mip = &layout.mips[shape.mip as usize];
	let row_pitch = (mip.width as usize * shape.element_bytes as usize).next_multiple_of(256);
	let depth_pitch = row_pitch * mip.height as usize;
	let linear_len = depth_pitch * mip.depth as usize;
	let mut tiled = vec![0u8; layout.size as usize];
	for (i, byte) in tiled.iter_mut().enumerate() {
		*byte = ((i.wrapping_mul(131).wrapping_add(17)) % 251) as u8;
	}
	let mut linear = vec![0u8; linear_len];
	layout.detile(&tiled, shape.mip, shape.slice, &mut linear, row_pitch, depth_pitch).unwrap();
	let mut retiled = vec![0u8; layout.size as usize];
	layout.tile(&mut retiled, shape.mip, shape.slice, &linear, row_pitch, depth_pitch).unwrap();
	let mut checked = vec![0u8; linear_len];
	layout.detile(&retiled, shape.mip, shape.slice, &mut checked, row_pitch, depth_pitch).unwrap();
	assert_eq!(linear, checked, "tile/detile roundtrip: {}", shape.name);

	let iterations = if linear_len >= 1_000_000 { 80usize }
		else if linear_len >= 50_000 { 400 }
		else if linear_len >= 4_000 { 4_000 }
		else { 30_000 };
	let mut detile_ns = Vec::with_capacity(7);
	let mut tile_ns = Vec::with_capacity(7);
	for sample in 0..7 {
		if sample % 2 == 0 {
			let started = Instant::now();
			for _ in 0..iterations {
				layout.detile(black_box(tiled.as_slice()), shape.mip, shape.slice,
					black_box(linear.as_mut_slice()), row_pitch, depth_pitch).unwrap();
			}
			detile_ns.push(started.elapsed().as_nanos() / iterations as u128);
		}
		let started = Instant::now();
		for _ in 0..iterations {
			layout.tile(black_box(retiled.as_mut_slice()), shape.mip, shape.slice,
				black_box(linear.as_slice()), row_pitch, depth_pitch).unwrap();
		}
		tile_ns.push(started.elapsed().as_nanos() / iterations as u128);
		if sample % 2 != 0 {
			let started = Instant::now();
			for _ in 0..iterations {
				layout.detile(black_box(tiled.as_slice()), shape.mip, shape.slice,
					black_box(linear.as_mut_slice()), row_pitch, depth_pitch).unwrap();
			}
			detile_ns.push(started.elapsed().as_nanos() / iterations as u128);
		}
	}
	detile_ns.sort_unstable();
	tile_ns.sort_unstable();
	println!("walk_profile,{},{},{},{},{},{},{},{},{},{}", shape.name,
		shape.width, shape.height, shape.depth, shape.mip, shape.slice,
		iterations, detile_ns[3], tile_ns[3], layout.size);
	black_box(retiled);
	black_box(linear);
}

fn main(){
	println!("kind,shape,width,height,depth,mip,slice,iterations,detile_ns_per_call,tile_ns_per_call,tiled_bytes");
	let shapes = [
		Shape { name: "small_8", dimension: Dimension::Tex2d, width: 8, height: 8, depth: 1, mips: 1, mip: 0, slice: 0, element_bytes: 4, swizzle: Swizzle::SW_4KB_S },
		Shape { name: "small_32", dimension: Dimension::Tex2d, width: 32, height: 32, depth: 1, mips: 1, mip: 0, slice: 0, element_bytes: 4, swizzle: Swizzle::SW_4KB_D },
		Shape { name: "medium_128", dimension: Dimension::Tex2d, width: 128, height: 128, depth: 1, mips: 1, mip: 0, slice: 0, element_bytes: 4, swizzle: Swizzle::SW_64KB_D },
		Shape { name: "large_1024", dimension: Dimension::Tex2d, width: 1024, height: 512, depth: 1, mips: 1, mip: 0, slice: 0, element_bytes: 4, swizzle: Swizzle::SW_64KB_D },
		Shape { name: "tail_mip5", dimension: Dimension::Tex2d, width: 128, height: 128, depth: 1, mips: 7, mip: 5, slice: 0, element_bytes: 4, swizzle: Swizzle::SW_64KB_D },
		Shape { name: "xor_256", dimension: Dimension::Tex2d, width: 256, height: 256, depth: 1, mips: 1, mip: 0, slice: 0, element_bytes: 4, swizzle: Swizzle::SW_64KB_R_X },
		Shape { name: "array_slice1", dimension: Dimension::Tex2d, width: 128, height: 128, depth: 3, mips: 1, mip: 0, slice: 1, element_bytes: 4, swizzle: Swizzle::SW_4KB_S },
		Shape { name: "thick_3d", dimension: Dimension::Tex3d, width: 64, height: 32, depth: 8, mips: 1, mip: 0, slice: 0, element_bytes: 4, swizzle: Swizzle::SW_4KB_S },
		Shape { name: "bc_64", dimension: Dimension::Tex2d, width: 64, height: 64, depth: 1, mips: 1, mip: 0, slice: 0, element_bytes: 16, swizzle: Swizzle::SW_64KB_D },
		Shape { name: "linear_512", dimension: Dimension::Tex2d, width: 512, height: 512, depth: 1, mips: 1, mip: 0, slice: 0, element_bytes: 4, swizzle: Swizzle::LINEAR },
	];
	for shape in shapes { profile(shape); }
}
