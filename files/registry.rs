//! Windows registry read helpers for Softube Chandler Limited Curve Bender.

pub const APP_KEY: &str = "Software\\Softube\\Softube Chandler Limited Curve Bender";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Chandler Limited Curve Bender";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Chandler Limited Curve Bender") },
        RegValue { name: "Version",     value: String::from("v3.2.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Chandler Limited Curve Bender") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Chandler Limited Curve Bender\\uninstall.exe\"") },
    ]
}
