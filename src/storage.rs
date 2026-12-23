use directories::ProjectDirs;
use serde::{Serialize, de::DeserializeOwned};

use std::{
    fs,
    io::Write,
    path::PathBuf,
};

pub fn directory() -> Result<PathBuf, String> {
    let dirs = ProjectDirs::from(
        "app",
        "NeTracker",
        "NeTracker",
    )
    .ok_or("Unable to locate data directory")?;

    let path = dirs.data_local_dir().to_path_buf();

    fs::create_dir_all(&path)
        .map_err(|e| e.to_string())?;

    Ok(path)
}

pub fn load<T>(name: &str) -> Result<T, String>
where
    T: DeserializeOwned + Default,
{
    let path = directory()?.join(name);

    if !path.exists() {
        return Ok(T::default());
    }

    let bytes = fs::read(path)
        .map_err(|e| e.to_string())?;

    serde_json::from_slice(&bytes)
        .map_err(|e| e.to_string())
}

pub fn save<T>(
    name: &str,
    data: &T,
) -> Result<(), String>
where
    T: Serialize,
{
    let dir = directory()?;

    let path = dir.join(name);

    let mut temporary =
        tempfile::NamedTempFile::new_in(&dir)
            .map_err(|e| e.to_string())?;

    let bytes = serde_json::to_vec(data)
        .map_err(|e| e.to_string())?;

    temporary.write_all(&bytes)
        .map_err(|e| e.to_string())?;

    temporary.flush()
        .map_err(|e| e.to_string())?;

    temporary.persist(path)
        .map_err(|e| e.error.to_string())?;

    Ok(())
}
