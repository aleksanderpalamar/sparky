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
    for line in log.lines().map(|line| line.replace('@', "#")) {
        if let Some(created) = created(&line) {
            surfaces.push(created);
            continue;
        }
        apply(&mut surfaces, &line);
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

#[test]
fn le_o_protocolo_nos_formatos_novo_e_antigo_da_libwayland() {
    let novo = "\
[1.0]  -> zwlr_layer_shell_v1#24.get_layer_surface(new id zwlr_layer_surface_v1#25, wl_surface#23, nil, 2, \"dock\")
[1.1] zwlr_layer_surface_v1#25.configure(7, 200, 40)
[1.2]  -> zwlr_layer_surface_v1#25.ack_configure(7)
[1.3]  -> wl_surface#23.attach(wl_buffer#30, 0, 0)
[1.4] zwlr_layer_surface_v1#25.closed()";
    let antigo = novo.replace('#', "@");
    for log in [novo.to_owned(), antigo] {
        assert_eq!(
            layer_surfaces(&log),
            [LayerSurface {
                layer: "zwlr_layer_surface_v1#25".to_owned(),
                surface: "wl_surface#23".to_owned(),
                configured: true,
                acknowledged: true,
                drawn: true,
                closed: true,
            }]
        );
    }
}
