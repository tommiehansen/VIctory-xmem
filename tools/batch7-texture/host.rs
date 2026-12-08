
#[cfg(test)]
impl HostList {
    pub(crate) fn batch7_note_texture_copy(&self,copy:std::sync::Arc<crate::resource::HostTexture>,mask:u64){
        self.deferred().copied_into.push((copy,mask));
    }
}
