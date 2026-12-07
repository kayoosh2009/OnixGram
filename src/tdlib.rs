use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::sync::Arc;
use libloading::{Library, Symbol};

pub struct TdJson {
    _lib: Arc<Library>,
    _client_create: Symbol<'static, unsafe extern "C" fn() -> *mut c_void>,
    client_send: Symbol<'static, unsafe extern "C" fn(*mut c_void, *const c_char)>,
    client_receive: Symbol<'static, unsafe extern "C" fn(*mut c_void, f64) -> *const c_char>,
    client: *mut c_void,
}

unsafe impl Send for TdJson {}
unsafe impl Sync for TdJson {}

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

impl TdJson {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Проверяем локальный путь или системный
        let lib_names = ["./libtdjson.so", "libtdjson.so", "/usr/lib/libtdjson.so"];
        let mut loaded = None;

        for name in lib_names {
            if let Ok(lib) = unsafe { Library::new(name) } {
                loaded = Some(Arc::new(lib));
                break;
            }
        }

        let lib = loaded.ok_or("Не удалось найти libtdjson.so! Положи библиотеку в корень проекта.")?;
        let static_lib: &'static Library = unsafe { std::mem::transmute(&*lib) };

        unsafe {
            let client_create: Symbol<unsafe extern "C" fn() -> *mut c_void> = 
                static_lib.get(b"td_json_client_create")?;
            let client_send: Symbol<unsafe extern "C" fn(*mut c_void, *const c_char)> = 
                static_lib.get(b"td_json_client_send")?;
            let client_receive: Symbol<unsafe extern "C" fn(*mut c_void, f64) -> *const c_char> = 
                static_lib.get(b"td_json_client_receive")?;

            let client = (client_create)();

            Ok(Self {
                _lib: lib,
                _client_create: client_create,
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

pub struct TelegramBridge {
    pub tx_cmd: Sender<String>,
    pub rx_event: Receiver<String>,
}

impl TelegramBridge {
    pub fn start() -> Result<Self, Box<dyn std::error::Error>> {
        let td = TdJson::new()?;
        let (tx_cmd, rx_cmd) = channel::<String>();
        let (tx_event, rx_event) = channel::<String>();

        // Затыкаем спам логов TDLib в терминале
        td.send(r#"{"@type":"setLogVerbosityLevel","new_verbosity_level":1}"#);

        // Запускаем бесконечный фоновый цикл общения с TDLib
        thread::spawn(move || {
            loop {
                // 1. Отправляем все накопившиеся команды в TDLib
                while let Ok(cmd) = rx_cmd.try_recv() {
                    td.send(&cmd);
                }

                // 2. Слушаем входящие события (таймаут 0.01 сек чтобы не греть проц)
                if let Some(event) = td.receive(0.01) {
                    let _ = tx_event.send(event);
                }
            }
        });

        Ok(Self { tx_cmd, rx_event })
    }
}