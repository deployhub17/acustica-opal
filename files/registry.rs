//! Windows registry read helpers for Acustica Opal.

pub const APP_KEY: &str = "Software\\Acustica\\Acustica Opal";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Acustica Opal";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Acustica Opal") },
        RegValue { name: "Version",     value: String::from("v3.2.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Acustica Opal") },
        RegValue { name: "Publisher",       value: String::from("Acustica") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Acustica Opal\\uninstall.exe\"") },
    ]
}
