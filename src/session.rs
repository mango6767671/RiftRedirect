//! GraphQL requests made on custom NSURLSessions skip NSURLProtocol, so rewrite
//! them where the task is created.

use crate::objc_util::string;
use crate::protocol::backend_url;
use objc::runtime::{
    class_getInstanceMethod, method_getImplementation, method_setImplementation, Class, Imp,
    Method, Object, Sel,
};
use objc::{class, msg_send, sel, sel_impl};
use std::os::raw::c_void;
use std::sync::OnceLock;

type DataTask = extern "C" fn(*mut Object, Sel, *mut Object, *mut c_void) -> *mut Object;

static ORIGINAL: OnceLock<DataTask> = OnceLock::new();

extern "C" fn data_task(
    this: *mut Object,
    cmd: Sel,
    mut request: *mut Object,
    handler: *mut c_void,
) -> *mut Object {
    unsafe {
        if !request.is_null() {
            let url: *mut Object = msg_send![request, URL];
            if !url.is_null() {
                let host = string(msg_send![url, host]);
                if host.as_deref() == Some("graphql.epicgames.com") {
                    // Copying keeps the method, headers and body
                    let copy: *mut Object = msg_send![request, mutableCopy];
                    let _: () = msg_send![copy, setURL: backend_url(url)];
                    request = msg_send![copy, autorelease];
                }
            }
        }
    }
    match ORIGINAL.get() {
        Some(original) => original(this, cmd, request, handler),
        None => std::ptr::null_mut(),
    }
}

pub unsafe fn install() {
    // The shared session's real class, which may override NSURLSession
    let shared: *mut Object = msg_send![class!(NSURLSession), sharedSession];
    let cls: *const Class = msg_send![shared, class];
    let method = class_getInstanceMethod(cls, sel!(dataTaskWithRequest:completionHandler:)) as *mut Method;
    if method.is_null() {
        return;
    }
    let _ = ORIGINAL.set(std::mem::transmute::<Imp, DataTask>(method_getImplementation(method)));
    method_setImplementation(method, std::mem::transmute::<DataTask, Imp>(data_task));
}
