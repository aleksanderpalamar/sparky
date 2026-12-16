use sparky_ipc::{WindowInfo, WorkspaceInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strip {
    Shown,
    Hidden,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Monitor {
    pub name: String,
    pub strip: Strip,
}

pub fn monitors(
    names: Vec<String>,
    workspaces: &[WorkspaceInfo],
    windows: &[WindowInfo],
) -> Vec<Monitor> {
    let covered = |name: &str| {
        workspaces
            .iter()
            .filter(|workspace| workspace.monitor == name)
            .any(|workspace| covers(windows, workspace.id))
    };
    names
        .into_iter()
        .map(|name| Monitor {
            strip: match covered(&name) {
                true => Strip::Hidden,
                false => Strip::Shown,
            },
            name,
        })
        .collect()
}

fn covers(windows: &[WindowInfo], workspace: u32) -> bool {
    windows
        .iter()
        .any(|window| window.fullscreen && window.workspace == Some(workspace))
}
