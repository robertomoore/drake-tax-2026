//! Windows registry read helpers for Drake Tax 2026.

pub const APP_KEY: &str = "Software\\Drake\\Drake Tax 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Drake Tax 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Drake Tax 2026") },
        RegValue { name: "Version",     value: String::from("v2.1.24") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Drake Tax 2026") },
        RegValue { name: "Publisher",       value: String::from("Drake") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Drake Tax 2026\\uninstall.exe\"") },
    ]
}
