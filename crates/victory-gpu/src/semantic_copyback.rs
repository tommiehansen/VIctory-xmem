// SPDX-License-Identifier: GPL-3.0-or-later
//! Native item readback, adapted from iceboerg00/larp-amd 52b27468
//! copyback/buffers.rs. The title owns the item; the recorded list owns
//! the native source and destination until its real completion/reset.
use std::collections::BTreeMap;
use std::sync::{Arc,Mutex,OnceLock};
use std::sync::atomic::{AtomicBool,Ordering};
use windows::Win32::Graphics::Direct3D12::*;
use crate::{host,resource,list,object::This};

struct Item {
    source:resource::Placed,
    sub:u32,
    footprint:D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    buffer:ID3D12Resource,
}
static ITEMS:Mutex<BTreeMap<usize,Arc<Item>>>=Mutex::new(BTreeMap::new());

fn items()->std::sync::MutexGuard<'static,BTreeMap<usize,Arc<Item>>>{
    ITEMS.lock().unwrap_or_else(|e|e.into_inner())
}

pub fn card_written(resource:usize)->bool{
    let this=resource as This;
    if !resource::is_resource(this) || resource::texture_memory(this).is_none()
        || (resource::title_fills(this) && !crate::texture::host_wrote(resource)){return false;}
    let Some(copy)=resource::host_copy(this) else{return false;};
    let d=unsafe{copy.texture.GetDesc()};
    d.SampleDesc.Count==1 && d.Flags.0 & D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL.0==0
}

fn footprint(copy:&resource::HostTexture,sub:u32,pitch:u32)
    ->Option<(D3D12_PLACED_SUBRESOURCE_FOOTPRINT,u64)>{
    let host=host::host()?;
    let d=unsafe{copy.texture.GetDesc()};
    let slices=if d.Dimension==D3D12_RESOURCE_DIMENSION_TEXTURE3D{1}else{u32::from(d.DepthOrArraySize)};
    if d.SampleDesc.Count!=1 || sub>=u32::from(d.MipLevels).max(1).checked_mul(slices)?{return None;}
    let mut fp=D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
    let mut rows=0;
    unsafe{host.device.GetCopyableFootprints(&d,sub,1,0,Some(&raw mut fp),Some(&raw mut rows),None,None);}
    // The title reads this mapping at precisely its own row pitch. Do not
    // silently substitute the host pitch as that changes the readback ABI.
    if rows==0 || fp.Footprint.RowPitch==0 || pitch<fp.Footprint.RowPitch
        || !pitch.is_multiple_of(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT){return None;}
    fp.Footprint.RowPitch=pitch;
    let bytes=u64::from(pitch).checked_mul(u64::from(rows))?
        .checked_mul(u64::from(fp.Footprint.Depth.max(1)))?;
    Some((fp,bytes))
}

fn same(a:&D3D12_PLACED_SUBRESOURCE_FOOTPRINT,b:&D3D12_PLACED_SUBRESOURCE_FOOTPRINT)->bool{
    a.Offset==b.Offset && a.Footprint.Format==b.Footprint.Format &&
    a.Footprint.Width==b.Footprint.Width && a.Footprint.Height==b.Footprint.Height &&
    a.Footprint.Depth==b.Footprint.Depth && a.Footprint.RowPitch==b.Footprint.RowPitch
}

// GPL-3.0-or-later: LARP copyback/buffers.rs, texture_buffer/Kept.
// The existing HostTexture owns the mapping; recorded lists already hold
// that exact texture through their fences. No parallel resource registry.
pub(crate) struct DirectTexture{
    buffer:ID3D12Resource,
    footprint:D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    data:usize,
    ready:OnceLock<bool>,
}

static DIRECT_ACTIVE:AtomicBool=AtomicBool::new(false);

pub(crate) fn direct_active()->bool{DIRECT_ACTIVE.load(Ordering::Acquire)}

// These are the write states in the existing HostList state book. Depth
// targets are not admitted by direct_texture_buffer.
pub(crate) fn write_state(state:u32)->bool{state&(0x4|0x8|0x400|0x1000)!=0}

impl DirectTexture{
    fn new(copy:&resource::HostTexture,layout:&victory_formats::texture::Layout,title_size:usize)->Option<Self>{
        let d=unsafe{copy.texture.GetDesc()};
        if copy.base!=0 || d.Dimension!=D3D12_RESOURCE_DIMENSION_TEXTURE2D ||
            d.MipLevels!=1 || d.DepthOrArraySize!=1 || d.SampleDesc.Count!=1 ||
            d.Flags.0 & D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL.0!=0 ||
            layout.desc.swizzle.0!=0 || layout.slices!=1 || layout.mips.len()!=1{
            return None;
        }
        let mip=&layout.mips[0];
        if mip.offset!=0{return None;}
        let pitch=mip.pitch.checked_mul(layout.desc.element_bytes)?;
        let (fp,bytes)=footprint(copy,0,pitch)?;
        if fp.Offset!=0 || fp.Footprint.Depth!=1{return None;}
        let size=bytes.max(title_size as u64);
        let buffer=host::host()?.read_back_buffer(size)?;
        let mut data=std::ptr::null_mut();
        unsafe{
            buffer.Map(0,None,Some(&mut data)).ok()?;
            if data.is_null(){return None;}
            std::ptr::write_bytes(data.cast::<u8>(),0,usize::try_from(size).ok()?);
        }
        Some(Self{buffer,footprint:fp,data:data as usize,ready:OnceLock::new()})
    }

    /// The caller orders this after the producer and keeps the containing
    /// HostTexture alive until the submission's fence has passed.
    pub(crate) unsafe fn record(&self,list:&ID3D12GraphicsCommandList,source:&ID3D12Resource){
        unsafe{
            let to=D3D12_TEXTURE_COPY_LOCATION{pResource:std::mem::transmute_copy(&self.buffer),
                Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:self.footprint}};
            let from=D3D12_TEXTURE_COPY_LOCATION{pResource:std::mem::transmute_copy(source),
                Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:0}};
            list.CopyTextureRegion(&to,0,0,0,&from,None);
        }
        #[cfg(test)]
        DIRECT_COPIES.fetch_add(1,Ordering::Relaxed);
    }
}

#[cfg(test)]
pub(crate) static DIRECT_COPIES:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);

/// Exact linear GPU target, mapped for the lifetime of its existing host
/// copy. Reject other layouts before handing any pointer to the title.
/// The caller uses the title's existing producer/consumer fences.
pub fn direct_texture_buffer(resource:usize)->Option<usize>{
    if !crate::semantic_observer::pieces_open(){return None;}
    let this=resource as This;
    if !resource::is_resource(this) || resource::title_fills(this){return None;}
    let (layout,_,size)=resource::title_texture(this)?;
    let copy=resource::host_copy(this)?;
    if !resource::direct_readback_source(this,&copy){return None;}
    let direct=copy.direct_readback.get_or_init(||DirectTexture::new(&copy,&layout,size)).as_ref()?;
    DIRECT_ACTIVE.store(true,Ordering::Release);
    // Initial request after an earlier submitted writer must see it.
    // If the writer is recorded but not submitted, its actual submission
    // sees the now-published mapping even if it closed before this request.
    let ready=*direct.ready.get_or_init(||{
        crate::queue::before_sync();
        if !copy.direct_written.load(Ordering::Acquire){return true;}
        let Some(host)=host::host()else{return false;};
        let Ok(list)=host.new_list()else{return false;};
        list.settle(&copy,0x800);
        list.keep(&direct.buffer);
        unsafe{direct.record(&list.list,&copy.texture);}
        list.close();host.execute(&[&list]);
        unsafe{host.device.GetDeviceRemovedReason()}.is_ok()
    });
    ready.then_some(direct.data)
}

/// Allocate an item's committed mapped readback buffer, with exact layout.
/// Caller owns a live title resource and supplies title mip/slice indices.
pub fn item_block(resource:usize,level:u32,slice:u32,pitch:u32,size:u32)->Option<usize>{
    let this=resource as This;
    if !resource::is_resource(this){return None;}
    let (_,desc)=resource::texture_memory(this)?;
    let copy=resource::host_copy(this)?;
    let d=unsafe{copy.texture.GetDesc()};
    let mips=desc.shape()[3].max(1);
    if level>=mips{return None;}
    let sub=if d.Dimension==D3D12_RESOURCE_DIMENSION_TEXTURE3D{
        if slice!=0{return None;}level
    }else{level.checked_add(slice.checked_mul(mips)?)?};
    let (copy,native_sub)=list::source_subresource(this,sub)?;
    let (fp,bytes)=footprint(&copy,native_sub,pitch)?;
    let size=bytes.max(u64::from(size));
    let buffer=host::host()?.read_back_buffer(size)?;
    let mut data=std::ptr::null_mut();
    unsafe{
        buffer.Map(0,None,Some(&mut data)).ok()?;
        if data.is_null(){return None;}
        std::ptr::write_bytes(data.cast::<u8>(),0,usize::try_from(size).ok()?);
    }
    let at=data as usize;
    let item=Arc::new(Item{source:resource::Placed::retain(this),sub,footprint:fp,buffer});
    let mut all=items();
    if all.contains_key(&at){return None;}
    all.insert(at,item);
    Some(at)
}

fn record(list:&host::HostList,item:&Item)->Result<(),&'static str>{
    let this=item.source.this();
    let (copy,sub)=list::source_subresource(this,item.sub).ok_or("source subresource absent")?;
    let (fp,_)=footprint(&copy,sub,item.footprint.Footprint.RowPitch).ok_or("source layout unsupported")?;
    if !same(&fp,&item.footprint){return Err("source layout changed");}
    list.twin_use(this,false,false);
    if crate::texture::title_written(&copy.texture){crate::texture::upload(list,this,&copy.texture);}
    if let Some(before)=list.move_copy(copy.clone(),0x800){
        let after=host::legal_state(&copy.texture,0x800);
        unsafe{list.list.ResourceBarrier(&[host::transition(&copy.texture,D3D12_RESOURCE_STATES(before as i32),D3D12_RESOURCE_STATES(after as i32))]);}
    }
    // Both COM references are retained before recording. This also covers
    // a title freeing the item before a recorded list is ever submitted.
    list.keep(&item.buffer);
    list.keep(&copy.texture);
    unsafe{
        let to=D3D12_TEXTURE_COPY_LOCATION{pResource:std::mem::transmute_copy(&item.buffer),
            Type:D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{PlacedFootprint:fp}};
        let from=D3D12_TEXTURE_COPY_LOCATION{pResource:std::mem::transmute_copy(&copy.texture),
            Type:D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous:D3D12_TEXTURE_COPY_LOCATION_0{SubresourceIndex:sub}};
        list.list.CopyTextureRegion(&to,0,0,0,&from,None);
    }
    Ok(())
}

pub fn owns(block:usize)->bool{items().contains_key(&block)}

/// Unknown block: original title copy. Known block: exact native copy or error.
pub fn item_copy(list:usize,block:usize)->Result<bool,&'static str>{
    let item=items().get(&block).cloned();
    let Some(item)=item else{return Ok(false);};
    let list=crate::list::host_list(list as This).ok_or("no recording list")?;
    record(list,&item)?;
    Ok(true)
}

pub fn item_free(block:usize)->bool{
    let item=items().remove(&block);
    let Some(item)=item else{return false;};
    // Drop title reference outside the map lock. Recorded lists and their
    // flights independently retain the native buffer and source texture.
    host::retire_resource(item.buffer.clone());
    drop(item);
    true
}

#[cfg(test)]
pub(crate) fn record_for_test(list:&host::HostList,block:usize)->Option<ID3D12Resource>{
    let item=items().get(&block).cloned()?;
    record(list,&item).ok()?;
    Some(item.buffer.clone())
}
