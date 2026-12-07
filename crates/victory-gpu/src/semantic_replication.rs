//! Native recording for a proven periodic dword replication.
//! No cache allocation, adoption, population or invalidation on a miss.
//! The caller owns semantic recognition and the existing backing leases.

use windows::Win32::Graphics::Direct3D12::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Key {
	pub allocation: u64,
	pub generation: u64,
	pub offset: u64,
	pub count: u32,
	pub period: u32,
}

pub(crate) struct View<'a> {
	pub resource: &'a ID3D12Resource,
	pub allocation: u64,
	pub generation: u64,
	pub offset: u64,
	pub bytes: u64,
}

pub(crate) struct Retained<'a> {
	pub key: Key,
	pub view: View<'a>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Route {
	Original,
	Warm,
	Native(u32),
}

fn valid(view: &View<'_>, bytes: u64) -> bool {
	if view.allocation == 0 || view.generation == 0 || view.offset % 4 != 0
		|| bytes == 0 || bytes > view.bytes {
		return false;
	}
	let desc = unsafe { view.resource.GetDesc() };
	desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER
		&& view.offset.checked_add(view.bytes).is_some_and(|end| end <= desc.Width)
}

fn distinct(a: &View<'_>, b: &View<'_>) -> bool {
	use windows::core::Interface;
	a.allocation != b.allocation && a.resource.as_raw() != b.resource.as_raw()
}

/// Only a verified semantic caller can enter this backend. The lease
/// identity covers the *allocation*, not merely the D3D12 resource handle.
/// A cold miss returns the original route without retaining its output.
/// Bounds and alias rejection precede any recording.
pub(crate) fn route(
	key: Key, source: &View<'_>, destination: &View<'_>,
	retained: Option<&Retained<'_>>,
) -> Route {
	if key.count == 0 || key.count > 262143 || key.period == 0 || key.period >= key.count
		|| key.allocation != source.allocation || key.generation != source.generation
		|| key.offset != source.offset {
		return Route::Original;
	}
	// A cold small/high-fanout miss must not even query resource descriptions.
	let copies = key.count.div_ceil(key.period);
	let hit = retained.filter(|hit| hit.key == key);
	if hit.is_none() && (key.count < 16384 || copies > 32) {
		return Route::Original;
	}
	let bytes = u64::from(key.count)*4;
	let period_bytes = u64::from(key.period)*4;
	if !valid(source, period_bytes) || !valid(destination, bytes) || !distinct(source, destination) {
		return Route::Original;
	}
	if let Some(hit) = hit {
		if valid(&hit.view, bytes) && distinct(&hit.view, destination)
			&& distinct(&hit.view, source) {
			return Route::Warm;
		}
	}
	// D3D12 has no multi-region buffer copy. Do not copy thousands of tiny
	// regions, and do not route Fill or Copy (separate owners).
	if key.count >= 16384 && copies <= 32 {
		Route::Native(copies)
	} else {
		Route::Original
	}
}

/// Record the actual backend commands, or return Original with zero effects.
///
/// Safety: the caller proved the complete guest shader semantics and direct
/// dispatch shape, no observer or pending alias/producer, and checked current
/// mapping/generation. All supplied views have fence-owned backing leases.
/// Source/retained are already COPY_SOURCE, destination COPY_DEST; the caller
/// is responsible for preserving the original state transitions and writes.
/// Retained is an existing immutable completed output, never a request to
/// populate a cache. No ownership may be transferred on a miss.
pub(crate) unsafe fn record(
	list: &ID3D12GraphicsCommandList, key: Key,
	source: &View<'_>, destination: &View<'_>, retained: Option<&Retained<'_>>,
) -> Route {
	let route = route(key, source, destination, retained);
	match route {
		Route::Original => {}
		Route::Warm => {
			let hit = retained.expect("admitted retained output");
			unsafe { list.CopyBufferRegion(destination.resource, destination.offset,
				hit.view.resource, hit.view.offset, u64::from(key.count)*4) };
		}
		Route::Native(copies) => {
			let mut written = 0u32;
			for _ in 0..copies {
				let words = (key.count-written).min(key.period);
				unsafe { list.CopyBufferRegion(destination.resource, destination.offset+u64::from(written)*4,
					source.resource, source.offset, u64::from(words)*4) };
				written += words;
			}
			debug_assert_eq!(written, key.count);
		}
	}
	route
}
