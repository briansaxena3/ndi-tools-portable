//! Windows registry read helpers for Ndi Tools Portable.

pub const APP_KEY: &str = "Software\\Ndi\\Ndi Tools Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ndi Tools Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ndi Tools Portable") },
        RegValue { name: "Version",     value: String::from("v1.1.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ndi Tools Portable") },
        RegValue { name: "Publisher",       value: String::from("Ndi") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ndi Tools Portable\\uninstall.exe\"") },
    ]
}
