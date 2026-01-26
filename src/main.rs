use std::collections::BTreeMap;
use std::path::PathBuf;
use zellij_tile::prelude::*;

const DEFAULT_TITLE: &str = "Notepad";
const DEFAULT_X: usize = 60;
const DEFAULT_Y: usize = 30;
const DEFAULT_WIDTH: usize = 100;
const DEFAULT_HEIGHT: usize = 100;
const DEFAULT_FILENAME: &str = "{year}-{month}-{day}T{hour}-{min}-{sec}.md";

struct Notepad {
    notepad_pane_id: Option<u32>,
    waiting_for_pane: bool,
    has_permissions: bool,
    title: String,
    x: usize,
    y: usize,
    width: usize,
    height: usize,
    notes_dir: Option<String>,
    filename: String,
    editor: Option<String>,
}

impl Default for Notepad {
    fn default() -> Self {
        Self {
            notepad_pane_id: None,
            waiting_for_pane: false,
            has_permissions: false,
            title: DEFAULT_TITLE.to_string(),
            x: DEFAULT_X,
            y: DEFAULT_Y,
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            notes_dir: None,
            filename: DEFAULT_FILENAME.to_string(),
            editor: None,
        }
    }
}

register_plugin!(Notepad);

impl ZellijPlugin for Notepad {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        if let Some(title) = configuration.get("title") {
            self.title = title.clone();
        }
        if let Some(x) = configuration.get("x").and_then(|v| v.parse().ok()) {
            self.x = x;
        }
        if let Some(y) = configuration.get("y").and_then(|v| v.parse().ok()) {
            self.y = y;
        }
        if let Some(width) = configuration.get("width").and_then(|v| v.parse().ok()) {
            self.width = width;
        }
        if let Some(height) = configuration.get("height").and_then(|v| v.parse().ok()) {
            self.height = height;
        }
        if let Some(notes_dir) = configuration.get("notes_dir") {
            self.notes_dir = Some(notes_dir.clone());
        }
        if let Some(filename) = configuration.get("filename") {
            self.filename = filename.clone();
        }
        if let Some(editor) = configuration.get("editor") {
            self.editor = Some(editor.clone());
        }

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
                // Look for a new floating pane with a .md file (our notepad)
                if self.waiting_for_pane {
                    if let Some(pane) = manifest
                        .panes
                        .values()
                        .flatten()
                        .find(|p| !p.is_plugin && p.is_floating && p.title.ends_with(".md"))
                    {
                        self.notepad_pane_id = Some(pane.id);
                        self.waiting_for_pane = false;
                        rename_terminal_pane(pane.id, &self.title);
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
        // Generate timestamp components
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
        // Approximate date calculation (ignoring leap years for simplicity)
        let years = 1970 + days_since_epoch / 365;
        let day_of_year = days_since_epoch % 365;
        let month = day_of_year / 30 + 1;
        let day = day_of_year % 30 + 1;

        // Apply filename template
        let filename = self
            .filename
            .replace("{year}", &format!("{:04}", years))
            .replace("{month}", &format!("{:02}", month))
            .replace("{day}", &format!("{:02}", day))
            .replace("{hour}", &format!("{:02}", hours))
            .replace("{min}", &format!("{:02}", mins))
            .replace("{sec}", &format!("{:02}", secs));

        // Determine notes directory
        let notes_dir = if let Some(ref dir) = self.notes_dir {
            // Custom notes_dir: expand ~ to $HOME
            if dir.starts_with("~/") {
                let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
                dir.replacen("~", &home, 1)
            } else {
                dir.clone()
            }
        } else {
            // Default: {config_dir}/notes
            let config_dir = std::env::var("ZELLIJ_CONFIG_DIR").ok().unwrap_or_else(|| {
                std::env::var("XDG_CONFIG_HOME")
                    .ok()
                    .map(|xdg| format!("{}/zellij", xdg))
                    .unwrap_or_else(|| {
                        let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
                        format!("{}/.config/zellij", home)
                    })
            });
            format!("{}/notes", config_dir)
        };

        // In WASI, host filesystem is at /host; strip leading / to join properly
        let notes_path = notes_dir.trim_start_matches('/');
        let notepad_path = PathBuf::from("/host").join(notes_path).join(&filename);

        let mut coords = FloatingPaneCoordinates::default()
            .with_x_percent(self.x)
            .with_y_percent(self.y)
            .with_width_percent(self.width)
            .with_height_percent(self.height);
        coords.pinned = Some(true);

        if let Some(ref editor) = self.editor {
            // Custom editor: run through bash with explicit TERM for proper cursor support
            let host_path = format!("/{}/{}", notes_path, filename);
            let cmd = CommandToRun {
                path: PathBuf::from("/bin/bash"),
                args: vec![
                    "-c".to_string(),
                    format!("TERM=xterm-256color {} \"$1\"", editor),
                    "_".to_string(),
                    host_path,
                ],
                cwd: None,
            };
            open_command_pane_floating_near_plugin(cmd, Some(coords), BTreeMap::new());
        } else {
            // Default: use $EDITOR via open_file_floating
            let file = FileToOpen::new(notepad_path);
            open_file_floating(file, Some(coords), BTreeMap::new());
        }
        self.waiting_for_pane = true;
    }
}
