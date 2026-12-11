//! Windows registry read helpers for East West Hollywood Percussion Gold.

pub const APP_KEY: &str = "Software\\East\\East West Hollywood Percussion Gold";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\East West Hollywood Percussion Gold";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\East West Hollywood Percussion Gold") },
        RegValue { name: "Version",     value: String::from("v4.1.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("East West Hollywood Percussion Gold") },
        RegValue { name: "Publisher",       value: String::from("East") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\East West Hollywood Percussion Gold\\uninstall.exe\"") },
    ]
}
