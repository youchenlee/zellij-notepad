use std::collections::BTreeMap;
use std::path::PathBuf;
use zellij_tile::prelude::*;

const TITLE: &str = "Notepad";
const X: usize = 60;
const Y: usize = 30;
const WIDTH: usize = 100;
const HEIGHT: usize = 100;

#[derive(Default)]
struct Notepad {
    notepad_pane_id: Option<u32>,
    waiting_for_pane: bool,
    has_permissions: bool,
    notes_dir: String,
}

register_plugin!(Notepad);

impl ZellijPlugin for Notepad {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        eprintln!("[notepad] load called, requesting permissions");

        // Get notes_dir from configuration, default to /tmp
        self.notes_dir = configuration
            .get("notes_dir")
            .cloned()
            .unwrap_or_else(|| "/tmp/zellij-notes".to_string());
        eprintln!("[notepad] notes_dir: {}", self.notes_dir);

        request_permission(&[
            PermissionType::OpenFiles,
            PermissionType::ChangeApplicationState,
            PermissionType::ReadApplicationState,
        ]);
        subscribe(&[EventType::PermissionRequestResult, EventType::PaneUpdate]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(status) => {
                eprintln!("[notepad] permission result: {:?}", status);
                self.has_permissions = status == PermissionStatus::Granted;
            }
            Event::PaneUpdate(manifest) => {
                // Check if our tracked pane still exists
                if let Some(id) = self.notepad_pane_id {
                    let exists = manifest
                        .panes
                        .values()
                        .flatten()
                        .any(|p| !p.is_plugin && p.id == id);
                    if !exists {
                        self.notepad_pane_id = None;
                    }
                }

                // If we just spawned a pane, find and rename it
                if self.waiting_for_pane {
                    if let Some(pane) = manifest
                        .panes
                        .values()
                        .flatten()
                        .find(|p| !p.is_plugin && p.is_floating && p.title.ends_with(".md"))
                    {
                        self.notepad_pane_id = Some(pane.id);
                        self.waiting_for_pane = false;
                        rename_terminal_pane(pane.id, TITLE);
                    }
                }
            }
            _ => {}
        }
        false
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        eprintln!("[notepad] pipe called: name={}, has_permissions={}", pipe_message.name, self.has_permissions);
        if pipe_message.name == "toggle" {
            eprintln!("[notepad] toggling notepad (bypassing permission check for debug)");
            self.toggle_notepad();
        }
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {}
}

impl Notepad {
    fn toggle_notepad(&mut self) {
        if let Some(id) = self.notepad_pane_id {
            focus_terminal_pane(id, true);
        } else {
            self.spawn_notepad();
        }
    }

    fn spawn_notepad(&mut self) {
        // Generate timestamp for filename
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("System time before UNIX epoch")
            .as_secs();

        let (year, month, day, hours, mins, secs) = Self::timestamp_to_datetime(now);

        let filename = format!(
            "{:04}-{:02}-{:02}T{:02}-{:02}-{:02}.md",
            year, month, day, hours, mins, secs
        );

        let notepad_path = PathBuf::from(&self.notes_dir).join(&filename);
        eprintln!("[notepad] spawning notepad at: {:?}", notepad_path);

        let mut coords = FloatingPaneCoordinates::default()
            .with_x_percent(X)
            .with_y_percent(Y)
            .with_width_percent(WIDTH)
            .with_height_percent(HEIGHT);
        coords.pinned = Some(true);

        let file = FileToOpen::new(notepad_path);
        open_file_floating(file, Some(coords), BTreeMap::new());
        self.waiting_for_pane = true;
    }

    /// Convert Unix timestamp to (year, month, day, hour, minute, second)
    fn timestamp_to_datetime(timestamp: u64) -> (u64, u64, u64, u64, u64, u64) {
        const SECS_PER_DAY: u64 = 86400;
        const SECS_PER_HOUR: u64 = 3600;
        const SECS_PER_MIN: u64 = 60;

        let days = timestamp / SECS_PER_DAY;
        let time_of_day = timestamp % SECS_PER_DAY;

        let hours = time_of_day / SECS_PER_HOUR;
        let mins = (time_of_day % SECS_PER_HOUR) / SECS_PER_MIN;
        let secs = time_of_day % SECS_PER_MIN;

        // Calculate year, month, day from days since epoch
        let (year, month, day) = Self::days_to_date(days);

        (year, month, day, hours, mins, secs)
    }

    /// Convert days since Unix epoch to (year, month, day)
    fn days_to_date(days: u64) -> (u64, u64, u64) {
        let mut remaining_days = days as i64;
        let mut year = 1970i64;

        // Handle years
        loop {
            let days_in_year = if Self::is_leap_year(year) { 366 } else { 365 };
            if remaining_days < days_in_year {
                break;
            }
            remaining_days -= days_in_year;
            year += 1;
        }

        // Days in each month (non-leap year)
        let months = if Self::is_leap_year(year) {
            [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        } else {
            [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
        };

        let mut month = 1u64;
        for &days_in_month in &months {
            if remaining_days < days_in_month {
                break;
            }
            remaining_days -= days_in_month;
            month += 1;
        }

        let day = remaining_days as u64 + 1;

        (year as u64, month, day)
    }

    fn is_leap_year(year: i64) -> bool {
        (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
    }
}
