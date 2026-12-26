//! Windows registry read helpers for Dosbox Staging 0 82.

pub const APP_KEY: &str = "Software\\Dosbox\\Dosbox Staging 0 82";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dosbox Staging 0 82";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dosbox Staging 0 82") },
        RegValue { name: "Version",     value: String::from("v3.8.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dosbox Staging 0 82") },
        RegValue { name: "Publisher",       value: String::from("Dosbox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dosbox Staging 0 82\\uninstall.exe\"") },
    ]
}
