//! Windows registry read helpers for Waves Eddie Kramer Vocal.

pub const APP_KEY: &str = "Software\\Waves\\Waves Eddie Kramer Vocal";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Eddie Kramer Vocal";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Eddie Kramer Vocal") },
        RegValue { name: "Version",     value: String::from("v1.8.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Eddie Kramer Vocal") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Eddie Kramer Vocal\\uninstall.exe\"") },
    ]
}
