//! Windows registry read helpers for Hidemy Name Pro.

pub const APP_KEY: &str = "Software\\Hidemy\\Hidemy Name Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hidemy Name Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hidemy Name Pro") },
        RegValue { name: "Version",     value: String::from("v1.4.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hidemy Name Pro") },
        RegValue { name: "Publisher",       value: String::from("Hidemy") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hidemy Name Pro\\uninstall.exe\"") },
    ]
}
