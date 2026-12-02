use core::slice;
use windows_core::{HRESULT, IUnknown, implement, interface};

use crate::error::{E_INVALIDARG, E_POINTER, S_OK};

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct LpStrSlice {
    pub ptr: *const u8,
    pub len: usize,
}

impl LpStrSlice {
    #[inline]
    pub const fn empty() -> Self {
        Self {
            ptr: core::ptr::null(),
            len: 0,
        }
    }

    #[inline]
    pub const fn from_str(s: &str) -> Self {
        Self {
            ptr: s.as_ptr(),
            len: s.len(),
        }
    }

    pub unsafe fn as_str<'a>(self) -> Result<&'a str, HRESULT> {
        if self.len == 0 {
            return Ok("");
        }
        if self.ptr.is_null() {
            return Err(E_POINTER);
        }
        let bytes = unsafe { slice::from_raw_parts(self.ptr, self.len) };
        core::str::from_utf8(bytes).map_err(|_| E_INVALIDARG)
    }
}

impl From<&str> for LpStrSlice {
    #[inline]
    fn from(s: &str) -> Self {
        Self::from_str(s)
    }
}

#[interface("8a6d3c14-9e7b-4f21-b4a2-6d91e3c72001")]
pub unsafe trait ILpString: IUnknown {
    pub fn byte_len(&self) -> usize;
    pub fn as_ptr(&self) -> *const u8;
    pub fn as_bytes(&self, out_ptr: *mut *const u8, out_len: *mut usize) -> HRESULT;
}

#[implement(ILpString)]
pub(crate) struct LpString {
    inner: String,
}

impl LpString {
    #[inline]
    pub(crate) fn new(s: impl Into<String>) -> ILpString {
        Self { inner: s.into() }.into()
    }
}

impl ILpString_Impl for LpString_Impl {
    unsafe fn byte_len(&self) -> usize {
        self.inner.len()
    }

    unsafe fn as_ptr(&self) -> *const u8 {
        self.inner.as_ptr()
    }

    unsafe fn as_bytes(&self, out_ptr: *mut *const u8, out_len: *mut usize) -> HRESULT {
        if out_ptr.is_null() || out_len.is_null() {
            return E_POINTER;
        }
        unsafe {
            out_ptr.write(self.inner.as_ptr());
            out_len.write(self.inner.len());
        }
        S_OK
    }
}

impl ILpString {
    #[inline]
    pub fn from_string(s: String) -> Self {
        LpString::new(s)
    }

    #[inline]
    pub fn from_str(s: &str) -> Self {
        LpString::new(s)
    }

    pub fn to_rust_string(&self) -> String {
        let mut ptr: *const u8 = core::ptr::null();
        let mut len: usize = 0;
        let hr = unsafe { self.as_bytes(&mut ptr, &mut len) };
        if hr.is_err() || len == 0 || ptr.is_null() {
            return String::new();
        }
        let bytes = unsafe { slice::from_raw_parts(ptr, len) };
        String::from_utf8_lossy(bytes).into_owned()
    }
}
