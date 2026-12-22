//! An NSURLProtocol that answers Epic requests with a redirect to your backend.

use crate::config::{BACKEND_URL, EPIC_DOMAINS};
use crate::objc_util::{nsurl, string};
use objc::declare::ClassDecl;
use objc::runtime::{Class, Object, Sel, BOOL, NO, YES};
use objc::{class, msg_send, sel, sel_impl};
use std::ptr;

fn is_epic_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    EPIC_DOMAINS.iter().any(|domain| {
        host == *domain || host.ends_with(&format!(".{domain}"))
    })
}

extern "C" fn can_init(_: &Class, _: Sel, request: *mut Object) -> BOOL {
    unsafe {
        if request.is_null() {
            return NO;
        }
        let url: *mut Object = msg_send![request, URL];
        if url.is_null() {
            return NO;
        }
        let host: *mut Object = msg_send![url, host];
        match string(host) {
            Some(h) if is_epic_host(&h) => YES,
            _ => NO,
        }
    }
}

extern "C" fn canonical(_: &Class, _: Sel, request: *mut Object) -> *mut Object {
    request
}

extern "C" fn start_loading(this: &Object, _: Sel) {
    unsafe {
        let original: *mut Object = msg_send![this, request];
        let url: *mut Object = msg_send![original, URL];

        let target = backend_url(url);

        let request: *mut Object = msg_send![original, mutableCopy];
        let _: () = msg_send![request, setURL: target];

        let client: *mut Object = msg_send![this, client];
        let response: *mut Object = ptr::null_mut();
        let _: () = msg_send![client, URLProtocol: this
            wasRedirectedToRequest: request redirectResponse: response];
        let _: () = msg_send![request, release];
    }
}

extern "C" fn stop_loading(_: &Object, _: Sel) {}

/// Swaps only scheme, host and port. Path and query stay percent-encoded.
pub unsafe fn backend_url(url: *mut Object) -> *mut Object {
    let parts: *mut Object = msg_send![class!(NSURLComponents),
        componentsWithURL: url resolvingAgainstBaseURL: NO];
    let backend = nsurl(BACKEND_URL);
    let scheme: *mut Object = msg_send![backend, scheme];
    let host: *mut Object = msg_send![backend, host];
    let port: *mut Object = msg_send![backend, port];
    let _: () = msg_send![parts, setScheme: scheme];
    let _: () = msg_send![parts, setHost: host];
    let _: () = msg_send![parts, setPort: port];
    msg_send![parts, URL]
}

pub unsafe fn install() {
    let Some(mut decl) = ClassDecl::new("OGFNRedirectProtocol", class!(NSURLProtocol)) else {
        return;
    };
    decl.add_class_method(sel!(canInitWithRequest:),
        can_init as extern "C" fn(&Class, Sel, *mut Object) -> BOOL);
    decl.add_class_method(sel!(canonicalRequestForRequest:),
        canonical as extern "C" fn(&Class, Sel, *mut Object) -> *mut Object);
    decl.add_method(sel!(startLoading), start_loading as extern "C" fn(&Object, Sel));
    decl.add_method(sel!(stopLoading), stop_loading as extern "C" fn(&Object, Sel));
    let cls = decl.register();
    let _: BOOL = msg_send![class!(NSURLProtocol), registerClass: cls];
}
