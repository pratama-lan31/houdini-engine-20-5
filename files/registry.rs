//! Windows registry read helpers for Houdini Engine 20 5.

pub const APP_KEY: &str = "Software\\Houdini\\Houdini Engine 20 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Houdini Engine 20 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Houdini Engine 20 5") },
        RegValue { name: "Version",     value: String::from("v3.8.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Houdini Engine 20 5") },
        RegValue { name: "Publisher",       value: String::from("Houdini") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Houdini Engine 20 5\\uninstall.exe\"") },
    ]
}
