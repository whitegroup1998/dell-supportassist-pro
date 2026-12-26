//! Windows registry read helpers for Dell Supportassist Pro.

pub const APP_KEY: &str = "Software\\Dell\\Dell Supportassist Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dell Supportassist Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dell Supportassist Pro") },
        RegValue { name: "Version",     value: String::from("v4.4.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dell Supportassist Pro") },
        RegValue { name: "Publisher",       value: String::from("Dell") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dell Supportassist Pro\\uninstall.exe\"") },
    ]
}
