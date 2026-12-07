//! A launch extent from a complete, immutable indirect-job table.
//! It certifies only the CPU-published job count, never GPU argument values.

#[derive(Debug,PartialEq,Eq)]
pub(crate) struct SealedLaunch {
    groups:u32,
}

impl SealedLaunch {
    pub(crate) fn new(capacity:u32, scan:bool, count:u32)->Option<Self>{
        if !matches!(capacity,256|1024) || count==0 || count>capacity{return None;}
        Some(Self{groups:if scan{1}else{count.div_ceil(64)}})
    }

    pub(crate) fn groups(&self)->u32{self.groups}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn dr54_sealed_extent_exact(){
        let mut cases=0;
        for capacity in [256,1024]{
            for scan in [false,true]{
                for count in 0..=capacity+1{
                    let got=SealedLaunch::new(capacity,scan,count).map(|p|p.groups());
                    let want=if count==0||count>capacity{None}else if scan{Some(1)}else{Some((count+63)/64)};
                    assert_eq!(got,want);
                    cases+=1;
                }
            }
        }
        for capacity in [0,1,64,255,257,1023,1025,u32::MAX]{
            assert!(SealedLaunch::new(capacity,false,1).is_none());
            cases+=1;
        }
        println!("DR54_SEALED_EXTENT_EXACT cases={cases}");
    }
}
