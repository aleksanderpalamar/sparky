use crate::THEME;
use crate::catalog::Context;
use crate::raster_art::SIZES;

const SIZE: u32 = 64;
const MIN_SIZE: u32 = 8;
const MAX_SIZE: u32 = 512;

pub fn index_theme() -> String {
    let mut folders: Vec<String> = Context::ALL
        .iter()
        .map(|context| context.folder().to_owned())
        .collect();
    folders.extend(SIZES.iter().map(|size| fixed_folder(*size)));
    let mut text = format!(
        "[Icon Theme]\nName={THEME}\nInherits=hicolor\nDirectories={}\n",
        folders.join(",")
    );
    for context in Context::ALL {
        text.push_str(&section(context));
    }
    for size in SIZES {
        text.push_str(&format!(
            "\n[{}]\nSize={size}\nType=Fixed\nContext={}\n",
            fixed_folder(size),
            Context::Apps.name()
        ));
    }
    text
}

fn fixed_folder(size: u32) -> String {
    format!("{size}x{size}/apps")
}

fn section(context: Context) -> String {
    format!(
        "\n[{}]\nSize={SIZE}\nMinSize={MIN_SIZE}\nMaxSize={MAX_SIZE}\nType=Scalable\nContext={}\n",
        context.folder(),
        context.name()
    )
}
