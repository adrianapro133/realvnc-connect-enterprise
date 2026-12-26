//! Windows registry read helpers for Realvnc Connect Enterprise.

pub const APP_KEY: &str = "Software\\Realvnc\\Realvnc Connect Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Realvnc Connect Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Realvnc Connect Enterprise") },
        RegValue { name: "Version",     value: String::from("v2.2.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Realvnc Connect Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Realvnc") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Realvnc Connect Enterprise\\uninstall.exe\"") },
    ]
}
