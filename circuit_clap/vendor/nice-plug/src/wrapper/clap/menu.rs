//! circuit-patcher: the host's own menu for a parameter (CLAP extension "context-menu"), to be shown inside the plugin's menu. Only for the main thread.
use clap_sys::ext::context_menu::*;
use clap_sys::host::clap_host;
use nice_plug_core::context::gui::HostMenuItem as Item;
use std::ffi::{CStr, c_char, c_void};

use super::util::ClapPtr;

pub use clap_sys::ext::context_menu::clap_host_context_menu;
pub const NAMES: [&CStr; 2] = [CLAP_EXT_CONTEXT_MENU, CLAP_EXT_CONTEXT_MENU_COMPAT];

fn target(param: u32) -> clap_context_menu_target {
    clap_context_menu_target { kind: CLAP_CONTEXT_MENU_TARGET_KIND_PARAM, id: param }
}

unsafe fn text(p: *const c_char) -> String {
    if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }
}

unsafe extern "C" fn supports(_: *const clap_context_menu_builder, _: clap_context_menu_item_kind) -> bool {
    true
}

unsafe extern "C" fn add_item(builder: *const clap_context_menu_builder, kind: clap_context_menu_item_kind, data: *const c_void) -> bool {
    if builder.is_null() || unsafe { (*builder).ctx.is_null() } {
        return false;
    }
    let items = unsafe { &mut *((*builder).ctx as *mut Vec<Item>) };
    let item = unsafe {
        match kind {
            CLAP_CONTEXT_MENU_ITEM_SEPARATOR => Item::Separator,
            CLAP_CONTEXT_MENU_ITEM_END_SUBMENU => Item::End,
            _ if data.is_null() => return false,
            CLAP_CONTEXT_MENU_ITEM_ENTRY => {
                let e = &*(data as *const clap_context_menu_entry);
                Item::Entry { label: text(e.label), enabled: e.is_enabled, checked: None, action: e.action_id }
            }
            CLAP_CONTEXT_MENU_ITEM_CHECK_ENTRY => {
                let e = &*(data as *const clap_context_menu_check_entry);
                Item::Entry { label: text(e.label), enabled: e.is_enabled, checked: Some(e.is_checked), action: e.action_id }
            }
            CLAP_CONTEXT_MENU_ITEM_BEGIN_SUBMENU => {
                let e = &*(data as *const clap_context_menu_submenu);
                Item::Begin { label: text(e.label), enabled: e.is_enabled }
            }
            CLAP_CONTEXT_MENU_ITEM_TITLE => Item::Title(text((*(data as *const clap_context_menu_item_title)).title)),
            _ => return false,
        }
    };
    items.push(item);
    true
}

pub fn collect(menu: &ClapPtr<clap_host_context_menu>, host: &ClapPtr<clap_host>, param: u32, items: &mut Vec<Item>) {
    let builder = clap_context_menu_builder { ctx: items as *mut Vec<Item> as *mut c_void, add_item: Some(add_item), supports: Some(supports) };
    if let Some(populate) = menu.populate {
        unsafe { populate(&**host, &target(param), &builder) };
    }
}

pub fn choose(menu: &ClapPtr<clap_host_context_menu>, host: &ClapPtr<clap_host>, param: u32, action: u32) {
    if let Some(perform) = menu.perform {
        unsafe { perform(&**host, &target(param), action) };
    }
}
