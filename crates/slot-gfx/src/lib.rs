macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod bezel;
mod draw;
mod external;
mod fbdev;
mod fbo;
mod ghost;
mod gl;
mod grade;
#[cfg(target_os = "macos")]
mod headless;
#[cfg(not(target_os = "macos"))]
#[path = "headless_stub.rs"]
mod headless;
#[cfg(feature = "host")]
mod host;
mod layout;
mod lcd3x;
mod overlay;
mod pipeline;
mod placement;
mod power;
mod quad;
mod shaders;
mod surface;

pub use bezel::{framed, hole};
pub use draw::{paper_bounds, paper_flap_shows, Draw, TexId};
pub use external::{load_shader, ShaderFrame, ShaderSource};
pub use fbdev::{egl_error, panel_mode, panel_size, FbdevSurface};
pub use fbo::{canvas_size, Compositor, BACKDROP};
pub use ghost::{FrameBlend, Lcd};
pub use grade::{
    blue_light_gain, contrast_boost, dim_gain, saturation_boost, BLUE_LIGHT_MAX, CONTRAST_MAX,
    SATURATION_MAX,
};
pub use headless::HeadlessSurface;
#[cfg(feature = "host")]
pub use host::HostSurface;
pub use layout::Canvas;
pub use lcd3x::{lcd3x_factors, lcd3x_mask};
pub use overlay::{Overlay, OverlayPass};
pub use pipeline::{SRC_H, SRC_W, WHOLE_TEXTURE};
pub use placement::{game_size, GameSize, Sizing};
pub use power::{screen_brightness, screen_rect_above, screen_scale, screen_width, DEFAULT_HEIGHT};
pub use surface::{
    blit_panel_rect, blit_rect, blit_rect_fit, fit_rect, fit_scale, GfxError, Surface,
    DEFAULT_PANEL, DEFAULT_PANEL_H, DEFAULT_PANEL_W, PANEL_H, PANEL_W,
};
