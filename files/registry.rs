//! Windows registry read helpers for Crystaldiskmark 9.

pub const APP_KEY: &str = "Software\\Crystaldiskmark\\Crystaldiskmark 9";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Crystaldiskmark 9";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Crystaldiskmark 9") },
        RegValue { name: "Version",     value: String::from("v2.0.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Crystaldiskmark 9") },
        RegValue { name: "Publisher",       value: String::from("Crystaldiskmark") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Crystaldiskmark 9\\uninstall.exe\"") },
    ]
}
