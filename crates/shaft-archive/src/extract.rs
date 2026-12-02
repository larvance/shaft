use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use flate2::read::GzDecoder;
use crate::sanitize::sanitize_archive_entry_path;

/// Maximum cumulative uncompressed bytes extracted from a single archive (1 GiB) to block zip bombs.
pub const MAX_ARCHIVE_EXTRACT_BYTES: u64 = 1024 * 1024 * 1024;

/// Maximum number of entries extracted from a single archive.
pub const MAX_ARCHIVE_ENTRIES: usize = 100_000;

fn copy_bounded<R: Read>(
    reader: &mut R,
    outfile: &mut File,
    total_extracted: &mut u64,
    entry_label: &str,
) -> Result<(), String> {
    let remaining = MAX_ARCHIVE_EXTRACT_BYTES.saturating_sub(*total_extracted);
    let mut limited = reader.take(remaining.saturating_add(1));
    let copied = std::io::copy(&mut limited, outfile)
        .map_err(|e| format!("Failed to extract {entry_label}: {e}"))?;
    if copied > remaining {
        return Err(format!(
            "Archive extraction aborted: exceeded MAX_ARCHIVE_EXTRACT_BYTES ({MAX_ARCHIVE_EXTRACT_BYTES} bytes)"
        ));
    }
    *total_extracted = total_extracted.saturating_add(copied);
    Ok(())
}

pub fn extract_archive<P: AsRef<Path>, Q: AsRef<Path>>(
    archive_path: P,
    destination_dir: Q,
) -> Result<(), String> {
    let src = archive_path.as_ref();
    let dst = destination_dir.as_ref();

    if !src.exists() {
        return Err(format!("Archive file does not exist: {}", src.display()));
    }

    if !dst.exists() {
        std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    }

    let ext = src
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "zip" => extract_zip(src, dst),
        "tar" => extract_tar(src, dst),
        "gz" | "tgz" => extract_tar_gz(src, dst),
        _ => {
            // Check file signatures
            let mut magic = [0u8; 4];
            if let Ok(mut f) = File::open(src) {
                let _ = f.read_exact(&mut magic);
                if magic.starts_with(b"PK\x03\x04") {
                    return extract_zip(src, dst);
                }
                if magic.starts_with(&[0x1F, 0x8B]) {
                    return extract_tar_gz(src, dst);
                }
            }
            extract_tar(src, dst)
        }
    }
}

fn extract_zip(src: &Path, dst: &Path) -> Result<(), String> {
    let file = File::open(src).map_err(|e| format!("Failed to open ZIP: {}", e))?;
    let reader = BufReader::new(file);
    let mut zip = zip::ZipArchive::new(reader).map_err(|e| format!("Invalid ZIP archive: {}", e))?;
    if zip.len() > MAX_ARCHIVE_ENTRIES {
        return Err(format!(
            "ZIP archive has {} entries exceeding safety cap {MAX_ARCHIVE_ENTRIES}",
            zip.len()
        ));
    }

    let mut total_extracted: u64 = 0;

    for i in 0..zip.len() {
        let mut file = zip
            .by_index(i)
            .map_err(|e| format!("Failed to read ZIP entry #{}: {}", i, e))?;

        if file.is_symlink() {
            return Err(format!("Security refusal: symlink entry blocked in ZIP (#{i})"));
        }

        let entry_name = file.name().map_err(|e| e.to_string())?.to_string();
        let target_path = sanitize_archive_entry_path(&entry_name, dst)?;

        if file.is_dir() {
            std::fs::create_dir_all(&target_path)
                .map_err(|e| format!("Failed to create directory {}: {}", target_path.display(), e))?;
        } else {
            if let Some(parent) = target_path.parent() {
                if !parent.exists() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            let mut outfile = File::create(&target_path)
                .map_err(|e| format!("Failed to create file {}: {}", target_path.display(), e))?;
            copy_bounded(&mut file, &mut outfile, &mut total_extracted, &entry_name)?;
        }
    }

    Ok(())
}

fn extract_tar_reader<R: Read>(mut archive: tar::Archive<R>, dst: &Path) -> Result<(), String> {
    let entries = archive
        .entries()
        .map_err(|e| format!("Failed to read TAR entries: {}", e))?;

    let mut count: usize = 0;
    let mut total_extracted: u64 = 0;

    for entry_res in entries {
        count += 1;
        if count > MAX_ARCHIVE_ENTRIES {
            return Err(format!(
                "TAR archive exceeded MAX_ARCHIVE_ENTRIES ({MAX_ARCHIVE_ENTRIES})"
            ));
        }
        let mut entry = entry_res.map_err(|e| format!("Invalid TAR entry: {}", e))?;
        let entry_type = entry.header().entry_type();
        if entry_type.is_symlink() || entry_type.is_hard_link() {
            return Err("Security refusal: symlink/hardlink entry blocked in TAR archive".to_string());
        }

        let entry_path = entry
            .path()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();

        let target_path = sanitize_archive_entry_path(&entry_path, dst)?;

        if entry_type.is_dir() {
            std::fs::create_dir_all(&target_path)
                .map_err(|e| format!("Failed to create directory {}: {}", target_path.display(), e))?;
        } else if entry_type.is_file() {
            if let Some(parent) = target_path.parent() {
                if !parent.exists() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            let mut outfile = File::create(&target_path)
                .map_err(|e| format!("Failed to create file {}: {}", target_path.display(), e))?;
            copy_bounded(&mut entry, &mut outfile, &mut total_extracted, &entry_path)?;
        }
    }

    Ok(())
}

fn extract_tar(src: &Path, dst: &Path) -> Result<(), String> {
    let file = File::open(src).map_err(|e| format!("Failed to open TAR: {}", e))?;
    let reader = BufReader::new(file);
    extract_tar_reader(tar::Archive::new(reader), dst)
}

fn extract_tar_gz(src: &Path, dst: &Path) -> Result<(), String> {
    let file = File::open(src).map_err(|e| format!("Failed to open TAR.GZ: {}", e))?;
    let reader = BufReader::new(file);
    let gz = GzDecoder::new(reader);
    extract_tar_reader(tar::Archive::new(gz), dst)
}
