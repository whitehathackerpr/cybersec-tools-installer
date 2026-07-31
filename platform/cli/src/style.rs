//! Terminal branding helpers for CyberSec OS CLI.

use owo_colors::OwoColorize;
use std::io::{self, IsTerminal};

pub fn color_enabled() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var_os("CYBERSEC_NO_COLOR").is_some() {
        return false;
    }
    io::stdout().is_terminal()
}

/// Compact ASCII wordmark (safe on Windows consoles).
const BANNER: &str = r#"
 ============================================================
   ______      __              _____            ____  _____
  / ____/_  __/ /_  ___  _____/ ___/___  _____/ __ \/ ___/
 / /   / / / / __ \/ _ \/ ___/\__ \/ _ \/ ___/ / / /\__ \
/ /___/ /_/ / /_/ /  __/ /   ___/ /  __/ /__/ /_/ /___/ /
\____/\__, /_.___/\___/_/   /____/\___/\___/\____//____/
     /____/   OS  --  authorized operator toolkit
 ============================================================
"#;

pub fn print_banner() {
    if color_enabled() {
        println!("{}", BANNER.bright_green());
    } else {
        println!("{BANNER}");
    }
}

pub fn print_separator() {
    let line = " ------------------------------------------------------------";
    if color_enabled() {
        println!("{}", line.dimmed());
    } else {
        println!("{line}");
    }
}

pub fn label_ok(text: &str) -> String {
    if color_enabled() {
        format!("{}", text.bright_green().bold())
    } else {
        text.to_string()
    }
}

pub fn label_warn(text: &str) -> String {
    if color_enabled() {
        format!("{}", text.yellow().bold())
    } else {
        text.to_string()
    }
}

pub fn label_fail(text: &str) -> String {
    if color_enabled() {
        format!("{}", text.bright_red().bold())
    } else {
        text.to_string()
    }
}

pub fn accent(text: &str) -> String {
    if color_enabled() {
        format!("{}", text.bright_green())
    } else {
        text.to_string()
    }
}

pub fn dim(text: &str) -> String {
    if color_enabled() {
        format!("{}", text.dimmed())
    } else {
        text.to_string()
    }
}
