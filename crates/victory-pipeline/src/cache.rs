use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use anyhow::{Context, Result};

use crate::Converter;

/// Identifies one conversion result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheKey(blake3::Hash);

impl CacheKey {
    pub fn new(converter: &dyn Converter, input: &[u8]) -> Self {
        let mut h = blake3::Hasher::new();
        h.update(converter.id().as_bytes());
        h.update(&[0]);
        h.update(&converter.version().to_le_bytes());
        h.update(input);
        CacheKey(h.finalize())
    }

    /// Same key as hashing the concatenation, without allocating it.
    pub fn new_parts(converter: &dyn Converter, input: &[&[u8]]) -> Self {
        let mut h = blake3::Hasher::new();
        h.update(converter.id().as_bytes());
        h.update(&[0]);
        h.update(&converter.version().to_le_bytes());
        for part in input {
            h.update(part);
        }
        CacheKey(h.finalize())
    }

    pub fn to_hex(&self) -> String {
        self.0.to_hex().to_string()
    }
}

/// Content-addressed store under the user's cache directory.
#[derive(Debug, Clone)]
pub struct Cache {
    root: PathBuf,
}

impl Cache {
    /// Opens (creating) a cache at `root`. Refuses locations inside the repo.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        victory_core::ensure_outside_repo(&root)?;
        std::fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
        Ok(Cache { root })
    }

    pub fn path_for(&self, key: &CacheKey) -> PathBuf {
        let hex = key.to_hex();
        self.root.join(&hex[..2]).join(&hex[2..])
    }

    /// Returns the cached output for `input`, converting it first if needed.
    pub fn get_or_convert(&self, converter: &dyn Converter, input: &[u8]) -> Result<PathBuf> {
        let key = CacheKey::new(converter, input);
        self.get_or_convert_key(converter, key, || converter.convert(input))
    }

    /// Convert borrowed segments without copying them on cache hits.
    pub fn get_or_convert_parts(
        &self, converter: &dyn Converter, input: &[&[u8]],
    ) -> Result<PathBuf> {
        let key = CacheKey::new_parts(converter, input);
        self.get_or_convert_key(converter, key, || converter.convert_parts(input))
    }

    fn get_or_convert_key(
        &self, converter: &dyn Converter, key: CacheKey,
        convert: impl FnOnce() -> Result<Vec<u8>>,
    ) -> Result<PathBuf> {
        let path = self.path_for(&key);
        if path.is_file() {
            tracing::trace!(converter = converter.id(), key = %key.to_hex(), "cache hit");
            return Ok(path);
        }
        self.publish(&path, converter, convert)?;
        Ok(path)
    }

    /// Read the cached bytes through the file handle rather than first
    /// querying the path's metadata and then reopening it.
    pub fn read_or_convert(
        &self, converter:&dyn Converter, input:&[u8],
    )->Result<(PathBuf,Option<Vec<u8>>)> {
        let key=CacheKey::new(converter,input);
        self.read_or_convert_key(converter,key,||converter.convert(input))
    }

    pub fn read_or_convert_parts(
        &self, converter:&dyn Converter, input:&[&[u8]],
    )->Result<(PathBuf,Option<Vec<u8>>)> {
        let key=CacheKey::new_parts(converter,input);
        self.read_or_convert_key(converter,key,||converter.convert_parts(input))
    }

    // Same exact hashed path, without allocating a temporary hex String
    // and two successive joined PathBuf values.
    fn read_path_for(&self,key:&CacheKey)->PathBuf {
        let hex=key.0.to_hex();
        let mut path=PathBuf::with_capacity(self.root.as_os_str().len()+66);
        path.push(&self.root);
        path.push(&hex[..2]);
        path.push(&hex[2..]);
        path
    }

    fn read_or_convert_key(
        &self, converter:&dyn Converter,key:CacheKey,
        convert:impl FnOnce()->Result<Vec<u8>>,
    )->Result<(PathBuf,Option<Vec<u8>>)> {
        use std::io::Read;
        let path=self.read_path_for(&key);
        let hit=File::open(&path).and_then(|mut file| {
            let metadata=file.metadata()?;
            if !metadata.is_file() {
                return Err(io::Error::other("cache entry is not a regular file"));
            }
            let mut data=Vec::new();
            if let Ok(size)=usize::try_from(metadata.len()) {
                data.try_reserve_exact(size).map_err(io::Error::other)?;
            }
            file.read_to_end(&mut data)?;
            Ok(data)
        });
        match hit {
            Ok(data) => {
                tracing::trace!(converter=converter.id(), key=%key.to_hex(), "cache hit");
                return Ok((path,Some(data)));
            }
            // A concurrent publisher may have won the race. As before,
            // competing conversions publish only complete files.
            Err(e) if e.kind()==io::ErrorKind::NotFound => {}
            Err(_) if path.is_file() => {
                // Preserve the original caller's corruption/IO recovery.
                let data=std::fs::read(&path).ok();
                return Ok((path,data));
            }
            Err(_) => {}
        }
        self.publish(&path,converter,convert)?;
        let data=std::fs::read(&path).ok();
        Ok((path,data))
    }

    fn publish(
        &self,path:&Path,converter:&dyn Converter,
        convert:impl FnOnce()->Result<Vec<u8>>,
    )->Result<()> {
        let output = convert()
            .with_context(|| format!("converter {} v{}", converter.id(), converter.version()))?;
        let dir = path.parent().expect("hashed path has a parent");
        std::fs::create_dir_all(dir)?;
        // Write-then-rename so readers never see partial output.
        let (tmp, mut file) = tempfile_in(dir)?;
        let written = file.write_all(&output);
        drop(file);
        let published = written.and_then(|()| std::fs::rename(&tmp, &path));
        if published.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        published?;
        Ok(())
    }
}

fn tempfile_in(dir: &Path) -> io::Result<(PathBuf, File)> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    create_tempfile_in(dir, &COUNTER)
}

fn create_tempfile_in(dir: &Path, counter: &AtomicU64) -> io::Result<(PathBuf, File)> {
    // An interrupted writer can leave a file behind, and process IDs are
    // reused. Keep it intact and try a new name rather than failing a miss.
    for _ in 0..128 {
        let n = counter.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!(".tmp-{}-{n}", std::process::id()));
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "could not create a unique cache staging file after 128 attempts",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Upper {
        version: u32,
        runs: AtomicUsize,
    }

    impl Converter for Upper {
        fn id(&self) -> &'static str {
            "test.upper"
        }
        fn version(&self) -> u32 {
            self.version
        }
        fn convert(&self, input: &[u8]) -> Result<Vec<u8>> {
            self.runs.fetch_add(1, Ordering::Relaxed);
            Ok(input.to_ascii_uppercase())
        }
    }

    #[test]
    fn segmented_keys_match_legacy_and_share_publication() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = Cache::open(tmp.path().join("cache")).unwrap();
        let conv = Upper { version: 3, runs: AtomicUsize::new(0) };
        let prefix = [7u8; 32];
        for n in [0,1,31,32,63,64,65,991,992,993,1023,1024,1025,4096,65536] {
            let bytes: Vec<u8> = (0..n).map(|i| (i % 251) as u8).collect();
            let parts = [prefix.as_slice(), bytes.as_slice()];
            let joined = parts.concat();
            let key=CacheKey::new(&conv,&joined);
            assert_eq!(key, CacheKey::new_parts(&conv,&parts));
            assert_eq!(cache.path_for(&key),cache.read_path_for(&key));
            let runs = conv.runs.load(Ordering::Relaxed);
            let first = cache.get_or_convert_parts(&conv,&parts).unwrap();
            let second = cache.get_or_convert(&conv,&joined).unwrap();
            assert_eq!(first,second);
            assert_eq!(std::fs::read(first).unwrap(),joined.to_ascii_uppercase());
            assert_eq!(conv.runs.load(Ordering::Relaxed),runs+1);
        }
    }

    #[test]
    fn segmented_and_contiguous_concurrent_publication() {
        use std::sync::Barrier;
        struct Concurrent<'a>(&'a Barrier);
        impl Converter for Concurrent<'_> {
            fn id(&self) -> &'static str { "test.concurrent" }
            fn version(&self) -> u32 { 1 }
            fn convert(&self, input: &[u8]) -> Result<Vec<u8>> {
                self.0.wait();
                Ok(input.to_vec())
            }
        }
        let tmp = tempfile::tempdir().unwrap();
        let cache = Cache::open(tmp.path().join("cache")).unwrap();
        let prefix = [7u8;32];
        let payload = vec![19u8;65536];
        let parts = [prefix.as_slice(),payload.as_slice()];
        let joined = parts.concat();
        let barrier = Barrier::new(2);
        let conv = Concurrent(&barrier);
        let path = cache.path_for(&CacheKey::new(&conv,&joined));
        std::thread::scope(|scope| {
            let a = scope.spawn(|| cache.get_or_convert(&conv,&joined).unwrap());
            let b = scope.spawn(|| cache.read_or_convert_parts(&conv,&parts).unwrap());
            assert_eq!(a.join().unwrap(),path);
            let (published,bytes)=b.join().unwrap();
            assert_eq!(published,path);
            assert_eq!(bytes.as_deref(),Some(joined.as_slice()));
        });
        assert_eq!(std::fs::read(&path).unwrap(),joined);
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(),1);
        // A hit must not enter the converter's two-party barrier again.
        assert_eq!(cache.get_or_convert_parts(&conv,&parts).unwrap(),path);
        let (hit,bytes)=cache.read_or_convert(&conv,&joined).unwrap();
        assert_eq!(hit,path);
        assert_eq!(bytes.as_deref(),Some(joined.as_slice()));
    }

    #[test]
    fn converts_once_then_hits() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = Cache::open(tmp.path().join("cache")).unwrap();
        let conv = Upper {
            version: 1,
            runs: AtomicUsize::new(0),
        };
        let a = cache.get_or_convert(&conv, b"abc").unwrap();
        let b = cache.get_or_convert(&conv, b"abc").unwrap();
        assert_eq!(a, b);
        assert_eq!(std::fs::read(&a).unwrap(), b"ABC");
        assert_eq!(conv.runs.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn failed_publication_removes_the_staging_file() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = Cache::open(tmp.path().join("cache")).unwrap();
        let conv = Upper {
            version: 1,
            runs: AtomicUsize::new(0),
        };
        let path = cache.path_for(&CacheKey::new(&conv, b"abc"));
        std::fs::create_dir_all(&path).unwrap();

        assert!(cache.get_or_convert(&conv, b"abc").is_err());
        assert!(path.is_dir());
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap()).unwrap().count(),
            1
        );
    }

    #[test]
    fn staging_retries_collisions_without_changing_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        let counter = AtomicU64::new(0);
        for n in 0..2 {
            std::fs::write(
                dir.path().join(format!(".tmp-{}-{n}", std::process::id())),
                b"stale",
            )
            .unwrap();
        }

        let (path, mut file) = create_tempfile_in(dir.path(), &counter).unwrap();
        file.write_all(b"fresh").unwrap();
        drop(file);
        assert_eq!(
            path.file_name().unwrap(),
            format!(".tmp-{}-2", std::process::id()).as_str()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"fresh");
        for n in 0..2 {
            assert_eq!(
                std::fs::read(dir.path().join(format!(".tmp-{}-{n}", std::process::id()))).unwrap(),
                b"stale"
            );
        }
        assert_eq!(counter.load(Ordering::Relaxed), 3);
    }

    #[test]
    fn staging_collision_retries_are_bounded() {
        let dir = tempfile::tempdir().unwrap();
        let counter = AtomicU64::new(0);
        for n in 0..128 {
            std::fs::write(
                dir.path().join(format!(".tmp-{}-{n}", std::process::id())),
                b"stale",
            )
            .unwrap();
        }

        let error = create_tempfile_in(dir.path(), &counter).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(counter.load(Ordering::Relaxed), 128);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 128);
    }

    #[test]
    fn staging_does_not_retry_other_io_errors() {
        let dir = tempfile::tempdir().unwrap();
        let counter = AtomicU64::new(0);
        let missing = dir.path().join("missing");

        let error = create_tempfile_in(&missing, &counter).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::NotFound);
        assert_eq!(counter.load(Ordering::Relaxed), 1);
        assert!(!missing.exists());
    }

    #[test]
    fn version_bump_invalidates() {
        let v1 = Upper {
            version: 1,
            runs: AtomicUsize::new(0),
        };
        let v2 = Upper {
            version: 2,
            runs: AtomicUsize::new(0),
        };
        assert_ne!(CacheKey::new(&v1, b"x"), CacheKey::new(&v2, b"x"));
    }

    #[test]
    fn refuses_cache_inside_repo() {
        let inside = Path::new(env!("CARGO_MANIFEST_DIR")).join("cache");
        assert!(Cache::open(inside).is_err());
    }
}
