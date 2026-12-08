//! Exact dispatch-local authorization for stores into compact native pieces.
//! A root SRV holds a page-aligned aperture and the exact declared byte
//! intervals. Read-only and ordinary legacy pages keep their existing ABI.

use super::bitcode::{Attr,Bin,Cast,V,pred};
use super::shader::{Shader,MEMORY_PAGES};

pub const SLOT:u8=252;
pub const MAX_RANGES:usize=8;
const WORDS:usize=4+MAX_RANGES*4;

pub fn enabled()->bool{
    static ON:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    *ON.get_or_init(||std::env::var_os("VICTORY_SEMANTIC_NATIVE").is_some_and(|v|v=="1"))
}

pub fn encode(aperture:Option<(u64,u64)>,ranges:&[(u64,usize)])->Option<[u32;WORDS]>{
    let mut out=[0u32;WORDS];
    let Some((base,end))=aperture else{return ranges.is_empty().then_some(out);};
    if base>=end || base%65536!=0 || end%65536!=0 ||
        end/65536>=u64::from(MEMORY_PAGES) || ranges.len()>MAX_RANGES{return None;}
    out[0]=(base/65536) as u32;
    out[1]=(end/65536) as u32;
    for (i,&(start,len)) in ranges.iter().enumerate(){
        let len=u32::try_from(len).ok()?;
        if len==0 || start<base || start.checked_add(u64::from(len))?>end{return None;}
        let at=4+4*i;
        out[at]=start as u32;
        out[at+1]=(start>>32) as u32;
        out[at+2]=len;
    }
    Some(out)
}

fn row(s:&mut Shader,c:usize,scope:V,at:u32)->[V;4]{
    let offset=s.m.i32(at);
    let undef=s.m.undef(s.t.i32);
    let mask=s.m.i8(15);
    let align=s.m.i32(4);
    let result=s.op(c,"rawBufferLoad.f32",Attr::ReadOnly,s.t.res_ret,139,
        &[scope,offset,undef,mask,align]);
    std::array::from_fn(|i|{
        let f=s.m.extract(c,result,i as u32);
        s.m.cast(c,Cast::Bitcast,f,s.t.i32)
    })
}

pub(super) fn in_aperture(s:&mut Shader,c:usize,scope:V,page:V)->V{
    let [base,end,..]=row(s,c,scope,0);
    let a=s.m.cmp(c,pred::IUGE,page,base);
    let b=s.m.cmp(c,pred::IULT,page,end);
    s.m.bin(c,Bin::And,a,b)
}

// The subtract uses the low word modulo 2^32, and the high-word check
// proves the borrow/carry independently. Each range is less than 4 GiB.
// A vector write must fit entirely inside one interval, including its
// last byte. Empty rows never permit even a one-byte access.
pub(super) fn allows(s:&mut Shader,c:usize,scope:V,lo:V,hi:V,width:u32)->V{
    assert!(matches!(width,1|2|4|8|12|16));
    let high_mask=s.m.i32(255);
    let hi=s.m.bin(c,Bin::And,hi,high_mask);
    let width=s.m.i32(width);
    let mut allowed=s.m.bool(false);
    for i in 0..MAX_RANGES{
        let [start,high,len,_]=row(s,c,scope,16+16*i as u32);
        let delta=s.m.bin(c,Bin::Sub,lo,start);
        let carry=s.m.cmp(c,pred::IULT,lo,start);
        let carry=s.m.cast(c,Cast::ZExt,carry,s.t.i32);
        let expected=s.m.bin(c,Bin::Add,high,carry);
        let same=s.m.cmp(c,pred::EQ,hi,expected);
        let wide=s.m.cmp(c,pred::IUGE,len,width);
        let limit=s.m.bin(c,Bin::Sub,len,width);
        let within=s.m.cmp(c,pred::IULE,delta,limit);
        let valid=s.m.bin(c,Bin::And,same,wide);
        let valid=s.m.bin(c,Bin::And,valid,within);
        allowed=s.m.bin(c,Bin::Or,allowed,valid);
    }
    allowed
}

#[cfg(test)]
mod tests{
    use super::*;
    #[cfg(windows)]
    use super::super::{HostShader,host::{Dispatch,Host,Root,View},bitcode::Term};
    #[cfg(windows)]
    use crate::native::HwStage;

    #[test]
    fn dr15_native_scope_encoding(){
        let base=0x1_ffff_0000;
        let end=base+0x20000;
        let w=encode(Some((base,end)),&[(base+0xfffc,8),(base+0x10010,4)]).unwrap();
        assert_eq!(&w[..12],&[0x1ffff,0x20001,0,0,0xfffffffc,1,8,0,0x10,2,4,0]);
        assert!(encode(Some((base,end)),&[(end-2,4)]).is_none());
        assert!(encode(Some((base,end)),&[(base,0)]).is_none());
        assert!(encode(None,&[(base,4)]).is_none());
        assert!(encode(Some((base,end)),&[(base,4);MAX_RANGES+1]).is_none());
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
        let ranges=[(base+256,4096),(base+0xfffc,8),(base+0x10010,4)];
        let words=encode(Some((base,end)),&ranges).unwrap();
        let mut cases=Vec::new();
        for (start,len) in ranges{
            for address in [start-1,start,start+1,start+len as u64-1,start+len as u64,start+len as u64+1]{
                for width in [1,2,4,8,12,16]{cases.push((address,width));}
            }
        }
        cases.extend([(base+8192,4),(base+0x10000,4),(base+0x10000,8),(end,4)]);
        let mut s=Shader::new(false);
        s.threads=Some([1,1,1]);
        let c=s.entry;
        let scope=s.root_srv_handle(SLOT);
        let zero=s.m.i32(0);
        let output=s.heap_handle(c,zero,false,(11|0x1000,0));
        let undef=s.m.undef(s.t.i32);
        let mask=s.m.i8(1);
        let align=s.m.i32(4);
        for (i,&(address,width)) in cases.iter().enumerate(){
            let lo=s.m.i32(address as u32);
            let hi=s.m.i32((address>>32) as u32);
            let yes=allows(&mut s,c,scope,lo,hi,width);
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
