//! The typefaces of the panel, in the place of egui's own (1.4 MB, most of it
//! emoji that nothing here draws). Two cuts of Google Sans Flex, fully rounded:
//! text is what egui calls proportional, display what it calls monospace.
//! See `tools/fonts.py` for how they are cut and `fonts/OFL.txt` for the licence.

const TEXT: &[u8] = include_bytes!("../fonts/text.ttf");
const DISPLAY: &[u8] = include_bytes!("../fonts/display.ttf");

pub const UBUNTU_LIGHT: &[u8] = TEXT;
pub const HACK_REGULAR: &[u8] = DISPLAY;
pub const NOTO_EMOJI_REGULAR: &[u8] = TEXT;
pub const EMOJI_ICON: &[u8] = TEXT;
