//! Sends Epic's login/register pages to your backend. The website finishes by
//! opening com.epicgames.fortnite://authorize?code=..., which is left to the
//! game's own handler so it can close the web view and sign in.

use crate::config::{LOGIN_URL, REGISTER_URL};
use crate::objc_util::{nsurl, string};
use block::Block;
use objc::runtime::{
    class_addMethod, class_getInstanceMethod, class_getSuperclass, method_getImplementation,
    method_setImplementation, Class, Imp, Method, Object, Sel,
};
use objc::{class, msg_send, sel, sel_impl};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

type SetDelegate = extern "C" fn(*mut Object, Sel, *mut Object);
type Decide = extern "C" fn(*mut Object, Sel, *mut Object, *mut Object, *mut Block<(isize,), ()>);

const CANCEL: isize = 0;
const ALLOW: isize = 1;

static SET_DELEGATE: OnceLock<SetDelegate> = OnceLock::new();
/// Delegate class address -> its original decidePolicy (None if it had none).
static HOOKED: Mutex<BTreeMap<usize, Option<Imp>>> = Mutex::new(BTreeMap::new());

/// Looks up the class and its superclasses.
unsafe fn find_hooked(mut cls: *const Class) -> Option<Option<Imp>> {
    let map = HOOKED.lock().unwrap_or_else(|e| e.into_inner());
    while !cls.is_null() {
        if let Some(original) = map.get(&(cls as usize)) {
            return Some(*original);
        }
        cls = class_getSuperclass(cls);
    }
    None
}

unsafe fn website_page(url: *mut Object) -> Option<&'static str> {
    let host = string(msg_send![url, host])?;
    if host != "epicgames.com" && !host.ends_with(".epicgames.com") {
        return None;
    }
    let path = string(msg_send![url, path])?;
    if path.starts_with("/id/login") {
        Some(LOGIN_URL)
    } else if path.starts_with("/id/register") {
        Some(REGISTER_URL)
    } else {
        None
    }
}

extern "C" fn decide(
    this: *mut Object,
    cmd: Sel,
    webview: *mut Object,
    action: *mut Object,
    handler: *mut Block<(isize,), ()>,
) {
    unsafe {
        let request: *mut Object = msg_send![action, request];
        let url: *mut Object = msg_send![request, URL];

        if !url.is_null() {
            if let Some(page) = website_page(url) {
                (*handler).call((CANCEL,));
                let target = nsurl(page);
                let next: *mut Object = msg_send![class!(NSURLRequest), requestWithURL: target];
                let _: *mut Object = msg_send![webview, loadRequest: next];
                return;
            }
        }

        let cls: *const Class = msg_send![this, class];
        match find_hooked(cls).flatten() {
            Some(original) => {
                let original: Decide = std::mem::transmute(original);
                original(this, cmd, webview, action, handler);
            }
            None => (*handler).call((ALLOW,)),
        }
    }
}

unsafe fn hook_delegate(cls: *const Class) {
    if find_hooked(cls).is_some() {
        return;
    }
    let sel = sel!(webView:decidePolicyForNavigationAction:decisionHandler:);
    let method = class_getInstanceMethod(cls, sel) as *mut Method;
    let original = (!method.is_null()).then(|| method_getImplementation(method));
    HOOKED.lock().unwrap_or_else(|e| e.into_inner()).insert(cls as usize, original);

    let ours: Imp = std::mem::transmute(decide as Decide);
    // Add an override on this class first, so an inherited method is not rewritten
    // for every other subclass of the parent.
    let added = class_addMethod(cls as *mut Class, sel, ours, b"v@:@@@?\0".as_ptr().cast());
    if added == objc::runtime::NO && !method.is_null() {
        method_setImplementation(method, ours);
    }
}

extern "C" fn set_delegate(this: *mut Object, cmd: Sel, delegate: *mut Object) {
    unsafe {
        if !delegate.is_null() {
            let cls: *const Class = msg_send![delegate, class];
            hook_delegate(cls);
        }
    }
    if let Some(original) = SET_DELEGATE.get() {
        original(this, cmd, delegate);
    }
}

pub unsafe fn install() {
    let Some(cls) = Class::get("WKWebView") else { return };
    let method = class_getInstanceMethod(cls, sel!(setNavigationDelegate:)) as *mut Method;
    if method.is_null() {
        return;
    }
    let original: SetDelegate = std::mem::transmute(method_getImplementation(method));
    let _ = SET_DELEGATE.set(original);
    method_setImplementation(method, std::mem::transmute::<SetDelegate, Imp>(set_delegate));
}
