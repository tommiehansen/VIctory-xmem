// source-first diagnostic for existing scalarised own-bit loops.
// input is anonymous per-wave union popcounts, not shader binaries or assets.
// This counts potential loop-round effort, NOT GPU timing or FPS.
function bits(mask){
	const out = [];
	for(let i = 0; i < 32; i++){
		if( (mask >>> i) & 1 ) out.push(i);
	}
	return out;
}

function union(masks, active, from, to){
	let merged = 0;
	for(let i = from; i < to; i++){
		if( active[i] ) merged = (merged | masks[i]) >>> 0;
	}
	return merged;
}

function visits(masks, active, group_size){
	return masks.map((mask, lane) => {
		if( !active[lane] ) return [];
		const from = Math.floor(lane / group_size) * group_size;
		const merged = union(masks, active, from, Math.min(from + group_size, masks.length));
		return bits(merged & mask);
	});
}

function analyze_counts(full, low, high){
	if( ![full, low, high].every(x => Number.isInteger(x) && x >= 0 && x <= 32) ||
		full < Math.max(low, high) || full > low + high ){
		throw Error('invalid union popcounts');
	}
	return {
		full_rounds: full,
		low_rounds: low,
		high_rounds: high,
		overlap: low + high - full,
		baseline_half_round_slots: 2 * full,
		partition_half_round_slots: low + high,
		eliminated_half_round_slots: 2 * full - low - high,
		ideal_parallel_rounds: Math.max(low, high)
	};
}

function self_test(){
	let cases = 0;
	let lane_sequences = 0;
	for(let packed = 0; packed < 4096; packed++){
		const masks = Array.from({length: 4}, (_, i) => (packed >>> (i * 3)) & 7);
		for(let exec = 0; exec < 16; exec++){
			const active = masks.map((_, i) => Boolean((exec >>> i) & 1));
			const baseline = visits(masks, active, 4);
			const split = visits(masks, active, 2);
			for(let i = 0; i < masks.length; i++){
				const expected = active[i] ? bits(masks[i]) : [];
				if( JSON.stringify(baseline[i]) !== JSON.stringify(expected) ||
					JSON.stringify(split[i]) !== JSON.stringify(expected) ) throw Error('sequence mismatch');
				lane_sequences++;
			}
			const full = bits(union(masks, active, 0, 4)).length;
			const low = bits(union(masks, active, 0, 2)).length;
			const high = bits(union(masks, active, 2, 4)).length;
			analyze_counts(full, low, high);
			cases++;
		}
	}
	return {cases, lane_sequences};
}

if( process.argv[2] == '--self-test' ){
	console.log(JSON.stringify(self_test()));
} else {
	const fs = require('node:fs');
	const rows = fs.readFileSync(process.argv[2] || 0, 'utf8').trim().split(/\r?\n/).filter(Boolean);
	const total = {waves: 0, baseline_half_round_slots: 0, partition_half_round_slots: 0, eliminated_half_round_slots: 0};
	for(const line of rows){
		const row = JSON.parse(line);
		const r = analyze_counts(row.full_rounds, row.low_rounds, row.high_rounds);
		const count = row.count ?? 1;
		if( !Number.isSafeInteger(count) || count < 1 ) throw Error('invalid count');
		total.waves += count;
		for(const key of ['baseline_half_round_slots', 'partition_half_round_slots', 'eliminated_half_round_slots']){
			total[key] += count * r[key];
			if( !Number.isSafeInteger(total[key]) ) throw Error('counter overflow');
		}
	}
	console.log(JSON.stringify(total, null, 2));
}
