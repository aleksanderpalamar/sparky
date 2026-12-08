use super::{components::NOTIFICATIONS, environment::Environment};
use crate::spawn::spawn;

pub fn launch(
    preparation: Vec<String>,
    components: Vec<String>,
    apps: impl IntoIterator<Item = String>,
    environment: &Environment,
) {
    for command in preparation {
        tracing::info!("sessão prepara {command}");
        finish(&command, &[], environment);
    }
    let notifications = components.iter().any(|command| command == NOTIFICATIONS);
    for command in components {
        tracing::info!("sessão abre {command}");
        spawn(&command, environment);
    }
    if notifications {
        wait(environment);
    }
    for command in apps {
        tracing::info!("sessão abre {command}");
        spawn(&command, environment);
    }
}

fn wait(environment: &Environment) {
    finish(NOTIFICATIONS, &["--wait-ready"], environment);
}

fn finish(program: &str, arguments: &[&str], environment: &Environment) {
    let result = std::process::Command::new(program)
        .args(arguments)
        .envs(environment.variables())
        .stdin(std::process::Stdio::null())
        .status();
    match result {
        Ok(status) if status.success() => {}
        Ok(status) => tracing::warn!("{program} terminou com {status}"),
        Err(error) => tracing::warn!("não foi possível executar {program}: {error}"),
    }
}
