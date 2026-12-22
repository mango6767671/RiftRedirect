#![allow(unexpected_cfgs)] // noise from the objc 0.2 macros

mod config;
mod objc_util;
mod protocol;
mod session;
mod webview;

#[ctor::ctor]
fn init() {
    unsafe {
        protocol::install();
        if config::USE_PARTYHUB {
            webview::install();
            session::install();
        }
    }
}
