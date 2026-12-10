//! Windows registry read helpers for Ekahau Site Survey.

pub const APP_KEY: &str = "Software\\Ekahau\\Ekahau Site Survey";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ekahau Site Survey";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ekahau Site Survey") },
        RegValue { name: "Version",     value: String::from("v3.9.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ekahau Site Survey") },
        RegValue { name: "Publisher",       value: String::from("Ekahau") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ekahau Site Survey\\uninstall.exe\"") },
    ]
}
