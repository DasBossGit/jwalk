use std::path::Path;
use triomphe::Arc;

use crate::{ClientState, Error};

/// A reduced, but public, version of ReadDirSpec
pub struct ReadChildren<C: ClientState> {
    /// Path that will be used to read child entries. This is
    /// automatically set for directories.
    pub(crate) path: Arc<Path>,
    /// If the resulting `fs::read_dir` generates an error
    /// then that error is stored here.
    pub(crate) error: Option<Error>,
    /// Use this to customize the ReadDirState passed to the next
    /// process_read_dir.
    /// If None, will clone the previous ReadDirState after the parent
    /// call to process_read_dir.
    pub client_read_state: Option<C::ReadDirState>,
}

impl<C: ClientState> ReadChildren<C> {
    #[inline]
    #[cfg_attr(feature = "tracing", ::tracy_tracing::instrument)]
    pub(crate) fn new(path: &Path) -> Self {
        Self {
            path: {
                // Path is internally a unsized OsStr, is a Slice, is a Wtf8, is a unsized [u8], so a cast from [u8] to Path is safe.
                let arc: Arc<[u8]> = Arc::from(path.as_os_str().as_encoded_bytes());
                unsafe { Arc::from_raw(Arc::into_raw(arc) as *const Path) }
            },
            error: None,
            client_read_state: None,
        }
    }

    #[inline(always)]
    #[cfg_attr(feature = "tracing", ::tracy_tracing::instrument)]
    /// Return the error stored that occurred when reading the directory.
    pub fn error(&self) -> Option<&Error> {
        self.error.as_ref()
    }
}
