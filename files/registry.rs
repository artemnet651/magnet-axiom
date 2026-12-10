//! Windows registry read helpers for Magnet Axiom.

pub const APP_KEY: &str = "Software\\Magnet\\Magnet Axiom";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Magnet Axiom";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Magnet Axiom") },
        RegValue { name: "Version",     value: String::from("v3.8.9") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Magnet Axiom") },
        RegValue { name: "Publisher",       value: String::from("Magnet") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Magnet Axiom\\uninstall.exe\"") },
    ]
}
