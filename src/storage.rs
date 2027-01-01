//! Shared host file operations. A new Windows file inherits the user's
//! directory ACL. The Unix create mode restricts it even with a loose umask.
use std::{fs::OpenOptions, io, path::Path};

pub fn private_file() -> OpenOptions {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.write(true).create_new(true);
    options
}

// Flush file contents before renaming on both platforms. Windows cannot
// flush a directory through a normal read handle.
pub fn sync_directory(dir: impl AsRef<Path>) -> io::Result<()> {
    #[cfg(unix)]
    return std::fs::File::open(dir)?.sync_all();
    #[cfg(windows)]
    {
        let _ = dir;
        Ok(())
    }
}

#[cfg(windows)]
pub fn local_data() -> Option<std::path::PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(env!("CARGO_PKG_NAME")))
}
