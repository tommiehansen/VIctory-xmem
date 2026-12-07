//! Immutable packed-run address metadata. Sparse replacements remain
//! in the caller's ordinary map and take precedence over this certificate.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub(super) struct CompactRun{
    pub source:u32,
    pub offset:u32,
    pub kind:u32,
    pub stride:u32,
    pub count:u32,
    pub first:u32,
}

impl CompactRun{
    pub(super) fn entry(self,key:(u32,u32,u32))->Option<u32>{
        let (source,offset,kind)=key;
        if source!=self.source || kind!=self.kind{return None;}
        let delta=offset.checked_sub(self.offset)?;
        if !delta.is_multiple_of(self.stride){return None;}
        let i=delta/self.stride;
        if i>=self.count{return None;}
        Some((self.first+i)|((i*(32-self.stride))<<8))
    }

    pub(super) fn overlaps(self,source:u32,offset:u32,kind:u32,stride:u32,count:u32)->bool{
        if source!=self.source || kind!=self.kind || stride!=self.stride{return false;}
        if offset.abs_diff(self.offset)%stride!=0{return false;}
        let a=u64::from(offset);
        let b=u64::from(self.offset);
        a<b+u64::from(self.count)*u64::from(stride)
            && b<a+u64::from(count)*u64::from(stride)
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn dr53_compact_run_exact(){
        let mut cases=0u64;
        for (kind,stride) in [(0,16),(1,20)]{
            for count in 8..=32{
                for first in [0,1,128,256-count]{
                    let run=CompactRun{source:1,offset:1024,kind,stride,count,first};
                    for at in (960..1024+(count+2)*stride).step_by(4){
                        for source in [0,1]{
                            for k in [0,1]{
                                let expected=(0..count).find(|&i|source==1&&k==kind&&at==1024+i*stride)
                                    .map(|i|(first+i)|((i*(32-stride))<<8));
                                assert_eq!(run.entry((source,at,k)),expected);
                                cases+=1;
                            }
                        }
                        for n in [8,16,24,32]{
                            let expected=(0..n).any(|i|run.entry((1,at+i*stride,kind)).is_some());
                            assert_eq!(run.overlaps(1,at,kind,stride,n),expected);
                            cases+=1;
                        }
                    }
                }
            }
        }
        println!("DR53_COMPACT_RUN_EXACT cases={cases}");
    }
}
