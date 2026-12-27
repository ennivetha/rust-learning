/*!
 Log Summary

 - Ignore blank/whitespace-only lines (use shadowing to trim/normalize).
 - Count occurrences of each severity (INFO, WARN, ERROR, OTHER) using match.
 - Stop scanning early if you hit a "FATAL: ..." line (using a labeled loop or break).
 - Print a clean summary table at the end.

 Sample input log:
   Raw Log Lines: "INFO: started", "WARN: disk 85%", "ERROR: timeout", "DEBUG: tick", or malformed text.

*/

/// Summarizes log lines into `(info, warn, error, other, fatal)`.
fn summary_log(lines: &[&str]) -> (usize, usize, usize, usize, bool) {
    let (mut info, mut warn, mut error, mut other) = (0_usize, 0_usize, 0_usize, 0_usize);
    let mut hit_fatal = false;

    // Lowercase tags match the `to_lowercase()` following comparison.
    // Local to `summary_log` since no other function or test references these tags.
    const INFO: &str = "info";
    const WARN: &str = "warn";
    const ERROR: &str = "error";
    const FATAL: &str = "fatal";

    'scan: for line in lines {
        let line = line.trim(); // Shadowing the variable and trim the line.

        // Ignoring the empty lines from summary.
        if line.is_empty() {
            continue;
        }

        // Classifying the message based on its tag and counting accordingly.
        if let Some((tag, _message)) = line.split_once(":") {
            match tag.trim().to_lowercase().as_str() {
                INFO => info += 1,
                WARN => warn += 1,
                ERROR => error += 1,
                FATAL => {
                    hit_fatal = true;
                    break 'scan; // Early exit when FATAL hits.
                }
                _ => other += 1,
            }
        } else {
            other += 1; // Malformed lines without ':' count as OTHER.
        }
    }
    (info, warn, error, other, hit_fatal)
}

fn main() {
    // Input log
    let raw_logs = [
        "  INFO: boot complete  ",
        "",
        "WARN: cache miss",
        "DEBUG: pool size 8",
        "ERROR: db timeout",
        "FATAL: unrecoverable panic",
        "INFO: should not be counted",
    ];

    // Borrow a sliced view of the input String array.
    let view: &[&str] = &raw_logs[..];

    // Counting the logs with respect to the classified tags.
    let (info, warn, error, other, hit_fatal) = summary_log(view);

    //Printing the output
    println!("Tag     | Count      ");
    println!("---------------------");
    println!("Info    | {info}     ");
    println!("Warn    | {warn}     ");
    println!("Error   | {error}    ");
    println!("Other   | {other}    ");
    println!("Fatal   | {hit_fatal}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_no_fatal_ignore_blank() {
        let raw_logs = [
            "  INFO: boot complete  ",
            "",
            "      ",
            "WARN: cache miss",
            "DEBUG: pool size 8",
            "ERROR: db timeout",
            "INFO: successful port connection",
        ];

        let view: &[&str] = &raw_logs[..];

        assert_eq!(summary_log(view), (2, 1, 1, 1, false));
    }

    #[test]
    fn count_fatal_early_exit() {
        let raw_logs = [
            "  INFO: boot complete  ",
            "WARN: cache miss",
            "FATAL: panic",
            "ERROR: db timeout",
            "INFO: successful port connection",
        ];

        let view: &[&str] = &raw_logs[..];

        assert_eq!(summary_log(view), (1, 1, 0, 0, true));
    }

    #[test]
    fn count_ignore_case() {
        let raw_logs = [
            "  InFO: boot complete  ",
            "Warn: cache miss",
            "DEBuG: pool size 8",
            "error: db timeout",
            "INFO: successful port connection",
        ];

        let view: &[&str] = &raw_logs[..];

        assert_eq!(summary_log(view), (2, 1, 1, 1, false));
    }

    #[test]
    fn count_with_corrupted_lines() {
        let raw_logs = [
            "  INFO: boot complete  ",
            "WARN cache miss",
            "DEBUG: pool size 8",
            "ERROR: db timeout",
            "INFO successful port connection",
        ];

        let view: &[&str] = &raw_logs[..];

        assert_eq!(summary_log(view), (1, 0, 1, 3, false));
    }

    #[test]
    fn handles_empty() {
        let raw_logs = [];

        let view: &[&str] = &raw_logs[..];

        assert_eq!(summary_log(view), (0, 0, 0, 0, false));
    }
}
