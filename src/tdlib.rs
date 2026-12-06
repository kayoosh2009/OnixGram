use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::sync::Arc;
use libloading::{Library, Symbol};

pub struct TdJson {
    _lib: Arc<Library>,
    client_create: Symbol<'static, unsafe extern "C" fn() -> *mut c_void>,
    client_send: Symbol<'static, unsafe extern "C" fn(*mut c_void, *const c_char)>,
    client_receive: Symbol<'static, unsafe extern "C" fn(*mut c_void, f64) -> *const c_char>,
    client: *mut c_void,
}

unsafe impl Send for TdJson {}
unsafe impl Sync for TdJson {}

impl TdJson {
    pub fn new(lib_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        unsafe {
            // Грузим libtdjson.so динамически
            let lib = Arc::new(Library::new(lib_path)?);
            let static_lib: &'static Library = std::mem::transmute(&*lib);

            let client_create: Symbol<unsafe extern "C" fn() -> *mut c_void> = 
                static_lib.get(b"td_json_client_create")?;
            let client_send: Symbol<unsafe extern "C" fn(*mut c_void, *const c_char)> = 
                static_lib.get(b"td_json_client_send")?;
            let client_receive: Symbol<unsafe extern "C" fn(*mut c_void, f64) -> *const c_char> = 
                static_lib.get(b"td_json_client_receive")?;

            let client = (client_create)();

            Ok(Self {
                _lib: lib,
                client_create,
                client_send,
                client_receive,
                client,
            })
        }
    }

    pub fn send(&self, request: &str) {
        let c_str = CString::new(request).unwrap();
        unsafe {
            (self.client_send)(self.client, c_str.as_ptr());
        }
    }

    pub fn receive(&self, timeout: f64) -> Option<String> {
        unsafe {
            let res = (self.client_receive)(self.client, timeout);
            if res.is_null() {
                None
            } else {
                Some(CStr::from_ptr(res).to_string_lossy().into_owned())
            }
        }
    }
}