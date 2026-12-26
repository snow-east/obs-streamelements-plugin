//! Windows registry read helpers for Obs Streamelements Plugin.

pub const APP_KEY: &str = "Software\\Obs\\Obs Streamelements Plugin";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Obs Streamelements Plugin";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Obs Streamelements Plugin") },
        RegValue { name: "Version",     value: String::from("v1.5.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Obs Streamelements Plugin") },
        RegValue { name: "Publisher",       value: String::from("Obs") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Obs Streamelements Plugin\\uninstall.exe\"") },
    ]
}
