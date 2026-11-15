//! Windows registry read helpers for Tunnelbear Vpn Pro.

pub const APP_KEY: &str = "Software\\Tunnelbear\\Tunnelbear Vpn Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Tunnelbear Vpn Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Tunnelbear Vpn Pro") },
        RegValue { name: "Version",     value: String::from("v4.0.14") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Tunnelbear Vpn Pro") },
        RegValue { name: "Publisher",       value: String::from("Tunnelbear") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Tunnelbear Vpn Pro\\uninstall.exe\"") },
    ]
}
