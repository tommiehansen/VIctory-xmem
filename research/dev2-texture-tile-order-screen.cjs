// exact offline screen for a prospective 64x1 -> 8x8 logical-id rewrite.
// proof flags must come from actual source and dispatch analysis; never infer them from dimensions.
// This module is research-only; it does not change any GPU dispatch, translator or pipeline.
function admit(width, height, groups, proof){
	if( !Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width < 8 || height < 8 || width % 8 || height % 8 ) return false;
	const pixels = width * height;
	if( !Number.isSafeInteger(pixels) || pixels > 0xffffffff || !Array.isArray(groups) || groups.length != 3 || groups[0] != pixels / 64 || groups[0] > 65535 || groups[1] != 1 || groups[2] != 1 ) return false;
	const required = ['direct_dispatch','flat_id_only','width_proven','immutable_reads','disjoint_writes','no_group_dependency','no_wave_dependency','no_implicit_derivatives','no_observable_order','full_grid_coverage'];
	return required.every(key => proof?.[key] === true);
}

function tile_to_logical(group, lane, width){
	const tiles_x = width / 8;
	const x = (group % tiles_x) * 8 + (lane & 7);
	const y = Math.floor(group / tiles_x) * 8 + (lane >>> 3);
	return y * width + x;
}

function logical_to_tile(id, width){
	const x = id % width;
	const y = Math.floor(id / width);
	return [Math.floor(y / 8) * (width / 8) + Math.floor(x / 8), (y & 7) * 8 + (x & 7)];
}

function self_test(){
	const proof = Object.fromEntries(['direct_dispatch','flat_id_only','width_proven','immutable_reads','disjoint_writes','no_group_dependency','no_wave_dependency','no_implicit_derivatives','no_observable_order','full_grid_coverage'].map(key => [key, true]));
	const results = [];
	for(const [width,height] of [[8,8],[24,40],[64,16],[1280,720],[1920,1080]]){
		const groups = width * height / 64;
		if( !admit(width,height,[groups,1,1],proof) ) throw Error('valid grid refused');
		const seen = new Uint8Array(width * height);
		let words = 0;
		for(let group = 0; group < groups; group++){
			for(let lane = 0; lane < 64; lane++){
				const id = tile_to_logical(group,lane,width);
				if( id < 0 || id >= seen.length || seen[id] ) throw Error('invalid permutation');
				seen[id] = 1;
				const [g,l] = logical_to_tile(id,width);
				if( g != group || l != lane ) throw Error('inverse mismatch');
				words++;
			}
		}
		if( seen.some(x => x != 1) ) throw Error('missing invocation');
		results.push({width,height,exact_ids:words});
	}
	let refusal = 0;
	for(const key of Object.keys(proof)){
		if( admit(1920,1080,[32400,1,1],{...proof,[key]:false}) ) throw Error('unsafe proof admitted');
		refusal++;
	}
	for(const [width,height,groups] of [[1921,1080,[32400,1,1]],[1920,1079,[32400,1,1]],[1920,1080,[32399,1,1]],[1920,1080,[32400,2,1]],[3840,2160,[129600,1,1]],[0,1080,[0,1,1]],[1920,1080,[32401,1,1]]]){
		if( admit(width,height,groups,proof) ) throw Error('invalid grid admitted');
		refusal++;
	}
	// The first compact group spans eight original rows. It is not a within-group shuffle.
	const original_groups = new Set(Array.from({length:64},(_,i)=>Math.floor(tile_to_logical(0,i,1920)/64)));
	if( original_groups.size != 8 ) throw Error('unexpected group crossing');
	return {results,negative_controls:refusal,original_groups_in_first_tile:original_groups.size};
}

if( require.main === module ) console.log(JSON.stringify(self_test(),null,2));
module.exports = {admit,tile_to_logical,logical_to_tile,self_test};
