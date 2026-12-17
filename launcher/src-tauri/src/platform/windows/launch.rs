use std::process::Command;
pub fn command(path: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    command
}

use crate::{
    config::{Config, GAME_EXE},
    process::Kind,
};
use anyhow::Result;
use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};

/// Image name that recorders such as Medal already map to the game: the
/// name of the larp builds this fork descends from.
pub(crate) const RECORDING_ALIAS: &str = "larp.exe";

/// Embedded by the Medal shim wrapper (`VODKA-MEDAL-SHIM` in its .NET string
/// heap) and far smaller than a real runner build.
const WRAPPER_MARKER: &str = "VODKA-MEDAL-SHIM";
const WRAPPER_LIMIT: u64 = 1024 * 1024;

/// Size and SHA-256 of the `vodka.exe` in each vodka-slim release whose
/// updater left the alias behind. Fixed in v0.7.6-slim.6: from there on the
/// updater removes it (`updater::install`), so this list is complete.
const STALE_ALIASES: [(u64, &str); 4] = [
    // v0.7.6-slim.2, .3, .4 and .5
    (30890496, "4d19a2256277b0e339963f16fc682069da0b946d8403ceaf12619e823d7c4dc4"),
    (30890496, "4ea57feb5a0999fe274a81293526e2fff4778cba158e4fe37d27dc2a3e1e19bd"),
    (30890496, "f71668dd2b08941a0ecb9977aadd268c69fe9452d28477c75537269df5ebe7ba"),
    (30987776, "d4d1a96b641c92d8e116963eb20addfdf9d665e07175fe90864cbd72bb4fca45"),
];

/// Whether `path` is byte for byte one of `releases`.
fn is_release(path: &Path, len: u64, releases: &[(u64, &str)]) -> bool {
    use sha2::{Digest, Sha256};
    if !releases.iter().any(|(size, _)| *size == len) {
        return false;
    }
    let mut hash = Sha256::new();
    let Ok(mut file) = fs::File::open(path) else {
        return false;
    };
    if std::io::copy(&mut file, &mut hash).is_err() {
        return false;
    }
    let hash = format!("{:x}", hash.finalize());
    releases.iter().any(|(size, known)| *size == len && *known == hash)
}

pub(crate) fn is_wrapper_runner(exe: &Path) -> bool {
    let Ok(meta) = fs::metadata(exe) else {
        return false;
    };
    if !meta.is_file() || meta.len() >= WRAPPER_LIMIT {
        return false;
    }
    let Ok(bytes) = fs::read(exe) else {
        return false;
    };
    let marker = WRAPPER_MARKER.as_bytes();
    if bytes.windows(marker.len()).any(|window| window == marker) {
        return true;
    }
    let utf16: Vec<u8> = WRAPPER_MARKER
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    bytes.windows(utf16.len()).any(|window| window == utf16)
}

/// Hard links `larp.exe` to `exe` in the same folder (copies it where a link
/// is not possible) and returns its path, so the game process carries the
/// image name recorders recognize.
///
/// An existing `larp.exe` is reused only when it provably is the alias
/// (same size and modification time as `exe`: a hard link to it, or the
/// copy fallback made from it). One that is byte for byte the `vodka.exe` of
/// an earlier vodka-slim release ([`STALE_ALIASES`]) was left by an update and
/// is replaced. Anything else, such as a real runner from another build placed
/// in this folder, is left untouched and reported as an error, so the caller
/// starts `exe` itself; delete the foreign file by hand to re-enable the alias.
/// Creation never truncates a racing file: the link fails if the name
/// appeared meanwhile, and the copy fallback opens with create-new.
///
/// A runner that is already a wrapper (the Medal shim) must never be linked
/// or copied over `larp.exe`: that target is the real build the wrapper starts,
/// and the wrapper itself starts it as `larp.exe`. Start the wrapper unchanged
/// so its own compatibility steps (CPU marker, GPU preference sync) still run.
pub(crate) fn recording_alias(exe: &Path) -> std::io::Result<PathBuf> {
    recording_alias_over(exe, &STALE_ALIASES)
}

pub(crate) fn recording_alias_over(exe: &Path, stale: &[(u64, &str)]) -> std::io::Result<PathBuf> {
    if exe
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(RECORDING_ALIAS))
    {
        return Ok(exe.to_owned());
    }
    if is_wrapper_runner(exe) {
        return Ok(exe.to_owned());
    }
    let alias = exe.with_file_name(RECORDING_ALIAS);
    let source = fs::metadata(exe)?;
    if let Ok(current) = fs::metadata(&alias) {
        if current.is_file()
            && current.len() == source.len()
            && source.modified().is_ok()
            && current.modified().ok() == source.modified().ok()
        {
            mirror_gpu_preference(exe, &alias);
            return Ok(alias);
        }
        if !current.is_file() || !is_release(&alias, current.len(), stale) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "larp.exe already exists and is not the recording alias for this vodka.exe",
            ));
        }
        fs::remove_file(&alias)?;
    }
    if fs::hard_link(exe, &alias).is_err() {
        let mut dest = fs::OpenOptions::new().write(true).create_new(true).open(&alias)?;
        let mut src = fs::File::open(exe)?;
        std::io::copy(&mut src, &mut dest)?;
    }
    mirror_gpu_preference(exe, &alias);
    Ok(alias)
}

/// The per-app GPU preference is keyed by image path, so where `source`
/// itself is set to High performance the alias needs the same setting on
/// multi-GPU PCs. Best effort, like the Medal shim's sync.
fn mirror_gpu_preference(source: &Path, alias: &Path) {
    let high = super::checks::gpu_pref_value(source)
        .map(|value| value.split(';').find_map(super::checks::gpu_preference) == Some("2"))
        .unwrap_or(false);
    if high {
        let _ = super::checks::set_gpu_pref_high(alias);
    }
}

pub(crate) struct LaunchContext;
impl LaunchContext {
    pub(crate) fn new(_: &mut Config, _: Kind) -> Result<Self> {
        Ok(Self)
    }
    pub(crate) fn child(&self, c: &Config, root: &Path, kind: Kind) -> Command {
        let exe = if kind == Kind::Play && c.launch.recording_alias {
            recording_alias(&c.paths.larp_exe).unwrap_or_else(|_| c.paths.larp_exe.clone())
        } else {
            c.paths.larp_exe.clone()
        };
        let mut cmd = command(&exe);
        cmd.current_dir(root);
        for (key, _) in std::env::vars_os() {
            if crate::process::is_managed_larp_env(&key.to_string_lossy().to_ascii_uppercase()) {
                cmd.env_remove(key);
            }
        }
        cmd
    }
    pub(crate) fn inherited(&self, _: &str) -> Option<&OsStr> {
        None
    }
    pub(crate) fn play(&self, cmd: &mut Command, c: &Config) {
        cmd.arg("run")
            .arg(c.paths.game_dir.join(GAME_EXE))
            .arg("--execute");
    }
    pub(crate) fn preflight(&self, _: &Command, _: bool) -> Result<String> {
        Ok(String::new())
    }
}
pub(crate) fn prepare(cmd: &mut Command, c: &Config, translate: bool) {
    cmd.arg(if translate {
        "translate"
    } else {
        "prepare-shaders"
    })
    .arg(&c.paths.game_dir);
}
pub(crate) fn validate_runtime(_: &Path) -> Result<()> {
    Ok(())
}

pub(crate) struct RunningChild {
    pub(crate) child: std::process::Child,
}
impl RunningChild {
    pub(crate) fn spawn(
        cmd: Command,
        installation: &mut crate::instance::Installation,
    ) -> Result<Self> {
        use anyhow::Context;
        Ok(Self {
            child: installation.spawn(cmd).context("Starting vodka.exe")?,
        })
    }
    pub(crate) fn poll(&mut self, cancel: bool) -> Result<Option<std::process::ExitStatus>> {
        if cancel && self.child.try_wait()?.is_none() {
            self.child.kill()?;
        }
        Ok(self.child.try_wait()?)
    }
}

impl LaunchContext {
    pub(crate) fn settings_changes(
        &self,
        _: &Config,
        changes: crate::settings::Values,
    ) -> crate::settings::Values {
        changes
    }
    pub(crate) fn warp(&self) -> Option<std::ffi::OsString> {
        std::env::var_os("LARP_WARP")
    }
    pub(crate) fn mouse_override(&self) -> Option<std::ffi::OsString> {
        std::env::var_os("LARP_MOUSE_RAW_THREAD")
    }
}
