use std::fs;
use std::io::Write;
use std::path::{Component, Path};
use std::time::Duration;

use anyhow::Result;
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use super::util::is_yes;

const GITHUB_OWNER: &str = "ishtiaque05";
const GITHUB_REPO: &str = "sekrets";
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VersionComparison {
    UpToDate,
    AheadOfLatest,
    UpdateAvailable,
}

#[derive(serde::Deserialize)]
pub(crate) struct Release {
    pub tag_name: String,
    pub assets: Vec<Asset>,
}

#[derive(serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub(crate) struct Asset {
    pub name: String,
    pub browser_download_url: String,
}

pub fn handle_self_update() -> Result<()> {
    let current_version = env!("CARGO_PKG_VERSION");
    println!("Current version: v{}", current_version);
    println!("Checking for updates...");

    let client = http_client()?;
    let latest = fetch_latest_release(&client)?;

    let (current_ver, latest_ver, cmp) = compare_versions(current_version, &latest.tag_name)?;
    match cmp {
        VersionComparison::UpToDate => {
            println!("sekrets is up to date (v{}).", current_ver);
            return Ok(());
        }
        VersionComparison::AheadOfLatest => {
            println!(
                "sekrets is up to date (current v{} is newer than latest release v{}).",
                current_ver, latest_ver
            );
            return Ok(());
        }
        VersionComparison::UpdateAvailable => {}
    }

    print!(
        "New version available: v{} (current: v{}). Update? (y/n): ",
        latest_ver, current_ver
    );
    std::io::stdout().flush()?;

    let response = if sekrets_core::is_test_mode_allowed() && std::env::var("TEST_MODE").is_ok() {
        "n".to_string()
    } else {
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        input
    };

    if !is_yes(&response) {
        println!("Update cancelled.");
        return Ok(());
    }

    let candidates = candidate_asset_names()?;
    let asset = select_asset(&latest.assets, candidates).ok_or_else(|| {
        anyhow::anyhow!(
            "No release asset found for {}/{} (expected one of: {})",
            std::env::consts::OS,
            std::env::consts::ARCH,
            candidates.join(", ")
        )
    })?;

    let current_exe = std::env::current_exe()
        .map_err(|e| anyhow::anyhow!("Cannot determine binary path: {}", e))?;
    let current_exe = fs::canonicalize(&current_exe).unwrap_or(current_exe);

    // Check install method and directory writability BEFORE downloading large binaries.
    check_install_target(&current_exe)?;

    println!("Downloading {}...", asset.name);
    let binary_data = download_asset(&client, &asset.browser_download_url)?;

    if let Some(sums_asset) = latest.assets.iter().find(|a| a.name == "SHA256SUMS.txt") {
        println!("Verifying SHA-256 checksum...");
        let sums_bytes = download_asset(&client, &sums_asset.browser_download_url)?;
        let sums_text = std::str::from_utf8(&sums_bytes)
            .map_err(|_| anyhow::anyhow!("SHA256SUMS.txt is not valid UTF-8"))?;
        let expected_hex = parse_sha256sums_for_asset(sums_text, &asset.name)?;
        verify_sha256(&binary_data, &expected_hex)?;
    }

    install_update(&binary_data, &current_exe, &asset.name)?;

    println!("Updated to v{}.", latest_ver);

    Ok(())
}

pub(crate) fn compare_versions(
    current: &str,
    latest_tag: &str,
) -> Result<(semver::Version, semver::Version, VersionComparison)> {
    let current_ver = semver::Version::parse(current.trim().trim_start_matches(['v', 'V']))
        .map_err(|e| anyhow::anyhow!("Invalid current version '{}': {}", current, e))?;
    let latest_ver = semver::Version::parse(latest_tag.trim().trim_start_matches(['v', 'V']))
        .map_err(|e| anyhow::anyhow!("Invalid release version '{}': {}", latest_tag, e))?;

    let cmp = match latest_ver.cmp(&current_ver) {
        std::cmp::Ordering::Greater => VersionComparison::UpdateAvailable,
        std::cmp::Ordering::Equal => VersionComparison::UpToDate,
        std::cmp::Ordering::Less => VersionComparison::AheadOfLatest,
    };

    Ok((current_ver, latest_ver, cmp))
}

pub(crate) fn candidate_asset_names_for(os: &str, arch: &str) -> Result<&'static [&'static str]> {
    match (os, arch) {
        ("linux", "x86_64") => Ok(&["sekrets-linux-x86_64.tar.gz", "sekrets-linux.tar.gz"]),
        ("linux", "aarch64") => Ok(&["sekrets-linux-aarch64.tar.gz"]),
        ("macos", "aarch64") => Ok(&["sekrets-macos-aarch64.tar.gz", "sekrets-macos.tar.gz"]),
        ("macos", "x86_64") => Ok(&["sekrets-macos-x86_64.tar.gz", "sekrets-macos.tar.gz"]),
        _ => Err(anyhow::anyhow!(
            "Self-update is not supported on {}/{}. Download manually from GitHub.",
            os,
            arch
        )),
    }
}

pub(crate) fn candidate_asset_names() -> Result<&'static [&'static str]> {
    candidate_asset_names_for(std::env::consts::OS, std::env::consts::ARCH)
}

pub(crate) fn select_asset<'a>(assets: &'a [Asset], candidates: &[&str]) -> Option<&'a Asset> {
    candidates
        .iter()
        .find_map(|candidate| assets.iter().find(|a| a.name == *candidate))
}

fn http_client() -> Result<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .user_agent(concat!("sekrets-updater/", env!("CARGO_PKG_VERSION")))
        .timeout(HTTP_TIMEOUT)
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build HTTP client: {}", e))
}

fn check_rate_limit(response: &reqwest::blocking::Response) -> Result<()> {
    if matches!(
        response.status(),
        reqwest::StatusCode::FORBIDDEN | reqwest::StatusCode::TOO_MANY_REQUESTS
    ) {
        return Err(anyhow::anyhow!(
            "GitHub API rate limit exceeded (HTTP {}). Try again later.",
            response.status().as_u16()
        ));
    }
    Ok(())
}

fn fetch_latest_release(client: &reqwest::blocking::Client) -> Result<Release> {
    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        GITHUB_OWNER, GITHUB_REPO
    );

    let response = client.get(&url).send().map_err(|e| {
        anyhow::anyhow!(
            "Failed to check for updates: {}. Check your internet connection.",
            e
        )
    })?;

    check_rate_limit(&response)?;

    let response = response
        .error_for_status()
        .map_err(|e| anyhow::anyhow!("Failed to check for updates: {}", e))?;

    response
        .json::<Release>()
        .map_err(|e| anyhow::anyhow!("Failed to parse release info: {}", e))
}

fn download_asset(client: &reqwest::blocking::Client, url: &str) -> Result<Vec<u8>> {
    let response = client.get(url).send()?;
    check_rate_limit(&response)?;
    let response = response
        .error_for_status()
        .map_err(|e| anyhow::anyhow!("Download failed: {}", e))?;
    let bytes = response.bytes()?;
    Ok(bytes.to_vec())
}

pub(crate) fn parse_sha256sums_for_asset(sums_txt: &str, asset_name: &str) -> Result<String> {
    for raw_line in sums_txt.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, char::is_whitespace);
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(rest) = parts.next() else {
            continue;
        };

        let filename = rest.trim_start().trim_start_matches('*');
        let normalized_name = filename.strip_prefix("./").unwrap_or(filename);
        let basename = normalized_name
            .rsplit('/')
            .next()
            .unwrap_or(normalized_name);

        if normalized_name == asset_name || basename == asset_name {
            let hash_lower = hash.to_ascii_lowercase();
            if hash_lower.len() != 64 || !hash_lower.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(anyhow::anyhow!(
                    "Malformed SHA-256 entry for {} in SHA256SUMS.txt",
                    asset_name
                ));
            }
            return Ok(hash_lower);
        }
    }

    Err(anyhow::anyhow!(
        "SHA256SUMS.txt does not contain an entry for {}",
        asset_name
    ))
}

pub(crate) fn verify_sha256(data: &[u8], expected_hex: &str) -> Result<()> {
    let expected = expected_hex.trim().to_ascii_lowercase();
    let digest = Sha256::digest(data);
    let actual: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
    if actual != expected {
        return Err(anyhow::anyhow!(
            "SHA-256 checksum mismatch (expected {}, got {})",
            expected,
            actual
        ));
    }
    Ok(())
}

pub(crate) fn is_path_writable(path: &Path) -> bool {
    let Some(parent) = path.parent() else {
        return false;
    };
    let parent = if parent.as_os_str().is_empty() {
        Path::new(".")
    } else {
        parent
    };
    NamedTempFile::new_in(parent).is_ok()
}

pub(crate) fn check_install_target(target_path: &Path) -> Result<()> {
    if target_path.to_string_lossy().contains("/Cellar/") {
        println!(
            "sekrets is installed via Homebrew at {}.",
            target_path.display()
        );
        println!("Run: brew upgrade sekrets");
        return Err(anyhow::anyhow!(
            "Managed by Homebrew ({}); update with: brew upgrade sekrets",
            target_path.display()
        ));
    }

    if !is_path_writable(target_path) {
        if target_path == Path::new("/usr/bin/sekrets") {
            println!(
                "Permission required. sekrets is installed at {} (dpkg / apt).",
                target_path.display()
            );
            println!("Update via your package manager (apt / .deb) or run: sudo sekrets --update");
            return Err(anyhow::anyhow!(
                "Permission denied updating {}: update via apt / .deb or run: sudo sekrets --update",
                target_path.display()
            ));
        }

        println!(
            "Permission required. sekrets is installed at {}",
            target_path.display()
        );
        println!("Run: sudo sekrets --update");
        return Err(anyhow::anyhow!(
            "Permission denied updating {}: run `sudo sekrets --update`",
            target_path.display()
        ));
    }

    Ok(())
}

fn stage_binary_entry<R: std::io::Read>(
    entry: &mut R,
    target_parent: &Path,
) -> Result<NamedTempFile> {
    let mut staged = NamedTempFile::new_in(target_parent)?;
    std::io::copy(entry, staged.as_file_mut())?;
    staged.as_file_mut().flush()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(staged.path(), fs::Permissions::from_mode(0o755))?;
    }
    staged.as_file().sync_all()?;
    Ok(staged)
}

pub(crate) fn install_update(
    archive_data: &[u8],
    target_path: &Path,
    asset_name: &str,
) -> Result<()> {
    if !asset_name.ends_with(".tar.gz") {
        return Err(anyhow::anyhow!(
            "Unsupported archive format: {}",
            asset_name
        ));
    }

    let target_parent = match target_path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    let sibling_gui_path = target_parent.join("sekrets-gui");
    let update_sibling_gui = sibling_gui_path.is_file();

    let tar_gz = std::io::Cursor::new(archive_data);
    let decoder = flate2::read::GzDecoder::new(tar_gz);
    let mut archive = tar::Archive::new(decoder);

    let mut staged_cli: Option<NamedTempFile> = None;
    let mut staged_gui: Option<NamedTempFile> = None;

    for entry_res in archive.entries()? {
        let mut entry = entry_res?;
        if !entry.header().entry_type().is_file() {
            continue;
        }

        let entry_path = entry.path()?;
        if entry_path.components().any(|c| {
            matches!(
                c,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        }) {
            continue;
        }

        match entry_path.file_name().and_then(|n| n.to_str()) {
            Some("sekrets") => {
                if staged_cli.is_some() {
                    return Err(anyhow::anyhow!(
                        "Archive contains duplicate 'sekrets' entries"
                    ));
                }
                staged_cli = Some(stage_binary_entry(&mut entry, target_parent)?);
            }
            Some("sekrets-gui") if update_sibling_gui => {
                if staged_gui.is_some() {
                    return Err(anyhow::anyhow!(
                        "Archive contains duplicate 'sekrets-gui' entries"
                    ));
                }
                staged_gui = Some(stage_binary_entry(&mut entry, target_parent)?);
            }
            _ => {}
        }
    }

    let Some(cli_temp) = staged_cli else {
        return Err(anyhow::anyhow!("Could not find sekrets binary in archive"));
    };

    cli_temp.persist(target_path).map_err(|e| {
        anyhow::anyhow!(
            "Failed to install updated binary to {}: {}",
            target_path.display(),
            e.error
        )
    })?;

    if let Some(gui_temp) = staged_gui {
        gui_temp.persist(&sibling_gui_path).map_err(|e| {
            anyhow::anyhow!(
                "Failed to install updated GUI binary to {}: {}",
                sibling_gui_path.display(),
                e.error
            )
        })?;
    }

    #[cfg(unix)]
    {
        if let Ok(dir) = fs::File::open(target_parent) {
            let _ = dir.sync_all();
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use googletest::prelude::*;
    use tar::{Builder, Header};
    use tempfile::TempDir;

    fn build_tar_gz<F>(populate: F) -> Vec<u8>
    where
        F: FnOnce(&mut Builder<GzEncoder<Vec<u8>>>),
    {
        let encoder = GzEncoder::new(Vec::new(), Compression::default());
        let mut builder = Builder::new(encoder);
        populate(&mut builder);
        let encoder = builder.into_inner().expect("finish tar");
        encoder.finish().expect("finish gzip")
    }

    fn append_file(builder: &mut Builder<GzEncoder<Vec<u8>>>, path: &str, data: &[u8]) {
        let mut header = Header::new_gnu();
        header.set_size(data.len() as u64);
        header.set_mode(0o755);
        header.set_cksum();
        builder
            .append_data(&mut header, path, data)
            .expect("append file");
    }

    #[googletest::test]
    fn test_candidate_asset_names_for_supported_platforms() {
        expect_that!(
            candidate_asset_names_for("linux", "x86_64").unwrap(),
            eq(&["sekrets-linux-x86_64.tar.gz", "sekrets-linux.tar.gz"])
        );
        expect_that!(
            candidate_asset_names_for("linux", "aarch64").unwrap(),
            eq(&["sekrets-linux-aarch64.tar.gz"])
        );
        expect_that!(
            candidate_asset_names_for("macos", "aarch64").unwrap(),
            eq(&["sekrets-macos-aarch64.tar.gz", "sekrets-macos.tar.gz"])
        );
        expect_that!(
            candidate_asset_names_for("macos", "x86_64").unwrap(),
            eq(&["sekrets-macos-x86_64.tar.gz", "sekrets-macos.tar.gz"])
        );
        expect_pred!(candidate_asset_names_for("windows", "x86_64").is_err());
    }

    #[googletest::test]
    fn test_select_asset_prefers_arch_specific_over_generic() {
        let assets = vec![
            Asset {
                name: "sekrets-linux.tar.gz".to_string(),
                browser_download_url: "https://example.com/generic".to_string(),
            },
            Asset {
                name: "sekrets-linux-x86_64.tar.gz".to_string(),
                browser_download_url: "https://example.com/x86_64".to_string(),
            },
        ];
        let candidates = candidate_asset_names_for("linux", "x86_64").unwrap();
        let chosen = select_asset(&assets, candidates).unwrap();
        expect_that!(chosen.name, eq("sekrets-linux-x86_64.tar.gz"));

        let legacy_only = vec![Asset {
            name: "sekrets-linux.tar.gz".to_string(),
            browser_download_url: "https://example.com/generic".to_string(),
        }];
        let chosen_legacy = select_asset(&legacy_only, candidates).unwrap();
        expect_that!(chosen_legacy.name, eq("sekrets-linux.tar.gz"));
    }

    #[googletest::test]
    fn test_compare_versions_semver_never_downgrades() {
        let (_, _, same) = compare_versions("0.3.1", "v0.3.1").unwrap();
        expect_that!(same, eq(VersionComparison::UpToDate));

        let (_, _, newer) = compare_versions("0.3.1", "v0.4.0").unwrap();
        expect_that!(newer, eq(VersionComparison::UpdateAvailable));

        let (_, _, ahead) = compare_versions("0.4.0", "v0.3.1").unwrap();
        expect_that!(ahead, eq(VersionComparison::AheadOfLatest));

        let (_, _, pre) = compare_versions("0.4.0-rc.1", "v0.4.0").unwrap();
        expect_that!(pre, eq(VersionComparison::UpdateAvailable));

        expect_pred!(compare_versions("0.3.1", "not-a-version").is_err());
    }

    #[googletest::test]
    fn test_parse_and_verify_sha256() {
        let data = b"sekrets-binary-payload";
        let digest = Sha256::digest(data);
        let hex: String = digest.iter().map(|b| format!("{:02x}", b)).collect();
        let sums = format!(
            "0000000000000000000000000000000000000000000000000000000000000000  other.tar.gz\n\
             {} *./sekrets-linux-x86_64.tar.gz\n",
            hex.to_uppercase()
        );

        let parsed = parse_sha256sums_for_asset(&sums, "sekrets-linux-x86_64.tar.gz").unwrap();
        expect_that!(parsed, eq(&hex));
        expect_pred!(verify_sha256(data, &parsed).is_ok());
        expect_pred!(verify_sha256(b"tampered", &parsed).is_err());
        expect_pred!(parse_sha256sums_for_asset(&sums, "missing.tar.gz").is_err());
    }

    #[googletest::test]
    fn test_check_install_target_detects_homebrew_and_dpkg_non_writable() {
        let brew_err =
            check_install_target(Path::new("/opt/homebrew/Cellar/sekrets/0.3.1/bin/sekrets"))
                .unwrap_err();
        expect_that!(
            brew_err.to_string(),
            contains_substring("brew upgrade sekrets")
        );

        if !is_path_writable(Path::new("/usr/bin/sekrets")) {
            let dpkg_err = check_install_target(Path::new("/usr/bin/sekrets")).unwrap_err();
            expect_that!(dpkg_err.to_string(), contains_substring("apt / .deb"));
        }

        let temp_dir = TempDir::new().unwrap();
        let writable_bin = temp_dir.path().join("sekrets");
        expect_pred!(check_install_target(&writable_bin).is_ok());
    }

    #[googletest::test]
    fn test_install_update_extracts_safely_and_updates_existing_gui_sibling() {
        let temp_dir = TempDir::new().unwrap();
        let target_cli = temp_dir.path().join("sekrets");
        let target_gui = temp_dir.path().join("sekrets-gui");
        fs::write(&target_cli, b"old-cli").unwrap();
        fs::write(&target_gui, b"old-gui").unwrap();

        let archive = build_tar_gz(|builder| {
            // Symlink and unrelated Makefile should be ignored safely.
            let mut sym = Header::new_gnu();
            sym.set_entry_type(tar::EntryType::Symlink);
            sym.set_size(0);
            sym.set_mode(0o777);
            sym.set_cksum();
            builder
                .append_link(&mut sym, "sekrets-link", "/etc/passwd")
                .unwrap();

            append_file(builder, "Makefile", b"all:\n\techo pwned\n");
            append_file(builder, "dist/sekrets", b"new-cli-binary");
            append_file(builder, "dist/sekrets-gui", b"new-gui-binary");
        });

        install_update(&archive, &target_cli, "sekrets-linux-x86_64.tar.gz").unwrap();

        expect_that!(fs::read(&target_cli).unwrap(), eq(b"new-cli-binary"));
        expect_that!(fs::read(&target_gui).unwrap(), eq(b"new-gui-binary"));
        expect_pred!(!temp_dir.path().join("Makefile").exists());
        expect_pred!(!temp_dir.path().join("sekrets-link").exists());

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let cli_mode = fs::metadata(&target_cli).unwrap().permissions().mode() & 0o777;
            let gui_mode = fs::metadata(&target_gui).unwrap().permissions().mode() & 0o777;
            expect_that!(cli_mode, eq(0o755));
            expect_that!(gui_mode, eq(0o755));
        }
    }

    #[googletest::test]
    fn test_install_update_does_not_create_absent_gui_and_rejects_symlink_only_binary() {
        let temp_dir = TempDir::new().unwrap();
        let target_cli = temp_dir.path().join("sekrets");
        fs::write(&target_cli, b"original-cli").unwrap();

        let archive_with_gui = build_tar_gz(|builder| {
            append_file(builder, "sekrets", b"updated-cli");
            append_file(builder, "sekrets-gui", b"gui-bytes");
        });
        install_update(&archive_with_gui, &target_cli, "sekrets-linux.tar.gz").unwrap();
        expect_that!(fs::read(&target_cli).unwrap(), eq(b"updated-cli"));
        expect_pred!(!temp_dir.path().join("sekrets-gui").exists());

        let symlink_only = build_tar_gz(|builder| {
            let mut sym = Header::new_gnu();
            sym.set_entry_type(tar::EntryType::Symlink);
            sym.set_size(0);
            sym.set_mode(0o777);
            sym.set_cksum();
            builder.append_link(&mut sym, "sekrets", "/bin/sh").unwrap();
        });
        expect_pred!(install_update(&symlink_only, &target_cli, "sekrets-linux.tar.gz").is_err());
        expect_that!(fs::read(&target_cli).unwrap(), eq(b"updated-cli"));
    }
}
