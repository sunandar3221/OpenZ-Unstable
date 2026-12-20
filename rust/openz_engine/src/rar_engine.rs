use crate::error::{EngineError, EngineResult};
use crate::model::{ArchiveNode, ProgressReporter};
use std::fs::File;
use std::io::Read;
use std::path::Path;

const RAR5_MAGIC: [u8; 8] = [0x52, 0x61, 0x72, 0x21, 0x1A, 0x07, 0x01, 0x00];
const RAR_UNSUPPORTED: &str = "RAR is not supported by the pure-Rust archive engine";

pub fn is_rar5(path: &Path) -> bool {
    let Ok(mut file) = File::open(path) else {
        return false;
    };
    let mut buf = [0u8; 8];
    matches!(file.read_exact(&mut buf), Ok(())) && buf == RAR5_MAGIC
}

pub fn is_encrypted(_path: &Path) -> bool {
    false
}

pub fn list(_path: &Path, _password: Option<&str>) -> EngineResult<Vec<ArchiveNode>> {
    Err(EngineError::UnsupportedFormat(RAR_UNSUPPORTED.to_string()))
}

pub fn extract(
    _path: &Path,
    _password: Option<&str>,
    _dest_dir: &Path,
    _progress: &mut dyn ProgressReporter,
) -> EngineResult<Vec<String>> {
    Err(EngineError::UnsupportedFormat(RAR_UNSUPPORTED.to_string()))
}

pub fn extract_entry(
    _path: &Path,
    _password: Option<&str>,
    _entry_name: &str,
    _dest: &Path,
) -> EngineResult<bool> {
    Err(EngineError::UnsupportedFormat(RAR_UNSUPPORTED.to_string()))
}

pub fn extract_selected(
    _path: &Path,
    _password: Option<&str>,
    _inner_base: &str,
    _selected: &[(String, bool)],
    _dest_dir: &Path,
    _progress: &mut dyn ProgressReporter,
) -> EngineResult<Vec<String>> {
    Err(EngineError::UnsupportedFormat(RAR_UNSUPPORTED.to_string()))
}
