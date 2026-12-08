use crate::THEME;
use crate::catalog::Context;

const SIZE: u32 = 64;
const MIN_SIZE: u32 = 8;
const MAX_SIZE: u32 = 512;

pub fn index_theme() -> String {
    let folders: Vec<&str> = Context::ALL
        .iter()
        .map(|context| context.folder())
        .collect();
    let mut text = format!(
        "[Icon Theme]\nName={THEME}\nInherits=hicolor\nDirectories={}\n",
        folders.join(",")
    );
    for context in Context::ALL {
        text.push_str(&section(context));
    }
    text
}

fn section(context: Context) -> String {
    format!(
        "\n[{}]\nSize={SIZE}\nMinSize={MIN_SIZE}\nMaxSize={MAX_SIZE}\nType=Scalable\nContext={}\n",
        context.folder(),
        context.name()
    )
}
