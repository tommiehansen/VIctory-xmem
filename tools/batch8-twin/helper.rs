
#[cfg(test)]
impl HostList {
    pub(crate) fn batch8_twin_states(&self)->Vec<(bool,[Option<bool>;2])> {
        self.twins.lock().unwrap_or_else(|e|e.into_inner()).values().map(|u|(u.writing,u.behind)).collect()
    }
}
