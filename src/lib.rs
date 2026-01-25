use std::collections::BTreeMap;
use zellij_tile::prelude::*;

#[derive(Default)]
struct Notepad {
    notepad_pane_id: Option<u32>,
}

register_plugin!(Notepad);

impl ZellijPlugin for Notepad {
    fn load(&mut self, _configuration: BTreeMap<String, String>) {
        request_permission(&[
            PermissionType::RunCommands,
            PermissionType::ChangeApplicationState,
            PermissionType::ReadApplicationState,
        ]);
        subscribe(&[EventType::PaneUpdate]);
        self.spawn_notepad();
        hide_self();
    }

    fn update(&mut self, event: Event) -> bool {
        if let Event::PaneUpdate(pane_manifest) = event {
            if let Some(id) = self.notepad_pane_id {
                let notepad_exists = pane_manifest.panes.values().flatten().any(|p| p.id == id);
                if !notepad_exists {
                    self.notepad_pane_id = None;
                }
            }
        }
        false
    }

    fn pipe(&mut self, pipe_message: PipeMessage) -> bool {
        if pipe_message.name == "toggle" {
            if let Some(id) = self.notepad_pane_id {
                focus_terminal_pane(id, true);
            } else {
                self.spawn_notepad();
            }
        }
        false
    }

    fn render(&mut self, _rows: usize, _cols: usize) {}
}

impl Notepad {
    fn spawn_notepad(&mut self) {
        let cmd = CommandToRun {
            path: "vimput".into(),
            args: vec![],
            cwd: None,
        };

        let mut coords = FloatingPaneCoordinates::default()
            .with_x_percent(60)
            .with_y_percent(30)
            .with_width_percent(100)
            .with_height_percent(100);
        coords.pinned = Some(true);

        let mut context = BTreeMap::new();
        context.insert("name".to_string(), "Notepad".to_string());

        open_command_pane_floating(cmd, Some(coords), context);

        // Note: We can't get the pane ID synchronously. The PaneUpdate event
        // will fire, but we'd need to match by name which is fragile.
        // For now, LaunchOrFocusPlugin handles the "don't spawn duplicates" behavior.
    }
}
