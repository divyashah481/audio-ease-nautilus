//! Windows registry read helpers for Audio Ease Nautilus.

pub const APP_KEY: &str = "Software\\Audio\\Audio Ease Nautilus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audio Ease Nautilus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audio Ease Nautilus") },
        RegValue { name: "Version",     value: String::from("v3.6.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audio Ease Nautilus") },
        RegValue { name: "Publisher",       value: String::from("Audio") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audio Ease Nautilus\\uninstall.exe\"") },
    ]
}
