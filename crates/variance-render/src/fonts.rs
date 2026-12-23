//! The font built into the program.

/// DejaVu Sans 2.37, the last resort of the text on screen and in the exported pictures. It
/// has the arrows, mathematical signs, superscripts and subscripts that other fonts lack, and
/// it is always there, even in a browser, which gives no access to the fonts of the system.
///
/// Its license is in `assets/DejaVuSans-LICENSE.txt`.
pub static DEJAVU_SANS: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");
