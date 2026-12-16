//! Process high-water marks, sampled once after the timed replay.

#[cfg(unix)]
pub(crate) fn peak_rss_kib() -> Option<u64> {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // SAFETY: getrusage initializes the supplied rusage buffer on success.
    let usage = unsafe {
        if libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) != 0 {
            return None;
        }
        usage.assume_init()
    };
    let peak = u64::try_from(usage.ru_maxrss).ok()?;
    // Darwin reports bytes, Linux reports KiB.
    #[cfg(target_vendor = "apple")]
    let peak = peak / 1024;
    Some(peak)
}

#[cfg(windows)]
pub(crate) fn peak_rss_kib() -> Option<u64> {
    use windows_sys::Win32::System::{
        ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS},
        Threading::GetCurrentProcess,
    };

    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    let mut counters = PROCESS_MEMORY_COUNTERS {
        cb: size,
        ..Default::default()
    };
    // SAFETY: the current process handle is valid and size matches the output buffer.
    let ok = unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, size) };
    (ok != 0).then_some(counters.PeakWorkingSetSize as u64 / 1024)
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn peak_rss_kib() -> Option<u64> {
    None
}
