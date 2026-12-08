//! Project page (AWL_132.md): read and switch the Windows display topology
//! (the Win+P modes). Switching happens only on an explicit click (owner,
//! 2026-12-08) on a worker thread that posts one wake. Automated tests use a
//! fake and never call `apply`.
use awl_core::panel_pages::Topology;
use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};
use windows::Win32::{Devices::Display::*, Foundation::*};

static OUTCOME: Mutex<Option<bool>> = Mutex::new(None);
static MAIN: AtomicU32 = AtomicU32::new(0);

fn topology(id: DISPLAYCONFIG_TOPOLOGY_ID) -> Option<Topology> {
    match id {
        DISPLAYCONFIG_TOPOLOGY_INTERNAL => Some(Topology::Internal),
        DISPLAYCONFIG_TOPOLOGY_CLONE => Some(Topology::Clone),
        DISPLAYCONFIG_TOPOLOGY_EXTEND => Some(Topology::Extend),
        DISPLAYCONFIG_TOPOLOGY_EXTERNAL => Some(Topology::External),
        _ => None,
    }
}
pub fn flag(t: Topology) -> SET_DISPLAY_CONFIG_FLAGS {
    match t {
        Topology::Internal => SDC_TOPOLOGY_INTERNAL,
        Topology::Clone => SDC_TOPOLOGY_CLONE,
        Topology::Extend => SDC_TOPOLOGY_EXTEND,
        Topology::External => SDC_TOPOLOGY_EXTERNAL,
    }
}
fn query(
    flags: QUERY_DISPLAY_CONFIG_FLAGS,
    topology: Option<&mut DISPLAYCONFIG_TOPOLOGY_ID>,
) -> Option<Vec<DISPLAYCONFIG_PATH_INFO>> {
    unsafe {
        let (mut np, mut nm) = (0u32, 0u32);
        if GetDisplayConfigBufferSizes(flags, &mut np, &mut nm) != ERROR_SUCCESS {
            return None;
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        let r = QueryDisplayConfig(
            flags,
            &mut np,
            paths.as_mut_ptr(),
            &mut nm,
            modes.as_mut_ptr(),
            topology.map(|t| t as *mut _),
        );
        if r != ERROR_SUCCESS {
            return None;
        }
        paths.truncate(np as usize);
        Some(paths)
    }
}
/// Current mode and the number of connected displays (read only).
pub fn read() -> Option<(Topology, u32)> {
    let mut id = DISPLAYCONFIG_TOPOLOGY_ID(0);
    query(QDC_DATABASE_CURRENT, Some(&mut id))?;
    let t = topology(id)?;
    let all = query(QDC_ALL_PATHS, None)?;
    let mut seen: Vec<(u32, i32, u32)> = all
        .iter()
        .filter(|p| p.targetInfo.targetAvailable.as_bool())
        .map(|p| {
            (
                p.targetInfo.adapterId.LowPart,
                p.targetInfo.adapterId.HighPart,
                p.targetInfo.id,
            )
        })
        .collect();
    seen.sort_unstable();
    seen.dedup();
    Some((t, seen.len() as u32))
}
/// Switch the display mode (explicit click only). The result arrives via `take`.
pub fn apply(t: Topology) {
    MAIN.store(crate::wallpaper::thread_id(), Ordering::Relaxed);
    std::thread::spawn(move || {
        let ok = unsafe { SetDisplayConfig(None, None, SDC_APPLY | flag(t)) } == 0;
        *OUTCOME.lock().unwrap_or_else(|p| p.into_inner()) = Some(ok);
        crate::wallpaper::wake(MAIN.load(Ordering::Relaxed));
    });
}
pub fn take() -> Option<bool> {
    OUTCOME.lock().unwrap_or_else(|p| p.into_inner()).take()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn topology_ids_and_flags_round_trip() {
        for (id, t, f) in [
            (
                DISPLAYCONFIG_TOPOLOGY_INTERNAL,
                Topology::Internal,
                SDC_TOPOLOGY_INTERNAL,
            ),
            (
                DISPLAYCONFIG_TOPOLOGY_CLONE,
                Topology::Clone,
                SDC_TOPOLOGY_CLONE,
            ),
            (
                DISPLAYCONFIG_TOPOLOGY_EXTEND,
                Topology::Extend,
                SDC_TOPOLOGY_EXTEND,
            ),
            (
                DISPLAYCONFIG_TOPOLOGY_EXTERNAL,
                Topology::External,
                SDC_TOPOLOGY_EXTERNAL,
            ),
        ] {
            assert_eq!(topology(id), Some(t));
            assert_eq!(flag(t), f);
        }
        assert_eq!(topology(DISPLAYCONFIG_TOPOLOGY_ID(0)), None);
    }
}
