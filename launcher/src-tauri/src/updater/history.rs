//! Release selection is repeated at install time. The UI supplies a tag, never URLs.
use super::*;
use serde::de::DeserializeOwned;

// v0.4.15 introduced the shared launcher/core build stamp.
const FIRST_PAIRED_BUILD: &str = "0.4.15";

fn stable(tag: &str) -> Option<SemVer> {
    let version = parse_semver(tag)?;
    let core = format!("v{}.{}.{}", version.major, version.minor, version.patch);
    (tag == core || slim_number(&version.pre).is_some_and(|n| tag == format!("{core}-slim.{n}"))).then_some(version)
}

/// vodka-slim releases are `vX.Y.Z-slim.N`: upstream's version and this
/// fork's own count. Other pre-releases (`-beta.1`, `-rc.2`) are not offered.
fn slim_number(pre: &str) -> Option<u32> {
    pre.strip_prefix("slim.")?.parse().ok()
}

fn rollback_version(tag: &str) -> Result<SemVer> {
    let version = stable(tag).context("Choose a stable release tag such as v0.6.2")?;
    ensure!(
        version >= parse_semver(FIRST_PAIRED_BUILD).unwrap()
            && version < parse_semver(CURRENT_VERSION).context("Invalid launcher version")?,
        "Choose an older VODKA release from v{FIRST_PAIRED_BUILD} onward"
    );
    Ok(version)
}

pub(super) fn response_text(response: reqwest::blocking::Response, limit: u64) -> Result<String> {
    ensure!(
        allowed_update_url(response.url().as_str()),
        "Unexpected release host"
    );
    let mut text = String::new();
    response.take(limit + 1).read_to_string(&mut text)?;
    ensure!(
        text.len() as u64 <= limit,
        "Release response exceeds size limit"
    );
    Ok(text)
}

fn fetch<T: DeserializeOwned>(source: Source, suffix: &str) -> Result<T> {
    let client = http_client(Duration::from_secs(20))?;
    let mut request = client.get(format!("{}{suffix}", source.api()));
    if source != Source::Mirror {
        request = request
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
    } else {
        request = request.header("Accept", "application/json");
    }
    let name = source.name();
    let response = request
        .send()
        .with_context(|| format!("Checking {name} for releases"))?;
    ensure!(
        response.status().is_success(),
        "{name} returned HTTP {}",
        response.status()
    );
    serde_json::from_str(&response_text(response, 8 * 1024 * 1024)?)
        .with_context(|| format!("Parsing {name} release metadata"))
}

fn info(source: Source, release: GitHubRelease, requested: Option<&str>) -> Result<UpdateInfo> {
    ensure!(!release.prerelease, "Expected a stable release");
    any_info(source, release, requested)
}

/// [`info`] for a full release or a test build (a GitHub pre-release).
fn any_info(source: Source, release: GitHubRelease, requested: Option<&str>) -> Result<UpdateInfo> {
    let tag = release.tag_name.as_str();
    ensure!(
        !release.draft && stable(tag).is_some_and(|v| source != Source::Main || v.pre.is_empty()),
        "Expected a stable release"
    );
    if let Some(expected) = requested {
        ensure!(
            tag == expected,
            "Requested {expected}, but {} returned {tag}",
            source.name()
        );
    }
    let page = source.page();
    let release_url = format!("{page}/tag/{tag}");
    ensure!(release.html_url == release_url, "Unexpected release page");
    let asset = |name: &str| -> Result<&GitHubAsset> {
        let mut matches = release
            .assets
            .iter()
            .filter(|a| a.name.eq_ignore_ascii_case(name));
        let file = matches
            .next()
            .with_context(|| format!("{tag} is missing {name}"))?;
        ensure!(
            matches.next().is_none() && file.name == name,
            "Ambiguous release asset {name}"
        );
        ensure!(
            file.browser_download_url == format!("{page}/download/{tag}/{name}"),
            "Unexpected {name} URL for {tag}"
        );
        Ok(file)
    };
    let zip = asset(ASSET_NAME)?;
    let sums = asset(CHECKSUMS_NAME)?;
    ensure!(
        (1..=MAX_RELEASE_ZIP).contains(&zip.size) && (1..=65536).contains(&sums.size),
        "Invalid release asset size"
    );
    let latest_version = tag[1..].to_owned();
    Ok(UpdateInfo {
        current_version: CURRENT_VERSION.to_owned(),
        update_available: is_newer(CURRENT_VERSION, &latest_version),
        latest_version,
        release_name: release
            .name
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| tag.to_owned()),
        release_url,
        notes: release.body.unwrap_or_default(),
        asset_url: Some(zip.browser_download_url.clone()),
        asset_size: Some(zip.size),
        checksums_url: Some(sums.browser_download_url.clone()),
        source: source.name().to_owned(),
        main: source == Source::Main,
        other: None,
    })
}

pub(super) fn release(source: Source, tag: &str) -> Result<UpdateInfo> {
    ensure!(stable(tag).is_some(), "Invalid release tag");
    info(source, fetch(source, &format!("/tags/{tag}"))?, Some(tag))
}

/// The release to offer as an update.
pub(super) fn newest(source: Source) -> Result<UpdateInfo> {
    pick(source, fetch(source, list_suffix(source))?, CURRENT_VERSION)
        .context("No release with a download was found")
}

/// Main VODKA's newest full release, next to the `installed` one of theirs or,
/// without one, to the upstream version this fork's release is based on.
pub(super) fn newest_main(installed: Option<&str>) -> Result<UpdateInfo> {
    pick_main(fetch(Source::Main, list_suffix(Source::Main))?, installed)
        .context("No release with a download was found")
}

fn pick_main(releases: Vec<GitHubRelease>, installed: Option<&str>) -> Option<UpdateInfo> {
    let mut newest = releases
        .into_iter()
        .filter_map(|r| info(Source::Main, r, None).ok())
        .max_by_key(|i| parse_semver(&i.latest_version))?;
    let based_on = CURRENT_VERSION.split('-').next().unwrap_or_default();
    newest.update_available = is_newer(installed.unwrap_or(based_on), &newest.latest_version);
    if let Some(version) = installed {
        newest.current_version = version.to_owned();
    }
    Some(newest)
}

/// The newest full release. An installed version newer than that is a test
/// build: it is offered newer test builds too, until a full release catches up.
/// Releases without the ZIP and its checksum are passed over.
fn pick(source: Source, releases: Vec<GitHubRelease>, current: &str) -> Option<UpdateInfo> {
    let (tests, full): (Vec<_>, Vec<_>) = releases.into_iter().partition(|r| r.prerelease);
    let best = |releases: Vec<GitHubRelease>| {
        releases
            .into_iter()
            .filter_map(|r| any_info(source, r, None).ok())
            .max_by_key(|i| parse_semver(&i.latest_version))
    };
    let full = best(full);
    if full.as_ref().is_some_and(|i| !is_newer(&i.latest_version, current)) {
        return full;
    }
    best(tests).into_iter().chain(full).max_by_key(|i| parse_semver(&i.latest_version))
}

pub(super) fn rollback(tag: &str) -> Result<UpdateInfo> {
    rollback_version(tag)?;
    release(Source::GitHub, tag).or_else(|github| {
        if !USE_MIRROR {
            return Err(github).with_context(|| format!("Could not verify {tag}"));
        }
        release(Source::Mirror, tag).map_err(|mirror| {
            anyhow!("Could not verify {tag}. GitHub: {github:#}. Mirror: {mirror:#}")
        })
    })
}

fn eligible(source: Source, releases: Vec<GitHubRelease>) -> Vec<UpdateInfo> {
    let mut versions = std::collections::BTreeMap::new();
    for release in releases {
        if let Ok(version) = rollback_version(&release.tag_name)
            && let Ok(info) = info(source, release, None)
        {
            versions.entry(version).or_insert(info);
        }
    }
    versions.into_values().rev().collect()
}

fn list_suffix(source: Source) -> &'static str {
    match source {
        Source::GitHub | Source::Main => "?per_page=100",
        Source::Mirror => "?limit=100",
    }
}

fn list(source: Source) -> Result<Vec<UpdateInfo>> {
    Ok(eligible(source, fetch(source, list_suffix(source))?))
}

pub fn previous_releases() -> Result<Vec<UpdateInfo>> {
    list(Source::GitHub).or_else(|github| {
        if !USE_MIRROR {
            return Err(github).context("Could not list releases");
        }
        list(Source::Mirror).map_err(|mirror| {
            anyhow!("Could not list releases. GitHub: {github:#}. Mirror: {mirror:#}")
        })
    })
}

// The checksum authenticates the ZIP against the release metadata. Check the
// actual payload as well to catch mislabelled or mixed release artifacts.
pub(super) fn build_stamp(exe: &[u8]) -> Result<&[u8]> {
    ensure!(exe.starts_with(b"MZ"), "Not a VODKA executable");
    let mut stamp = None;
    for (offset, _) in exe.iter().enumerate().filter(|(_, b)| **b == b'V') {
        let Some(id) = exe[offset..]
            .strip_prefix(b"VODKA-BUILD-ID:")
            .and_then(|tail| tail.get(..28))
        else {
            continue;
        };
        if id[..12].iter().all(u8::is_ascii_hexdigit)
            && id[12] == b'-'
            && id[13..27].iter().all(u8::is_ascii_digit)
            && id[27] == b';'
        {
            ensure!(
                stamp.is_none_or(|prev| prev == id),
                "Conflicting VODKA build IDs"
            );
            stamp = Some(id);
        }
    }
    stamp.context("Missing VODKA build ID")
}

// A suffix alone does not prove this is a self-update artifact. The runner
// also carries a build ID, so require the launcher's config filename as well.
pub(super) fn launcher_backup(bytes: &[u8]) -> bool {
    const CONFIG: &[u8] = b"launcher-config.json";
    build_stamp(bytes).is_ok() && bytes.windows(CONFIG.len()).any(|word| word == CONFIG)
}

pub(super) fn verify_pair(tag: &str, core: &[u8], launcher: &[u8]) -> Result<()> {
    verify_version(&rollback_version(tag)?, core, launcher).with_context(|| format!("Checking {tag}"))
}

/// The launcher and the runner are one build, of this version.
pub(super) fn verify_version(version: &SemVer, core: &[u8], launcher: &[u8]) -> Result<()> {
    ensure!(
        build_stamp(core)? == build_stamp(launcher)?,
        "Launcher and runner builds do not match"
    );
    // Tauri writes both file and product versions in VS_FIXEDFILEINFO.
    // Include its resource key and padding to avoid matching a stray DWORD.
    let ms =
        u32::from(u16::try_from(version.major)?) << 16 | u32::from(u16::try_from(version.minor)?);
    let ls = u32::from(u16::try_from(version.patch)?) << 16;
    let fixed: Vec<u8> = [0xfeef04bd, 0x10000, ms, ls, ms, ls]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    let key = b"V\0S\0_\0V\0E\0R\0S\0I\0O\0N\0_\0I\0N\0F\0O\0\0\0\0\0";
    ensure!(
        launcher.iter().enumerate().any(|(i, byte)| *byte == 0xbd
            && launcher[..i].ends_with(key)
            && launcher[i..].starts_with(&fixed)),
        "Downloaded launcher does not report version {}.{}.{}",
        version.major,
        version.minor,
        version.patch
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(source: Source, tag: &str) -> GitHubRelease {
        GitHubRelease {
            tag_name: tag.into(),
            name: None,
            body: None,
            html_url: format!("{}/tag/{tag}", source.page()),
            draft: false,
            prerelease: false,
            assets: [ASSET_NAME, CHECKSUMS_NAME]
                .map(|name| GitHubAsset {
                    name: name.into(),
                    size: 42,
                    browser_download_url: format!("{}/download/{tag}/{name}", source.page()),
                })
                .into(),
        }
    }

    #[test]
    fn accepts_only_canonical_paired_older_versions() {
        for tag in [
            "0.5.0",
            "v0.5",
            "v00.5.0",
            "V0.5.0",
            "v0.5.0 ",
            "v0.5.0/../",
            "v0.5.0+local",
            "v0.5.1-beta",
            "v0.4.14",
            "v999.0.0",
            &format!("v{CURRENT_VERSION}"),
        ] {
            assert!(rollback_version(tag).is_err(), "{tag}");
        }
        assert!(rollback_version("v0.4.15").is_ok());
    }

    #[test]
    fn slim_releases_are_stable_and_ordered_between_upstream_versions() {
        for tag in ["v0.5.0-slim.1", "v0.5.0-slim.12"] {
            assert!(stable(tag).is_some(), "{tag}");
            assert!(info(Source::GitHub, fixture(Source::GitHub, tag), Some(tag)).is_ok(), "{tag}");
        }
        for tag in ["v0.5.0-slim", "v0.5.0-slim.", "v0.5.0-slim.01", "v0.5.0-slim.1.2", "v0.5.0-slim.x", "v0.5.0-rc.1"] {
            assert!(stable(tag).is_none(), "{tag}");
        }
        assert!(is_newer("0.7.6-slim.2", "0.7.6-slim.10"));
        assert!(is_newer("0.7.6-slim.9", "0.7.7-slim.1"));
        assert!(!is_newer("0.7.6-slim.2", "0.7.6-slim.2"));
    }

    #[test]
    fn test_builds_are_offered_only_to_someone_already_on_one() {
        let source = Source::GitHub;
        let releases = || {
            let mut list: Vec<_> = ["v0.7.6-slim.4", "v0.7.6-slim.3", "v0.7.6-slim.2", "v0.7.6-slim.1"]
                .map(|tag| fixture(source, tag))
                .into();
            list[0].prerelease = true;
            list[1].prerelease = true;
            list
        };
        let offered = |releases, current| pick(source, releases, current).map(|i| i.latest_version);
        // On a full release, or one older than the newest: full releases only.
        assert_eq!(offered(releases(), "0.7.6-slim.1").as_deref(), Some("0.7.6-slim.2"));
        assert_eq!(offered(releases(), "0.7.6-slim.2").as_deref(), Some("0.7.6-slim.2"));
        // On a test build: the newest of both, then the full release that follows it.
        assert_eq!(offered(releases(), "0.7.6-slim.3").as_deref(), Some("0.7.6-slim.4"));
        assert_eq!(offered(releases(), "0.7.6-slim.4").as_deref(), Some("0.7.6-slim.4"));
        let mut caught_up = releases();
        caught_up.push(fixture(source, "v0.7.6-slim.5"));
        assert_eq!(offered(caught_up, "0.7.6-slim.4").as_deref(), Some("0.7.6-slim.5"));
        // slim.1 and slim.2 without a ZIP, as slim.1 was published: no error for a tester.
        let mut no_zip = releases();
        no_zip[2].assets.remove(0);
        no_zip[3].assets.remove(0);
        assert_eq!(offered(no_zip, "0.7.6-slim.3").as_deref(), Some("0.7.6-slim.4"));
        let mut draft = releases();
        draft[0].draft = true;
        assert_eq!(offered(draft, "0.7.6-slim.3").as_deref(), Some("0.7.6-slim.3"));
        assert_eq!(offered(Vec::new(), "0.7.6-slim.3"), None);
        // Going back to an older version still lists full releases only.
        assert!(info(source, releases().remove(0), None).is_err());
    }

    #[test]
    fn main_vodka_comes_from_upstream_and_only_as_a_full_release() {
        let source = Source::Main;
        assert_eq!(source.api(), format!("https://api.github.com/repos/{MAIN_REPO}/releases"));
        let list = || -> Vec<_> {
            let mut list: Vec<_> = ["v0.7.6", "v0.7.10", "v0.7.9", "v0.8.0"].map(|tag| fixture(source, tag)).into();
            list[3].prerelease = true;
            list
        };
        // Not on it yet: news only once it is past the version this fork is based on.
        let based_on = format!("v{}", CURRENT_VERSION.split('-').next().unwrap());
        for (tag, news) in [("v0.5.0", false), (based_on.as_str(), false), ("v999.0.0", true)] {
            let first = pick_main(vec![fixture(source, tag)], None).unwrap();
            assert_eq!((first.update_available, first.main), (news, true), "{tag}");
            assert_eq!(first.current_version, CURRENT_VERSION);
        }
        // On it: compared with their installed version, not with this launcher.
        let update = pick_main(list(), Some("0.7.6")).unwrap();
        assert!(update.update_available);
        assert_eq!((update.current_version.as_str(), update.latest_version.as_str()), ("0.7.6", "0.7.10"));
        assert!(!pick_main(list(), Some("0.7.10")).unwrap().update_available);
        assert!(pick_main(Vec::new(), None).is_none());
        // The other build comes along with the installed one's check, or not at all.
        let own = || info(Source::GitHub, fixture(Source::GitHub, "v0.7.6-slim.1"), None).unwrap();
        let both = with_other(own(), pick_main(list(), None));
        assert!(!both.main && both.other.is_some_and(|o| o.main && o.latest_version == "0.7.10"));
        assert!(with_other(own(), None).other.is_none());
        // Neither repository's releases pass as the other's.
        assert!(pick_main(vec![fixture(source, "v0.7.6-slim.1")], None).is_none());
        assert!(pick_main(vec![fixture(Source::GitHub, "v0.7.6")], None).is_none());
        assert!(pick(Source::GitHub, list(), "0.7.6").is_none());
    }

    #[test]
    fn updates_only_ever_come_from_this_fork() {
        assert!(!USE_MIRROR);
        assert_eq!(Source::GitHub.api(), format!("https://api.github.com/repos/{REPO}/releases"));
        assert_eq!(Source::GitHub.page(), "https://github.com/pitxyqq/vodka-slim/releases");
        // An upstream release under the same tag is refused.
        let mut upstream = fixture(Source::GitHub, "v0.5.0");
        upstream.html_url = "https://github.com/skuza-oss/vodka/releases/tag/v0.5.0".into();
        assert!(info(Source::GitHub, upstream, None).is_err());
    }

    #[test]
    fn history_excludes_incomplete_drafts_and_duplicates_and_sorts_numerically() {
        let source = Source::GitHub;
        let mut input: Vec<_> = [
            "v0.4.15", "v0.5.0", "v0.4.15", "v0.4.10", "v0.5.1", "v0.5.2", "v0.5.3", "v0.5.4",
        ]
        .map(|tag| fixture(source, tag))
        .into();
        input[4].draft = true;
        input[5].prerelease = true;
        input[6].assets.pop();
        input[7].assets.remove(0);
        assert_eq!(
            eligible(source, input)
                .into_iter()
                .map(|i| i.latest_version)
                .collect::<Vec<_>>(),
            ["0.5.0", "0.4.15"]
        );
    }

    #[test]
    fn mirror_must_match_requested_tag_and_all_urls() {
        let mirror = Source::Mirror;
        let tag = "v0.5.0";
        assert!(info(mirror, fixture(mirror, tag), Some(tag)).is_ok());
        assert!(info(mirror, fixture(mirror, tag), Some("v0.5.1")).is_err());
        let mut bad = fixture(mirror, tag);
        bad.assets[1].browser_download_url = fixture(Source::GitHub, tag)
            .assets
            .remove(1)
            .browser_download_url;
        assert!(info(mirror, bad, Some(tag)).is_err());
        let mut dup = fixture(mirror, tag);
        dup.assets.push(fixture(mirror, tag).assets.remove(0));
        assert!(info(mirror, dup, Some(tag)).is_err());
    }

    #[test]
    fn launcher_must_match_tag_and_core_stamp() {
        let core = b"MZ...VODKA-BUILD-ID:123456789abc-20261212000000;";
        let mut exe = core.to_vec();
        for c in "VS_VERSION_INFO\0\0".encode_utf16() {
            exe.extend(c.to_le_bytes());
        }
        for word in [0xfeef04bdu32, 0x10000, 5, 0, 5, 0] {
            exe.extend(word.to_le_bytes());
        }
        verify_pair("v0.5.0", core, &exe).unwrap();
        assert!(verify_pair("v0.5.1", core, &exe).is_err());
        exe[20] = b'f';
        assert!(verify_pair("v0.5.0", core, &exe).is_err());
        assert!(build_stamp(b"MZ...VODKA-BUILD-ID:dev;").is_err());
    }

    #[test]
    fn missing_or_null_title_and_notes_use_the_release_tag() {
        for nullable in [false, true] {
            let mut json = serde_json::json!({
                "tag_name":"v0.5.0", "draft":false, "prerelease":false,
                "html_url":"https://github.com/pitxyqq/vodka-slim/releases/tag/v0.5.0"
            });
            if nullable {
                json["name"] = serde_json::Value::Null;
                json["body"] = serde_json::Value::Null;
            }
            let mut release: GitHubRelease = serde_json::from_value(json).unwrap();
            release.assets = fixture(Source::GitHub, "v0.5.0").assets;
            let result = info(Source::GitHub, release, None).unwrap();
            assert_eq!(result.release_name, "v0.5.0");
            assert_eq!(result.notes, "");
        }
    }

    #[test]
    #[ignore = "Live read-only request to both release hosts"]
    fn official_history_and_mirror_tags_are_usable() {
        let both = check(Path::new("")).unwrap();
        let other = both.other.unwrap();
        println!("check: v{}, other v{} (newer: {})", both.latest_version, other.latest_version, other.update_available);
        let main = newest_main(None).unwrap();
        println!("main VODKA: v{} from {}", main.latest_version, main.asset_url.unwrap());
        for source in [Source::GitHub] {
            let offered = newest(source).unwrap();
            println!("{source:?}: v{} would be offered {}", CURRENT_VERSION, offered.latest_version);
            let history = list(source).unwrap();
            let first = history.first().expect("no eligible versions");
            let tag = format!("v{}", first.latest_version);
            let exact = release(source, &tag).unwrap();
            assert_eq!(first.asset_url, exact.asset_url);
            assert_eq!(first.checksums_url, exact.checksums_url);
            assert_eq!(first.asset_size, exact.asset_size);
            println!("{source:?}: {} releases through {tag}", history.len());
        }
    }
}
