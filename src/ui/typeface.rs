//! The panel's two typefaces, cut from National Park by `tools/fonts.py`. They
//! take the place of what the framework would bring; there is nothing to fall
//! back on, so whatever the panel wants to write has to be in them.

use egui::{Context, FontData, FontDefinitions, FontFamily, FontId, Id};
use std::sync::Arc;

const TEXT: &[u8] = include_bytes!("fonts/text.ttf");
const DISPLAY: &[u8] = include_bytes!("fonts/display.ttf");

pub fn text(size: f32) -> FontId {
    FontId::proportional(size.max(1.0))
}

pub fn display(size: f32) -> FontId {
    FontId::monospace(size.max(1.0))
}

/// Are they in place? If not they are put there, which takes until the next
/// pass over the frame; that one is asked for, and this one may be left blank.
/// Every window has its own egui, so this is about the window, not about us.
pub fn ready(ctx: &Context) -> bool {
    let known = Id::unique("typefaces");
    if ctx.data(|d| d.get_temp::<bool>(known)).unwrap_or(false) {
        return true;
    }
    let mut fonts = FontDefinitions::empty();
    for (family, name, data) in [(FontFamily::Proportional, "text", TEXT), (FontFamily::Monospace, "display", DISPLAY)]
    {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(data)));
        fonts.families.insert(family, vec![name.to_owned()]);
    }
    ctx.set_fonts(fonts);
    ctx.data_mut(|d| d.insert_temp(known, true));
    ctx.request_discard("the typefaces");
    ctx.request_repaint();
    false
}
