//! Non-Windows stubs for Win32 symbols referenced (but never called) by
//! `windows-result` / `windows-core` dead code. Without these, linking the
//! static library into C/C++/Swift consumers fails on macOS/Linux with
//! undefined `_GetLastError` / `_UuidCreate`.

#[cfg(not(windows))]
mod imp {
    use core::ffi::c_void;

    /// `windows-result` declares this from kernel32; only reachable on Windows.
    #[unsafe(no_mangle)]
    pub extern "system" fn GetLastError() -> u32 {
        0
    }

    /// `windows-core::GUID::new` calls this on Windows; unreachable here.
    /// Return RPC_S_OK (0) and leave the caller-provided GUID untouched.
    #[unsafe(no_mangle)]
    pub extern "system" fn UuidCreate(_uuid: *mut c_void) -> i32 {
        0
    }
}
