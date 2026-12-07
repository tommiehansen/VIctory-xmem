//! Producer-side immutable body preparation. Integration into submit is
//! intentionally separate: upload preludes and mutable residency must still
//! be produced under the existing submission lock, with the original fence.
//! This packet never merges cuts or skips an empty part.

use std::ops::Range;

pub(super) struct PreparedBodies<T>{
    bodies:Box<[T]>,
    parts:Box<[usize]>,
}

impl<T> PreparedBodies<T>{
    /// The caller retains detached lists until the original retirement fence.
    /// Each body is acquired once. Failure consumes only this local packet.
    pub(super) fn prepare(order:&[usize],parts:&[usize],mut body:impl FnMut(usize)->Option<T>)->Option<Self>{
        if parts.iter().any(|&p|p>order.len()) || parts.windows(2).any(|p|p[0]>p[1]){
            return None;
        }
        let bodies=order.iter().copied().map(&mut body).collect::<Option<Vec<_>>>()?;
        Some(Self{bodies:bodies.into_boxed_slice(),parts:parts.into()})
    }

    /// The original lock-owned preparation adds zero/one prelude before
    /// each body, preserving the original order and all part boundaries.
    /// Return the original packet on failure, with no queue effects.
    pub(super) fn assemble(self,preludes:Vec<Option<T>>)->Result<PreparedParts<T>,Self>{
        if preludes.len()!=self.bodies.len(){return Err(self);}
        let mut firsts=Vec::with_capacity(self.bodies.len());
        let mut lists=Vec::with_capacity(self.bodies.len()+preludes.iter().filter(|x|x.is_some()).count());
        for (body,prelude) in self.bodies.into_vec().into_iter().zip(preludes){
            firsts.push(lists.len());
            if let Some(prelude)=prelude{lists.push(prelude);}
            lists.push(body);
        }
        // Original submit translates only starts of actual body lists;
        // a terminal part is not an additional empty queue call.
        let cuts=self.parts.iter().filter_map(|&p|firsts.get(p).copied()).collect::<Vec<_>>();
        Ok(PreparedParts{lists,cuts})
    }
}

pub(super) struct PreparedParts<T>{
    lists:Vec<T>,
    cuts:Vec<usize>,
}
impl<T> PreparedParts<T>{
    pub(super) fn lists(&self)->&[T]{&self.lists}
    pub(super) fn parts(&self)->impl Iterator<Item=Range<usize>>+'_{
        let mut from=0;
        self.cuts.iter().copied().chain([self.lists.len()]).map(move|to|{
            let part=from..to;
            from=to;
            part
        })
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn exact_original_order_and_empty_parts(){
        let mut cases=0;
        for n in 0..=6usize{
            let order:Vec<_>=(0..n).rev().collect();
            for mask in 0..(1usize<<n){
                for mut repeats in 0..3usize.pow((n+1) as u32){
                    let mut parts=Vec::new();
                    for i in 0..=n{
                        for _ in 0..repeats%3{parts.push(i);}
                        repeats/=3;
                    }
                    let mut acquired=Vec::new();
                    let packet=PreparedBodies::prepare(&order,&parts,|i|{acquired.push(i);Some(i*2+1)}).unwrap();
                    assert_eq!(acquired,order);
                    let preludes=(0..n).map(|i|(mask&(1<<i)!=0).then_some(order[i]*2)).collect::<Vec<_>>();
                    let mut original=Vec::new();let mut firsts=Vec::new();
                    for (i,p) in order.iter().zip(&preludes){
                        firsts.push(original.len());
                        if let Some(p)=p{original.push(*p);}
                        original.push(i*2+1);
                    }
                    let result=packet.assemble(preludes).ok().unwrap();
                    assert_eq!(result.lists(),original);
                    let mut from=0;
                    let original_parts=parts.iter().filter_map(|&p|firsts.get(p).copied()).chain([original.len()]).map(|to|{let x=from..to;from=to;x}).collect::<Vec<_>>();
                    assert_eq!(result.parts().collect::<Vec<_>>(),original_parts);
                    cases+=1;
                }
            }
        }
        println!("DR50_PREPARED_PARTS_EXACT cases={cases}");
    }
    #[test]
    fn ownership_and_refusal(){
        use std::sync::Arc;
        let refs=(0..3).map(Arc::new).collect::<Vec<_>>();
        assert!(PreparedBodies::prepare(&[0,1,2],&[3,2],|i|Some(refs[i].clone())).is_none());
        assert!(PreparedBodies::prepare(&[0,1,2],&[4],|i|Some(refs[i].clone())).is_none());
        assert!(PreparedBodies::prepare(&[0,1,2],&[1],|i|(i<2).then(||refs[i].clone())).is_none());
        assert!(refs.iter().all(|r|Arc::strong_count(r)==1));
        let p=PreparedBodies::prepare(&[2,0,1],&[0,1,1,3],|i|Some(refs[i].clone())).unwrap();
        assert!(refs.iter().all(|r|Arc::strong_count(r)==2));
        let p=p.assemble(vec![None]).err().unwrap();
        assert!(refs.iter().all(|r|Arc::strong_count(r)==2));
        let p=p.assemble(vec![None,None,None]).ok().unwrap();
        assert_eq!(p.lists().iter().map(|r|**r).collect::<Vec<_>>(),vec![2,0,1]);
        drop(p);
        assert!(refs.iter().all(|r|Arc::strong_count(r)==1));
        println!("DR50_PREPARED_OWNERSHIP_EXACT");
    }
}
