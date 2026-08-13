use crate::Result;
use crate::error::ImorgonError;
use serde::Serialize;
use serde_json::json;
use std::io::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Table,
    Json,
}

impl OutputFormat {
    pub fn detect() -> Self {
        if crate::util::stdout_is_tty() {
            OutputFormat::Table
        } else {
            OutputFormat::Json
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "json" => Ok(OutputFormat::Json),
            "table" | "text" => Ok(OutputFormat::Table),
            other => Err(ImorgonError::Parse(format!(
                "unknown format '{}', expected 'json' or 'table'",
                other
            ))),
        }
    }

    pub fn is_json(self) -> bool {
        self == OutputFormat::Json
    }
}

pub fn emit_json<T: Serialize>(value: &T) -> Result<()> {
    let mut stdout = std::io::stdout();
    serde_json::to_writer_pretty(&mut stdout, value)?;
    writeln!(stdout)?;
    Ok(())
}

/// Human-facing chatter. Dropped in JSON mode so stdout stays a single parseable document.
pub fn note(format: OutputFormat, msg: &str) {
    if !format.is_json() {
        println!("{}", msg);
    }
}

pub fn warn(msg: &str) {
    eprintln!("{}", paint_stderr(msg, 3));
}

pub fn emit_error(err: &ImorgonError, format: OutputFormat) {
    if format.is_json() {
        let payload = json!({
            "error": {
                "code": err.code(),
                "message": err.to_string(),
            }
        });
        let _ = serde_json::to_writer(std::io::stderr(), &payload);
        eprintln!();
    } else {
        eprintln!("{}", paint_stderr(&format!("Error: {}", err), 1));
    }
}

/// Honours NO_COLOR and CLICOLOR_FORCE per the informal standards at no-color.org / bixense.com.
pub fn color_enabled() -> bool {
    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        return false;
    }
    if std::env::var("CLICOLOR_FORCE").is_ok_and(|v| v != "0") {
        return true;
    }
    crate::util::stdout_is_tty()
}

fn stderr_color_enabled() -> bool {
    if std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) {
        return false;
    }
    crate::util::stderr_is_tty()
}

fn paint_stderr(msg: &str, ansi: u8) -> String {
    if stderr_color_enabled() {
        format!("\x1b[{}m{}\x1b[0m", 30 + ansi, msg)
    } else {
        msg.to_string()
    }
}
