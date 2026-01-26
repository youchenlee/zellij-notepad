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
}

register_plugin!(Notepad);

impl ZellijPlugin for Notepad {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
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
        if pipe_message.name == "toggle" && self.has_permissions {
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
            .unwrap_or_default()
            .as_secs();
        let secs_per_day = 86400;
        let days_since_epoch = now / secs_per_day;
        let secs_today = now % secs_per_day;
        let hours = secs_today / 3600;
        let mins = (secs_today % 3600) / 60;
        let secs = secs_today % 60;
        let years = 1970 + days_since_epoch / 365;
        let day_of_year = days_since_epoch % 365;
        let month = day_of_year / 30 + 1;
        let day = day_of_year % 30 + 1;

        let filename = format!(
            "{:04}-{:02}-{:02}T{:02}-{:02}-{:02}.md",
            years, month, day, hours, mins, secs
        );

        // Get notes directory from ZELLIJ_CONFIG_DIR
        let config_dir = std::env::var("ZELLIJ_CONFIG_DIR").unwrap_or_else(|_| {
            // WASI doesn't have ~ expansion, use HOME or hardcoded fallback
            std::env::var("HOME")
                .map(|h| format!("{}/.config/zellij", h))
                .unwrap_or_else(|_| "/Users/brianle/.config/zellij".into())
        });
        let notes_dir = format!("{}/notes", config_dir);
        let notepad_path = PathBuf::from(&notes_dir).join(&filename);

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
}
