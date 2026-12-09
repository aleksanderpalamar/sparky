use super::app::Launch;

pub fn launch(command: &str) -> Launch {
    Launch {
        arguments: vec!["sh".to_owned(), "-c".to_owned(), command.to_owned()],
        terminal: false,
    }
}
