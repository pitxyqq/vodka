//! The game's yellow tint (`larp_game::hooks::ColourTint`), held off at its source.
//!
//! Each frame the game fills an array of floats, its timecycle variables, from the
//! weather, then applies its modifiers on top. Two of them warm the whole picture:
//! `color_temperature_target` and `color_temperature_tint`. The hook calls [`apply`]
//! right after the modifiers, which writes the neutral 0 over both. The game starts
//! again from the weather's values in the next frame, so switching back needs no undo.
//!
//! The place and the two variables are from VISE by letilav0 (MIT,
//! github.com/letilav0/VISE, `core/src/timecycle_vars.cpp`) and No Filter by
//! keiranross (GPL-3.0, github.com/keiranross/nofilter).

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use larp_game::hooks::ColourTint;

/// The option is off: the tint is to be held at 0.
static REMOVE: AtomicBool = AtomicBool::new(false);
static HOOKED: AtomicBool = AtomicBool::new(false);
/// The name table held something else than the variables looked for.
static UNKNOWN: AtomicBool = AtomicBool::new(false);
static LOGGED: AtomicBool = AtomicBool::new(false);
/// Addresses of the two variables; 0 until the game's table has named them.
static VARIABLES: [AtomicUsize; 2] = [const { AtomicUsize::new(0) }; 2];

/// More names than this is no name table (the game has 1,407).
const MOST_NAMES: u16 = 8192;

/// `None` and 1 keep the game's tint, 0 takes it away.
pub fn set(value: Option<f64>) {
    REMOVE.store(value == Some(0.0), Ordering::Relaxed);
}

pub fn removed() -> bool {
    REMOVE.load(Ordering::Relaxed)
}

pub fn mark_hooked(hooked: bool) {
    HOOKED.store(hooked, Ordering::Relaxed);
}

/// What the F10 row says when the option can do nothing.
pub fn status() -> String {
    if !HOOKED.load(Ordering::Relaxed) || UNKNOWN.load(Ordering::Relaxed) {
        "The yellow tint can't be changed in this game build.".to_owned()
    } else {
        String::new()
    }
}

/// The places in the frame's array of the variables with these name hashes,
/// when `names` has them all and they lie under `names.len()`.
fn places(names: &[[u32; 2]], wanted: [u32; 2]) -> Option<[usize; 2]> {
    let find = |hash| {
        let index = names.iter().find(|n| n[0] == hash)?[1] as usize;
        (index < names.len()).then_some(index)
    };
    Some([find(wanted[0])?, find(wanted[1])?])
}

/// Holds both variables at 0 while the option is off. Call it after the
/// game's timecycle update, on the thread that ran it.
///
/// # Safety
/// `base` is the mapped image `at` describes, and its timecycle update has
/// run at least once.
pub unsafe fn apply(base: usize, at: &ColourTint) {
    if !removed() || UNKNOWN.load(Ordering::Relaxed) {
        return;
    }
    if VARIABLES[1].load(Ordering::Acquire) == 0 {
        // SAFETY: by contract these are the game's table and its count, which
        // it fills before the update first runs.
        let found = unsafe {
            let names = *((base + at.names) as *const *const [u32; 2]);
            let count = *((base + at.name_count) as *const u16);
            if names.is_null() || count == 0 {
                return; // not registered yet
            }
            if count > MOST_NAMES {
                None
            } else {
                places(std::slice::from_raw_parts(names, usize::from(count)), at.variables)
            }
        };
        let Some(found) = found else {
            UNKNOWN.store(true, Ordering::Relaxed);
            tracing::warn!("yellow tint: the game does not name its colour temperature here; left as it is");
            return;
        };
        for (slot, index) in VARIABLES.iter().zip(found) {
            slot.store(base + at.frame + index * 4, Ordering::Release);
        }
    }
    let was = VARIABLES.each_ref().map(|slot| {
        let address = slot.load(Ordering::Acquire);
        // SAFETY: an aligned float of the game's array, which readers on other
        // threads load a word at a time.
        unsafe { AtomicU32::from_ptr(address as *mut u32) }.swap(0, Ordering::Relaxed)
    });
    if was != [0, 0] && !LOGGED.swap(true, Ordering::Relaxed) {
        let [target, tint] = was.map(f32::from_bits);
        tracing::info!(target_was = target, tint_was = tint, "yellow tint: the game's colour temperature is held at 0");
    }
}

/// Held by each test that changes the shared switch.
#[cfg(test)]
pub(crate) static SWITCH_IN_USE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variables_are_found_by_name_and_only_inside_the_table() {
        let names = [[7, 1], [9, 0], [5, 2]];
        assert_eq!(places(&names, [9, 5]), Some([0, 2]));
        assert_eq!(places(&names, [9, 4]), None);
        assert_eq!(places(&[[9, 3], [5, 0], [1, 1]], [9, 5]), None);
        assert_eq!(places(&[], [9, 5]), None);
    }

    #[test]
    fn off_holds_both_variables_at_zero_and_on_leaves_them() {
        let _alone = SWITCH_IN_USE.lock().unwrap_or_else(|e| e.into_inner());
        #[repr(C)]
        struct Image {
            names: *const [u32; 2],
            count: u16,
            frame: [f32; 3],
        }
        let names = [[1u32, 0u32], [2, 1], [3, 2]];
        let mut image = Image { names: names.as_ptr(), count: 3, frame: [0.5, 0.25, 0.75] };
        let at = ColourTint {
            update: larp_game::hooks::Function { rva: 0, entry: &[], rip_relative: &[] },
            names: std::mem::offset_of!(Image, names),
            name_count: std::mem::offset_of!(Image, count),
            frame: std::mem::offset_of!(Image, frame),
            variables: [1, 3],
        };
        let base = &raw mut image as usize;
        // SAFETY: the image above, laid out as `at` says.
        unsafe {
            set(None);
            apply(base, &at);
            assert_eq!((&raw const image.frame).read_volatile(), [0.5, 0.25, 0.75]);
            set(Some(0.0));
            apply(base, &at);
            assert_eq!((&raw const image.frame).read_volatile(), [0.0, 0.25, 0.0]);
        }
        set(Some(1.0));
        assert!(!removed());
    }
}
