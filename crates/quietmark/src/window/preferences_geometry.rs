//! Preferences-only geometry, in logical pixels for storage and physical pixels
//! for centering across mixed-DPI monitors. Reader windows never use this file.
use serde::{Deserialize, Serialize};
use std::cell::Cell;

pub(super) const MIN_WIDTH: u32 = 600;
pub(super) const MIN_HEIGHT: u32 = 480;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct PreferencesSize {
    pub width: u32,
    pub height: u32,
}

impl Default for PreferencesSize {
    fn default() -> Self {
        Self {
            width: 1140,
            height: 720,
        }
    }
}

impl PreferencesSize {
    pub fn valid(self) -> bool {
        (200..=16384).contains(&self.width) && (150..=16384).contains(&self.height)
    }

    /// Input is the monitor's available work area, excluding the taskbar.
    /// Reserve space for native window chrome, without changing the saved size.
    pub fn fitted(self, display_width: u32, display_height: u32) -> Self {
        let preferred = if self.valid() { self } else { Self::default() };
        Self {
            width: preferred.width.min(display_width.saturating_sub(32).max(1)),
            height: preferred
                .height
                .min(display_height.saturating_sub(48).max(1)),
        }
    }
}

pub(super) fn centered_axis(origin: i32, display: u32, outer: u32) -> i32 {
    origin.saturating_add((display.saturating_sub(outer) / 2) as i32)
}

/// A failed atomic write does not consume a pending user resize. The caller
/// can retry on its next tick or when the window closes.
pub(super) fn flush_pending(
    pending: &Cell<Option<PreferencesSize>>,
    save: impl FnOnce(PreferencesSize) -> bool,
) -> bool {
    match pending.get() {
        Some(size) if save(size) => {
            pending.set(None);
            true
        }
        Some(_) => false,
        None => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_roundtrip() {
        let default: PreferencesSize = serde_json::from_str("{}").unwrap();
        assert_eq!(
            default,
            PreferencesSize {
                width: 1140,
                height: 720
            }
        );
        let saved = PreferencesSize {
            width: 1120,
            height: 780,
        };
        assert_eq!(
            serde_json::from_str::<PreferencesSize>(&serde_json::to_string(&saved).unwrap())
                .unwrap(),
            saved
        );
    }

    #[test]
    fn center_uses_outer_size_and_negative_monitor_origin() {
        assert_eq!(centered_axis(0, 1920, 900), 510);
        assert_eq!(centered_axis(-1920, 1920, 900), -1410);
        assert_eq!(centered_axis(0, 1080, 640), 220);
        assert_eq!(centered_axis(-1000, 800, 900), -1000);
    }

    #[test]
    fn remembered_size_is_fitted_without_mutating_it() {
        let desired = PreferencesSize {
            width: 1200,
            height: 850,
        };
        assert_eq!(desired.fitted(1920, 1080), desired);
        assert_eq!(
            desired.fitted(800, 600),
            PreferencesSize {
                width: 768,
                height: 552
            }
        );
        assert_eq!(desired.width, 1200);
        assert_eq!(
            PreferencesSize {
                width: 0,
                height: 0
            }
            .fitted(1920, 1080),
            PreferencesSize::default()
        );
    }

    #[test]
    fn failed_save_retains_the_latest_resize_and_retries() {
        let size = PreferencesSize {
            width: 1100,
            height: 760,
        };
        let pending = Cell::new(Some(size));
        assert!(!flush_pending(&pending, |_| false));
        assert_eq!(pending.get(), Some(size));
        assert!(flush_pending(&pending, |value| value == size));
        assert_eq!(pending.get(), None);
        assert!(flush_pending(&pending, |_| panic!("nothing to save")));
    }

    #[test]
    fn work_area_center_respects_taskbar_negative_origin_and_scaled_dimensions() {
        // Physical area after a left taskbar and a top reserved region.
        for scale in [1.25_f64, 1.5, 2.0] {
            let width = (880.0 * scale).round() as u32;
            let height = (640.0 * scale).round() as u32;
            assert_eq!(
                centered_axis(-2400, 2304, width),
                -2400 + ((2304 - width) / 2) as i32
            );
            assert_eq!(
                centered_axis(64, 1500, height),
                64 + ((1500 - height) / 2) as i32
            );
        }
        assert!(PreferencesSize {
            width: 500,
            height: 350
        }
        .valid());
        assert!(!PreferencesSize {
            width: 0,
            height: 0
        }
        .valid());
    }
}
