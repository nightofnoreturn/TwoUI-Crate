//! Bundled SVG vector icons rasterized cleanly via `resvg`.

mod svg_paths;

use egui::{
    pos2, vec2, Color32, ColorImage, Context, Id, Pos2, Rect, TextureHandle, TextureOptions, Ui,
    Vec2,
};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};

pub use svg_paths::TwoUiIcon;

const ICON_RASTER_SIZE: u32 = 96;

impl TwoUiIcon {
    /// All built-in icon variants.
    pub const ALL: [Self; svg_paths::ICON_COUNT] = svg_paths::ALL_ICONS;

    /// Returns the variant name of this icon.
    pub const fn name(self) -> &'static str {
        svg_paths::icon_name(self)
    }

    /// Returns `true` if this icon carries baked multi-color styling rather than a tintable monochrome glyph.
    pub const fn is_multicolor(self) -> bool {
        svg_paths::is_multicolor(self)
    }

    /// Returns the raw SVG document for this icon in normalized white foreground.
    pub const fn svg_markup(self) -> &'static str {
        svg_paths::svg_source(self)
    }

    /// Returns the outline variant of this icon when paired, or `self` otherwise.
    pub const fn outlined(self) -> Self {
        svg_paths::outline_variant(self)
    }

    /// Returns the filled variant of this icon when paired, or `self` otherwise.
    pub const fn filled(self) -> Self {
        svg_paths::filled_variant(self)
    }

    /// Returns [`Self::filled`] when `active` is true, or [`Self::outlined`] otherwise.
    pub const fn for_state(self, active: bool) -> Self {
        if active {
            self.filled()
        } else {
            self.outlined()
        }
    }

    /// Returns `true` if this icon has distinct outline and filled state variants.
    pub const fn has_state_variants(self) -> bool {
        self.outlined() as u16 != self.filled() as u16
    }

    /// Paints this icon centered inside `rect` tinted with `color`.
    pub fn paint(&self, ui: &Ui, rect: Rect, color: Color32) {
        if !ui.is_rect_visible(rect) {
            return;
        }
        let side = rect.width().min(rect.height()).max(0.0);
        if side <= 0.0 || color.a() == 0 {
            return;
        }
        let Some(texture) = self.cached_texture(ui.ctx()) else {
            return;
        };
        let square = Rect::from_center_size(rect.center(), Vec2::splat(side));
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let tint = if self.is_multicolor() {
            Color32::from_white_alpha(color.a())
        } else {
            color
        };
        ui.painter().image(texture.id(), square, uv, tint);
    }

    /// Paints the outline or filled variant matching `active`, optionally applying a
    /// mid-transition scale pop when enabled in the theme context.
    pub fn paint_for_state(&self, ui: &Ui, id: Id, rect: Rect, color: Color32, active: bool) {
        let icon = self.for_state(active);
        let pop_enabled = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(Id::unique("twoui_icon_state_pop")))
            .unwrap_or(false);
        let scale = if pop_enabled && self.has_state_variants() {
            let t = ui
                .ctx()
                .animate_bool_with_time(id.with("twoui_ic_st"), active, 0.18);
            1.0 + 0.09 * (t * (1.0 - t) * 4.0)
        } else {
            1.0
        };
        let scaled = Rect::from_center_size(rect.center(), rect.size() * scale);
        icon.paint(ui, scaled, color);
    }

    /// Allocates a `size x size` square and paints the icon centered inside it.
    pub fn show(&self, ui: &mut Ui, size: f32, color: Color32) -> Pos2 {
        let (rect, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
        self.paint(ui, rect, color);
        rect.center()
    }

    fn cached_texture(self, ctx: &Context) -> Option<TextureHandle> {
        let key = Id::unique(("twoui_icon_tex", self));
        if let Some(handle) = ctx.data(|d| d.get_temp::<TextureHandle>(key)) {
            return Some(handle);
        }
        let image = rasterize_svg(self.svg_markup(), ICON_RASTER_SIZE)?;
        let name = format!("twoui_icon_{}", self.name());
        let handle = ctx.load_texture(name, image, TextureOptions::LINEAR);
        ctx.data_mut(|d| {
            d.insert_temp(key, handle.clone());
        });
        Some(handle)
    }
}

/// Rasterizes a square-viewport SVG string into a straight-alpha [`ColorImage`].
pub(crate) fn rasterize_svg(svg: &str, size: u32) -> Option<ColorImage> {
    let opt = Options::default();
    let tree = Tree::from_str(svg, &opt).ok()?;
    let src = tree.size();
    if src.width() <= 0.0 || src.height() <= 0.0 || size == 0 {
        return None;
    }
    let mut pixmap = Pixmap::new(size, size)?;
    let scale_x = size as f32 / src.width();
    let scale_y = size as f32 / src.height();
    resvg::render(
        &tree,
        Transform::from_scale(scale_x, scale_y),
        &mut pixmap.as_mut(),
    );
    let rgba = unpremultiply_rgba(pixmap.data());
    Some(ColorImage::from_rgba_unmultiplied(
        [size as usize, size as usize],
        &rgba,
    ))
}

fn unpremultiply_rgba(premultiplied: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(premultiplied.len());
    for px in premultiplied.chunks_exact(4) {
        let a = px[3];
        match a {
            0 => out.extend_from_slice(&[0, 0, 0, 0]),
            255 => out.extend_from_slice(&[px[0], px[1], px[2], 255]),
            _ => {
                let a16 = u16::from(a);
                let half = a16 / 2;
                let r = ((u16::from(px[0]) * 255 + half) / a16).min(255) as u8;
                let g = ((u16::from(px[1]) * 255 + half) / a16).min(255) as u8;
                let b = ((u16::from(px[2]) * 255 + half) / a16).min(255) as u8;
                out.extend_from_slice(&[r, g, b, a]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_svg_rasterizes_with_visible_pixels() {
        for icon in TwoUiIcon::ALL {
            let image = rasterize_svg(icon.svg_markup(), 32)
                .unwrap_or_else(|| panic!("failed to rasterize {}", icon.name()));
            assert_eq!(
                [image.width(), image.height()],
                [32, 32],
                "unexpected dimensions for {}",
                icon.name()
            );
            let lit_pixels = image
                .as_raw()
                .chunks_exact(4)
                .filter(|px| px[3] > 0)
                .count();
            assert!(
                lit_pixels > 5,
                "{} rasterized with too few visible pixels ({lit_pixels})",
                icon.name()
            );
            assert!(
                lit_pixels < 32 * 32,
                "{} unexpectedly filled the entire canvas",
                icon.name()
            );
        }
    }

    #[test]
    fn search_icon_preserves_hollow_lens_center() {
        let image = rasterize_svg(TwoUiIcon::Search.svg_markup(), 48).expect("search raster");
        let center_alpha = image.as_raw()[(21 * 48 + 21) * 4 + 3];
        assert_eq!(center_alpha, 0, "search lens interior must stay transparent");
    }

    #[test]
    fn state_variants_resolve_cleanly_and_render_distinct_glyphs() {
        for icon in TwoUiIcon::ALL {
            assert_eq!(icon.outlined().outlined(), icon.outlined());
            assert_eq!(icon.filled().filled(), icon.filled());
            assert_eq!(icon.for_state(false), icon.outlined());
            assert_eq!(icon.for_state(true), icon.filled());
            if icon.has_state_variants() {
                assert_ne!(icon.outlined(), icon.filled());
            }
        }

        let core_paired = [
            TwoUiIcon::Info,
            TwoUiIcon::Settings,
            TwoUiIcon::Star,
            TwoUiIcon::Share,
            TwoUiIcon::Delete,
            TwoUiIcon::Edit,
            TwoUiIcon::Copy,
            TwoUiIcon::Apps,
            TwoUiIcon::Location,
            TwoUiIcon::Bell,
            TwoUiIcon::Shield,
            TwoUiIcon::Favorite,
            TwoUiIcon::Sun,
            TwoUiIcon::Moon,
            TwoUiIcon::Calendar,
            TwoUiIcon::Palette,
        ];
        for icon in core_paired {
            assert!(icon.has_state_variants(), "{} must have state variants", icon.name());
            assert_eq!(icon.filled(), icon);
            assert_ne!(icon.outlined(), icon);
            let filled_img = rasterize_svg(icon.filled().svg_markup(), 48)
                .unwrap_or_else(|| panic!("failed to rasterize filled {}", icon.name()));
            let outline_img = rasterize_svg(icon.outlined().svg_markup(), 48)
                .unwrap_or_else(|| panic!("failed to rasterize outline {}", icon.name()));
            let diff_pixels = filled_img
                .as_raw()
                .chunks_exact(4)
                .zip(outline_img.as_raw().chunks_exact(4))
                .filter(|(a, b)| a != b)
                .count();
            assert!(
                diff_pixels > 50,
                "{} filled and outline variants should differ visually ({diff_pixels} pixels)",
                icon.name()
            );
        }

        let star_filled = rasterize_svg(TwoUiIcon::Star.filled().svg_markup(), 48).expect("star filled");
        let star_outline =
            rasterize_svg(TwoUiIcon::Star.outlined().svg_markup(), 48).expect("star outline");
        assert_eq!(star_filled.as_raw()[(24 * 48 + 24) * 4 + 3], 255);
        assert_eq!(star_outline.as_raw()[(24 * 48 + 24) * 4 + 3], 0);

        let share_filled =
            rasterize_svg(TwoUiIcon::Share.filled().svg_markup(), 48).expect("share filled");
        let share_outline =
            rasterize_svg(TwoUiIcon::Share.outlined().svg_markup(), 48).expect("share outline");
        assert_eq!(share_filled.as_raw()[(24 * 48 + 13) * 4 + 3], 255);
        assert_eq!(share_outline.as_raw()[(24 * 48 + 13) * 4 + 3], 0);
    }
}
