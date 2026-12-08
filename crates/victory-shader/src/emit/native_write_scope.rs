//! Exact dispatch-local authorization for stores into compact native pieces.
//! A root SRV holds a page-aligned aperture and the exact declared byte
//! intervals. Read-only and ordinary legacy pages keep their existing ABI.

use super::bitcode::{Attr,Bin,Cast,Term,V,pred};
use super::shader::{Shader,MEMORY_PAGES};

pub const SLOT:u8=252;
// The raw SRV byte offset is a u32; reserve the first row for the header.
const MAX_ROWS:usize=(u32::MAX as usize / 16)-1;

pub fn enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||std::env::var_os("VICTORY_SEMANTIC_NATIVE").is_some_and(|v|v=="1"))
}

pub fn encode(aperture:Option<(u64,u64)>,ranges:&[(u64,usize)])->Option<Vec<u32>>{
    let mut out=vec![0u32;4];
    let Some((base,end))=aperture else{return ranges.is_empty().then_some(out);};
    if base>=end || base%65536!=0 || end%65536!=0 ||
        end/65536>=u64::from(MEMORY_PAGES) || ranges.len()>MAX_ROWS{return None;}
    out[0]=(base/65536) as u32;
    out[1]=(end/65536) as u32;
    let mut sorted=Vec::new();
    sorted.try_reserve_exact(ranges.len()).ok()?;
    for &(start,len) in ranges{
        let len=u32::try_from(len).ok()?;
        let limit=start.checked_add(u64::from(len))?;
        if len==0 || start<base || limit>end{return None;}
        sorted.push((start,limit));
    }
    // Starts and ends must both increase. Only discard contained ranges:
    // never merge adjacent or partially overlapping ownership intervals.
    sorted.sort_unstable_by_key(|&(start,limit)|(start,std::cmp::Reverse(limit)));
    out.try_reserve_exact(sorted.len()*4).ok()?;
    let mut last_end=0;
    for (start,limit) in sorted{
        if limit<=last_end{continue;}
        out.extend([start as u32,(start>>32) as u32,(limit-start) as u32,0]);
        last_end=limit;
    }
    out[2]=(out.len()/4-1) as u32;
    Some(out)
}

fn row_at(s:&mut Shader,c:usize,scope:V,offset:V)->[V;4]{
    let undef=s.m.undef(s.t.i32);
    let mask=s.m.i8(15);
    let align=s.m.i32(4);
    let result=s.op(c,"rawBufferLoad.f32",Attr::ReadOnly,s.t.res_ret,139,
        &[scope,offset,undef,mask,align]);
    // The host retains this dispatch's immutable scratch allocation.
    // Like the directory, these loads cannot alias a guest store.
    s.m.mark_pure(result);
    std::array::from_fn(|i|{
        let f=s.m.extract(c,result,i as u32);
        s.m.cast(c,Cast::Bitcast,f,s.t.i32)
    })
}

fn row(s:&mut Shader,c:usize,scope:V,at:u32)->[V;4]{
    let offset=s.m.i32(at);
    row_at(s,c,scope,offset)
}

pub(super) fn in_aperture(s:&mut Shader,c:usize,scope:V,page:V)->(V,V){
    let [base,end,count,_]=row(s,c,scope,0);
    let a=s.m.cmp(c,pred::IUGE,page,base);
    let b=s.m.cmp(c,pred::IULT,page,end);
    (s.m.bin(c,Bin::And,a,b),count)
}

// The subtract uses the low word modulo 2^32, and the high-word check
// proves the borrow/carry independently. Each range is less than 4 GiB.
// A vector write must fit entirely inside one interval, including its
// last byte. Empty rows never permit even a one-byte access.
#[cfg(test)]
fn allows(s:&mut Shader,c:usize,scope:V,lo:V,hi:V,width:u32)->(V,usize){
    let [_,_,count,_]=row(s,c,scope,0);
    allows_count(s,c,scope,lo,hi,width,count)
}

pub(super) fn allows_count(s:&mut Shader,c:usize,scope:V,lo:V,hi:V,width:u32,count:V)->(V,usize){
    assert!(matches!(width,1|2|4|8|12|16));
    let high_mask=s.m.i32(255);
    let hi=s.m.bin(c,Bin::And,hi,high_mask);
    let width=s.m.i32(width);
    let zero=s.m.i32(0);
    let one=s.m.i32(1);
    let four=s.m.i32(4);
    let no=s.m.bool(false);
    let nonempty=s.m.cmp(c,pred::NE,count,zero);
    let (pass,done)=(s.m.new_block(),s.m.new_block());
    s.m.terminate(c,Term::CondBr(nonempty,pass,done));
    let first=s.m.phi(pass,s.t.i32);
    let last=s.m.phi(pass,s.t.i32);
    let distance=s.m.bin(pass,Bin::Sub,last,first);
    let half=s.m.bin(pass,Bin::LShr,distance,one);
    let mid=s.m.bin(pass,Bin::Add,first,half);
    let row_index=s.m.bin(pass,Bin::Add,mid,one);
    let offset=s.m.bin(pass,Bin::Shl,row_index,four);
    let [start,high,len,_]=row_at(s,pass,scope,offset);
    let delta=s.m.bin(pass,Bin::Sub,lo,start);
    let carry=s.m.cmp(pass,pred::IULT,lo,start);
    let borrow=s.m.cast(pass,Cast::ZExt,carry,s.t.i32);
    let expected=s.m.bin(pass,Bin::Add,high,borrow);
    let same=s.m.cmp(pass,pred::EQ,hi,expected);
    let wide=s.m.cmp(pass,pred::IUGE,len,width);
    let limit=s.m.bin(pass,Bin::Sub,len,width);
    let within=s.m.cmp(pass,pred::IULE,delta,limit);
    let valid=s.m.bin(pass,Bin::And,same,wide);
    let valid=s.m.bin(pass,Bin::And,valid,within);
    // If the start is after the access, search left. Otherwise a failed
    // extent test cannot succeed in any earlier row (monotonic ends).
    let high_less=s.m.cmp(pass,pred::IULT,hi,high);
    let high_equal=s.m.cmp(pass,pred::EQ,hi,high);
    let low_less=s.m.bin(pass,Bin::And,high_equal,carry);
    let before=s.m.bin(pass,Bin::Or,high_less,low_less);
    let next=s.m.bin(pass,Bin::Add,mid,one);
    let next_first=s.m.select(pass,before,first,next);
    let next_last=s.m.select(pass,before,mid,last);
    let more=s.m.cmp(pass,pred::IULT,next_first,next_last);
    let missed=s.m.cmp(pass,pred::EQ,valid,no);
    let again=s.m.bin(pass,Bin::And,more,missed);
    s.m.terminate(pass,Term::CondBr(again,pass,done));
    s.m.set_phi(first,vec![(zero,c),(next_first,pass)]);
    s.m.set_phi(last,vec![(count,c),(next_last,pass)]);
    let result=s.m.phi(done,s.t.i1);
    s.m.set_phi(result,vec![(no,c),(valid,pass)]);
    (result,done)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[cfg(windows)]
    use super::super::{HostShader,host::{Dispatch,Host,Root,View}};
    #[cfg(windows)]
    use crate::native::HwStage;

    #[test]
    fn dr15_native_scope_encoding(){
        let base=0x1_ffff_0000;
        let end=base+0x20000;
        let w=encode(Some((base,end)),&[(base+0xfffc,8),(base+0x10010,4)]).unwrap();
        assert_eq!(&w[..12],&[0x1ffff,0x20001,2,0,0xfffffffc,1,8,0,0x10,2,4,0]);
        assert!(encode(Some((base,end)),&[(end-2,4)]).is_none());
        assert!(encode(Some((base,end)),&[(base,0)]).is_none());
        assert!(encode(None,&[(base,4)]).is_none());
        let many:Vec<_>=(0..32).rev().map(|i|(base+i*256,16)).collect();
        let encoded=encode(Some((base,end)),&many).unwrap();
        assert_eq!(encoded[2],32);
        assert_eq!(encoded[4],base as u32);
        let overlap=encode(Some((base,end)),&[(base+8,4),(base,16),(base+12,16),(base+28,4)]).unwrap();
        assert_eq!(overlap[2],3);
        assert_eq!(&overlap[4..],[base as u32,1,16,0,(base+12) as u32,1,16,0,(base+28) as u32,1,4,0]);
        assert!(encode(None,&[]).unwrap().iter().all(|&x|x==0));
    }

    #[cfg(windows)]
    #[test]
    #[ignore="explicit WARP qualification"]
    fn dr15_native_scope_shader_warp_exact(){
        let _one=super::super::valu_tests::ONE_AT_A_TIME.lock().unwrap_or_else(|e|e.into_inner());
        let host=Host::new(true).expect("WARP");
        let base=0x1_ffff_0000u64;
        let end=base+0x20000;
        let mut ranges=vec![(base+256,4096),(base+0xfffc,8),(base+0x10010,4)];
        ranges.extend((0..9).map(|i|(base+0x2000+i*256,16)));
        let words=encode(Some((base,end)),&ranges).unwrap();
        let mut cases=Vec::new();
        for &(start,len) in &ranges[..3]{
            for address in [start-1,start,start+1,start+len as u64-1,start+len as u64,start+len as u64+1]{
                for width in [1,2,4,8,12,16]{cases.push((address,width));}
            }
        }
        cases.extend([(base+8192,4),(base+0x10000,4),(base+0x10000,8),(end,4)]);
        for &(start,_) in &ranges[3..]{cases.extend([(start-1,4),(start,16),(start+12,4),(start+13,4)]);}
        let mut s=Shader::new(false);
        s.threads=Some([1,1,1]);
        let mut c=s.entry;
        let scope=s.root_srv_handle(SLOT);
        let zero=s.m.i32(0);
        let output=s.heap_handle(c,zero,false,(11|0x1000,0));
        let undef=s.m.undef(s.t.i32);
        let mask=s.m.i8(1);
        let align=s.m.i32(4);
        for (i,&(address,width)) in cases.iter().enumerate(){
            let lo=s.m.i32(address as u32);
            let hi=s.m.i32((address>>32) as u32);
            let (yes,next)=allows(&mut s,c,scope,lo,hi,width);
            c=next;
            let value=s.m.cast(c,Cast::ZExt,yes,s.t.i32);
            let at=s.m.i32(i as u32*4);
            s.op(c,"rawBufferStore.i32",Attr::NoUnwind,s.t.void,140,
                &[output,at,undef,value,undef,undef,undef,mask,align]);
        }
        s.m.terminate(c,Term::Ret);
        let shader=HostShader{stage:HwStage::Cs,dxil:s.finish(),user_data:Vec::new(),
            samplers:Vec::new(),static_samplers:Vec::new(),root_cbvs:Vec::new(),
            root_srvs:vec![SLOT],root_uavs:Vec::new(),root_indexed_views:Vec::new(),half_views:Vec::new()};
        let (root,pso)=host.compute_pipeline(&shader).expect("scope pipeline");
        let out=host.dispatch(&root,&pso,&Dispatch{
            roots:vec![(0,Root::Constants(vec![0])),(1,Root::View{srv:true,data:words.to_vec()})],
            views:&[View::RawUav(cases.len() as u32)],samplers:&[],groups:[1,1,1],
        }).expect("scope dispatch");
        let expected:Vec<u32>=cases.iter().map(|&(address,width)|u32::from(ranges.iter().any(|&(a,n)|
            address>=a && address.checked_add(u64::from(width)).is_some_and(|e|e<=a+n as u64)))).collect();
        assert_eq!(out[0],expected);
        println!("DR15_NATIVE_SCOPE_SHADER_EXACT cases={} carry=1 neighbors=1 width=1",cases.len());
    }
}
