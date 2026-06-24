use std::cmp::Ordering;

#[derive(Clone, Debug)]
pub struct IndexPath {
    pub indices: Vec<usize>,
}

impl IndexPath {
    #[inline(always)]
    #[cfg_attr(feature = "tracing", ::tracy_tracing::instrument)]
    pub fn new(indices: Vec<usize>) -> IndexPath {
        IndexPath { indices }
    }

    #[inline(always)]
    #[cfg_attr(feature = "tracing", ::tracy_tracing::instrument)]
    pub fn adding(&self, index: usize) -> IndexPath {
        let mut indices = self.indices.clone();
        indices.push(index);
        IndexPath::new(indices)
    }

    #[inline(always)]
    #[cfg_attr(feature = "tracing", ::tracy_tracing::instrument)]
    pub fn push(&mut self, index: usize) {
        self.indices.push(index);
    }

    #[inline(always)]
    #[cfg_attr(feature = "tracing", ::tracy_tracing::instrument)]
    pub fn increment_last(&mut self) {
        *self.indices.last_mut().unwrap() += 1;
    }

    #[inline(always)]
    #[cfg_attr(feature = "tracing", ::tracy_tracing::instrument)]
    pub fn pop(&mut self) -> Option<usize> {
        self.indices.pop()
    }

    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }
}

impl PartialEq for IndexPath {
    #[inline(always)]
    fn eq(&self, o: &Self) -> bool {
        self.indices.eq(&o.indices)
    }
}

impl Eq for IndexPath {}

impl PartialOrd for IndexPath {
    #[inline(always)]
    #[cfg_attr(feature = "tracing", ::tracy_tracing::instrument)]
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(o.indices.cmp(&self.indices))
    }
}

impl Ord for IndexPath {
    #[inline(always)]
    fn cmp(&self, o: &Self) -> Ordering {
        o.indices.cmp(&self.indices)
    }
}
