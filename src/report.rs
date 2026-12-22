//! Tool results as labelled text, independent of the terminal UI.

const NOT_AVAILABLE: &str = "Not available";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    label: &'static str,
    values: Vec<String>,
}

impl Field {
    pub fn list(label: &'static str, values: Vec<String>) -> Self {
        Self { label, values }
    }

    pub fn optional(label: &'static str, value: Option<String>) -> Self {
        Self::list(label, value.into_iter().collect())
    }
}

/// Groups of fields; a blank line separates two groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report(pub Vec<Vec<Field>>);

impl Report {
    /// Renders `label: value` lines, with values aligned in one column.
    pub fn lines(&self) -> Vec<String> {
        let width = self
            .0
            .iter()
            .flatten()
            .map(|field| field.label.len() + 2)
            .max()
            .unwrap_or(0);
        let mut lines = Vec::new();

        for (index, group) in self.0.iter().enumerate() {
            if index > 0 {
                lines.push(String::new());
            }
            for field in group {
                let label = format!("{}:", field.label);
                match field.values.split_first() {
                    None => lines.push(format!("{label:<width$}{NOT_AVAILABLE}")),
                    Some((first, rest)) => {
                        lines.push(format!("{label:<width$}{first}"));
                        lines.extend(rest.iter().map(|value| format!("{:width$}{value}", "")));
                    }
                }
            }
        }
        lines
    }
}

/// Turns `1997-09-15T04:00:00Z` into `1997-09-15 04:00 UTC`.
///
/// Anything else (such as a non-UTC offset) is returned unchanged rather than
/// risking a wrong conversion.
pub fn format_date(raw: &str) -> String {
    match raw.split_once('T') {
        Some((date, time)) if time.ends_with(['Z', 'z']) => match time.get(..5) {
            Some(minutes) => format!("{date} {minutes} UTC"),
            None => raw.to_string(),
        },
        _ => raw.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_values_and_marks_missing_ones() {
        let report = Report(vec![
            vec![Field::list(
                "IPv4",
                vec!["1.1.1.1".into(), "1.0.0.1".into()],
            )],
            vec![Field::optional("IPv6", None)],
        ]);

        assert_eq!(
            report.lines(),
            ["IPv4: 1.1.1.1", "      1.0.0.1", "", "IPv6: Not available"]
        );
    }

    #[test]
    fn formats_utc_dates_only() {
        assert_eq!(format_date("1997-09-15T04:00:00Z"), "1997-09-15 04:00 UTC");
        assert_eq!(
            format_date("2020-01-01T00:00:00+02:00"),
            "2020-01-01T00:00:00+02:00"
        );
        assert_eq!(format_date("garbage"), "garbage");
    }
}
