
#[cfg(test)]
impl HostHeap {
    pub(crate) fn prc_stream_write(&self,index:u32,frame:u64,due:u64)->u64 {
        let mut q=self.textures.lock().unwrap_or_else(|e|e.into_inner());
        q.written(index,frame,due,false);
        q.writes
    }
    pub(crate) fn prc_stream_pending(&self,below:u32)->usize {
        self.textures.lock().unwrap_or_else(|e|e.into_inner()).slots.keys().filter(|&&slot|slot<below).count()
    }
}
