//! Windows registry read helpers for Cinesamples Abbey Road Orchestra.

pub const APP_KEY: &str = "Software\\Cinesamples\\Cinesamples Abbey Road Orchestra";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cinesamples Abbey Road Orchestra";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cinesamples Abbey Road Orchestra") },
        RegValue { name: "Version",     value: String::from("v4.0.27") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cinesamples Abbey Road Orchestra") },
        RegValue { name: "Publisher",       value: String::from("Cinesamples") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cinesamples Abbey Road Orchestra\\uninstall.exe\"") },
    ]
}
