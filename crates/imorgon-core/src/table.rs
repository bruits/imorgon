use crate::constants::*;
use crate::output::color_enabled;
use unicode_width::UnicodeWidthStr;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RowAccent {
    #[default]
    Normal,
    Critical,
    High,
    Low,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct RowStyle {
    pub accent: RowAccent,
    pub active: bool,
    pub paused: bool,
}

pub struct Table {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub row_styles: Vec<RowStyle>,
    pub width: usize,
}

impl Table {
    pub fn new(width: usize, header: Vec<String>) -> Self {
        Table {
            header,
            rows: Vec::new(),
            row_styles: Vec::new(),
            width: width.min(TABLE_MAX_WIDTH),
        }
    }

    pub fn add_row(&mut self, row: Vec<String>, style: RowStyle) {
        debug_assert_eq!(
            row.len(),
            self.header.len(),
            "row length must match header length"
        );
        self.rows.push(row);
        self.row_styles.push(style);
    }

    pub fn render(&self) {
        let widths = self.column_widths();
        let color = color_enabled();

        println!("{}", header_line(&self.header, &widths, color));

        for (row, style) in self.rows.iter().zip(&self.row_styles) {
            println!("{}", data_line(row, &widths, *style, color));
        }
    }

    fn column_widths(&self) -> Vec<usize> {
        let mut widths: Vec<usize> = self
            .header
            .iter()
            .map(|h| UnicodeWidthStr::width(h.as_str()))
            .collect();

        for row in &self.rows {
            for (j, cell) in row.iter().enumerate() {
                widths[j] = widths[j].max(UnicodeWidthStr::width(cell.as_str()));
            }
        }

        let budget = self
            .width
            .saturating_sub(TABLE_COL_GAP * self.header.len().saturating_sub(1));

        while widths.iter().sum::<usize>() > budget {
            let Some((max_idx, _)) = widths.iter().enumerate().max_by_key(|(_, w)| **w) else {
                break;
            };
            if widths[max_idx] == 0 {
                break;
            }
            widths[max_idx] -= 1;
        }

        widths
    }
}

fn join_cells(row: &[String], widths: &[usize]) -> String {
    let gap = " ".repeat(TABLE_COL_GAP);
    let line = row
        .iter()
        .enumerate()
        .map(|(j, cell)| fix_str(cell, widths[j]))
        .collect::<Vec<_>>()
        .join(&gap);

    line.trim_end().to_string()
}

fn header_line(header: &[String], widths: &[usize], color: bool) -> String {
    let line = join_cells(header, widths);
    if color {
        format!("\x1b[1;4m{}\x1b[0m", line)
    } else {
        line
    }
}

fn data_line(row: &[String], widths: &[usize], style: RowStyle, color: bool) -> String {
    let line = join_cells(row, widths);

    if !color {
        return line;
    }

    let mut codes: Vec<String> = Vec::new();

    match style.accent {
        RowAccent::Critical => codes.push(format!("38;5;{}", FG_PRIORITY_CRITICAL)),
        RowAccent::High => codes.push(format!("38;5;{}", FG_PRIORITY_HIGH)),
        RowAccent::Low => codes.push("2".to_string()),
        RowAccent::Normal => {}
    }

    if style.active {
        codes.push("1".to_string());
    }

    // Paused rows dim, but never on top of Low, which is already the dim code.
    if style.paused && style.accent != RowAccent::Low {
        codes.push("2".to_string());
    }

    if codes.is_empty() {
        line
    } else {
        format!("\x1b[{}m{}\x1b[0m", codes.join(";"), line)
    }
}

pub fn fix_str(text: &str, width: usize) -> String {
    let text = text.split('\n').next().unwrap_or("");

    let current_width = UnicodeWidthStr::width(text);

    if current_width <= width {
        format!("{}{}", text, " ".repeat(width - current_width))
    } else {
        truncate_with_ellipsis(text, width)
    }
}

fn truncate_with_ellipsis(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }

    if width == 1 {
        return "…".to_string();
    }

    let mut result = String::new();
    let mut current_width = 0;

    for ch in text.chars() {
        let char_width = UnicodeWidthStr::width(ch.to_string().as_str());

        if current_width + char_width + 1 > width {
            result.push('…');
            current_width += 1;
            break;
        }

        result.push(ch);
        current_width += char_width;
    }

    while current_width < width {
        result.push(' ');
        current_width += 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fix_str_padding() {
        assert_eq!(fix_str("hello", 10), "hello     ");
    }

    #[test]
    fn test_fix_str_truncation() {
        let result = fix_str("hello world", 8);
        assert_eq!(UnicodeWidthStr::width(result.as_str()), 8);
        assert!(result.ends_with('…'));
    }

    #[test]
    fn test_fix_str_newline() {
        assert_eq!(fix_str("hello\nworld", 10), "hello     ");
    }

    #[test]
    fn test_rows_have_no_trailing_padding() {
        let widths = vec![4, 20];
        let row = vec!["1".to_string(), "short".to_string()];
        let line = join_cells(&row, &widths);
        assert_eq!(line, "1     short");
    }

    #[test]
    fn test_no_color_emits_plain_text() {
        let widths = vec![4];
        let row = vec!["1".to_string()];
        let line = data_line(
            &row,
            &widths,
            RowStyle {
                accent: RowAccent::Critical,
                active: true,
                paused: false,
            },
            false,
        );
        assert_eq!(line, "1");
    }
}
