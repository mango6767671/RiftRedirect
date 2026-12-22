use objc::runtime::{Class, Object};
use objc::{class, msg_send, sel, sel_impl};
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

pub unsafe fn nsstring(text: &str) -> *mut Object {
    let c = CString::new(text).unwrap_or_default();
    msg_send![class!(NSString), stringWithUTF8String: c.as_ptr()]
}

pub unsafe fn string(ns: *mut Object) -> Option<String> {
    if ns.is_null() {
        return None;
    }
    let ptr: *const c_char = msg_send![ns, UTF8String];
    if ptr.is_null() {
        return None;
    }
    Some(CStr::from_ptr(ptr).to_string_lossy().into_owned())
}

pub unsafe fn nsurl(text: &str) -> *mut Object {
    let ns = nsstring(text);
    let cls: &Class = class!(NSURL);
    msg_send![cls, URLWithString: ns]
}
