//! Windows registry read helpers for Winrar Business 7 11.

pub const APP_KEY: &str = "Software\\Winrar\\Winrar Business 7 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Winrar Business 7 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Winrar Business 7 11") },
        RegValue { name: "Version",     value: String::from("v1.0.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Winrar Business 7 11") },
        RegValue { name: "Publisher",       value: String::from("Winrar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Winrar Business 7 11\\uninstall.exe\"") },
    ]
}
