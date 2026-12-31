//! How short of memory the PC is. Lurt adapts to it on its own: the tighter it gets, the
//! sooner background tabs sleep and the less memory hidden ones keep.

use std::time::Duration;

use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

const GB: u64 = 1 << 30;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum Pressure {
    #[default]
    None,
    Low,
    Critical,
}

/// What Windows has free right now.
pub fn pressure() -> Pressure {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    match unsafe { GlobalMemoryStatusEx(&mut m) } {
        Ok(()) => level(m.ullAvailPhys, m.ullTotalPhys),
        Err(_) => Pressure::None,
    }
}

/// Low under 2 GB free and critical under 1 GB, scaled down on PCs with less than 8 GB.
fn level(free: u64, total: u64) -> Pressure {
    if free < GB.min(total / 8) {
        Pressure::Critical
    } else if free < (2 * GB).min(total / 4) {
        Pressure::Low
    } else {
        Pressure::None
    }
}

impl Pressure {
    /// How long a background tab may idle before it sleeps, given the "Sleep background
    /// tabs" setting in minutes. `None`: never, which stays your choice.
    pub fn sleep_after(self, minutes: u32) -> Option<Duration> {
        let minutes = match self {
            _ if minutes == 0 => return None,
            Self::None => minutes,
            Self::Low => minutes.min(5),
            Self::Critical => 1,
        };
        Some(Duration::from_secs(u64::from(minutes) * 60))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adapts_to_free_memory() {
        let mb = 1 << 20;
        assert_eq!(level(512 * mb, 8 * GB), Pressure::Critical);
        assert_eq!(level(1536 * mb, 8 * GB), Pressure::Low);
        assert_eq!(level(3 * GB, 8 * GB), Pressure::None);
        assert_eq!(level(1536 * mb, 4 * GB), Pressure::None);
        assert_eq!(level(1536 * mb, 32 * GB), Pressure::Low);
    }

    #[test]
    fn sleeps_sooner_when_short() {
        let mins = |m: u64| Some(Duration::from_secs(m * 60));
        assert_eq!(Pressure::None.sleep_after(30), mins(30));
        assert_eq!(Pressure::Low.sleep_after(30), mins(5));
        assert_eq!(Pressure::Critical.sleep_after(30), mins(1));
        assert_eq!(Pressure::Critical.sleep_after(0), None);
    }
}
