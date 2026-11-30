#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerSurface {
    pub layer: String,
    pub surface: String,
    pub configured: bool,
    pub acknowledged: bool,
    pub drawn: bool,
    pub closed: bool,
}

pub fn layer_surfaces(log: &str) -> Vec<LayerSurface> {
    let mut surfaces: Vec<LayerSurface> = Vec::new();
    for line in log.lines() {
        if let Some(created) = created(line) {
            surfaces.push(created);
            continue;
        }
        apply(&mut surfaces, line);
    }
    surfaces
}

fn created(line: &str) -> Option<LayerSurface> {
    let arguments = line.split(".get_layer_surface(new id ").nth(1)?;
    let mut parts = arguments.split(", ");
    let layer = object(parts.next()?)?;
    let surface = object(parts.next()?)?;
    Some(LayerSurface {
        layer,
        surface,
        configured: false,
        acknowledged: false,
        drawn: false,
        closed: false,
    })
}

fn apply(surfaces: &mut [LayerSurface], line: &str) {
    let Some(target) = line.split_whitespace().find(|word| word.contains('#')) else {
        return;
    };
    let Some((name, call)) = target.split_once('.') else {
        return;
    };
    let latest = |field: fn(&LayerSurface) -> &str| {
        surfaces.iter().rposition(|surface| field(surface) == name)
    };
    if let Some(index) = latest(|surface| &surface.layer) {
        let surface = &mut surfaces[index];
        match call.split('(').next() {
            Some("configure") => surface.configured = true,
            Some("ack_configure") => surface.acknowledged = true,
            Some("closed") => surface.closed = true,
            _ => {}
        }
        return;
    }
    if call.starts_with("attach(wl_buffer#")
        && let Some(index) = latest(|surface| &surface.surface)
        && surfaces[index].acknowledged
    {
        surfaces[index].drawn = true;
    }
}

fn object(text: &str) -> Option<String> {
    let name = text.trim_end_matches(')');
    name.contains('#').then(|| name.to_owned())
}
