//! Windows registry read helpers for Mcafee Total Protection Ultimate 2026.

pub const APP_KEY: &str = "Software\\Mcafee\\Mcafee Total Protection Ultimate 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mcafee Total Protection Ultimate 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mcafee Total Protection Ultimate 2026") },
        RegValue { name: "Version",     value: String::from("v3.3.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mcafee Total Protection Ultimate 2026") },
        RegValue { name: "Publisher",       value: String::from("Mcafee") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mcafee Total Protection Ultimate 2026\\uninstall.exe\"") },
    ]
}
