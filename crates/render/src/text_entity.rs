use super::{Bounds2, Builder, Color, Ctx, Drawing, Ink, Rgb, ink};

/// The text style of an entity (Standard defaults when missing).
pub(crate) fn text_style(d: &Drawing, name: &str) -> pilotcad_doc::TextStyle {
    d.text_style(name).cloned().unwrap_or_default()
}

/// The font a text style draws with: its font file (TrueType, or an SHX font found by name),
/// its big font and its vertical flag.
pub fn style_font(ts: &pilotcad_doc::TextStyle) -> pilotcad_fonts::TextFont {
    pilotcad_fonts::TextFont::resolve_style(&ts.font, &ts.big_font, ts.vertical)
}

/// Shape a TEXT / ATTRIB / ATTDEF with its style's font and generation flags.
pub fn place_text_entity(d: &Drawing, t: &pilotcad_doc::Text, value: &str) -> (pilotcad_fonts::Shaped, Bounds2) {
    let (font, params) = text_params(d, t);
    pilotcad_fonts::place(&font, value, &params)
}

/// The dimensions used to display a two-point TEXT, ATTRIB or ATTDEF, for file writers.
pub fn fitted_text_entity(d: &Drawing, t: &pilotcad_doc::Text, value: &str) -> pilotcad_doc::Text {
    let (font, params) = text_params(d, t);
    let fitted = pilotcad_fonts::fit_params(&font, value, &params);
    pilotcad_doc::Text { height: fitted.height, rotation: fitted.rotation, width_factor: fitted.width_factor, ..t.clone() }
}

fn text_params(d: &Drawing, t: &pilotcad_doc::Text) -> (pilotcad_fonts::TextFont, pilotcad_fonts::TextParams) {
    let ts = text_style(d, &t.style);
    let font = style_font(&ts);
    let (h, v) = align(t.halign, t.valign);
    let p = pilotcad_fonts::TextParams {
        insert: t.insert.xy(),
        align_pt: t.align_pt.map(|p| p.xy()),
        height: t.height,
        rotation: t.rotation,
        width_factor: t.width_factor,
        oblique: t.oblique,
        h,
        v,
        backwards: t.backwards,
        upside_down: t.upside_down,
    };
    (font, p)
}

/// Lay out an MTEXT with its style's font.
pub fn layout_mtext_entity(d: &Drawing, t: &pilotcad_doc::MText) -> pilotcad_fonts::MTextLayout {
    let ts = text_style(d, &t.style);
    let params = pilotcad_fonts::MTextParams {
        insert: t.insert.xy(),
        height: t.height,
        width: t.width,
        attach: t.attach,
        rotation: t.rotation,
        line_spacing: t.line_spacing,
        line_spacing_exact: t.line_spacing_exact,
        font: style_font(&ts),
        width_factor: ts.width_factor,
        oblique: ts.oblique,
        columns: t.columns.as_ref().map(|c| pilotcad_fonts::MTextColumnSpec {
            dynamic: c.kind == pilotcad_doc::MTextColumnType::Dynamic,
            count: usize::from(c.count.max(1)),
            gutter: c.gutter,
            height: c.height,
            heights: if c.kind == pilotcad_doc::MTextColumnType::Dynamic && !c.auto_height { c.heights.clone() } else { Vec::new() },
            reversed: c.flow_reversed,
        }),
    };
    pilotcad_fonts::layout_mtext_with(&t.contents, &params)
}

fn mtext_color(c: Option<pilotcad_fonts::MTextColor>, rgb: Ink) -> Ink {
    match c {
        Some(pilotcad_fonts::MTextColor::Aci(i)) => {
            u8::try_from(i).ok().filter(|i| *i > 0).map(|i| ink(Color::Index(i), Color::Index(7), Color::Index(7))).unwrap_or(rgb)
        }
        Some(pilotcad_fonts::MTextColor::Rgb(v)) => {
            Ink { rgb: Rgb(((v >> 16) & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, (v & 0xFF) as u8), aci7: false, aci: 0 }
        }
        None => rgb,
    }
}

pub(crate) fn mtext(b: &mut Builder, ctx: &Ctx, layer: &str, t: &pilotcad_doc::MText, rgb: Ink, lw: f32) {
    let l = layout_mtext_entity(ctx.d, t);
    let layer_name = if layer == "0" { ctx.block_layer.as_deref().unwrap_or("0") } else { layer };
    let layer_color = ctx.layer_color(layer_name).unwrap_or(Color::Index(7));
    if b.opts.fill
        && let Some(bg) = &t.background
        && (bg.mask & 0x03) != 0
        && let Some([p0, p1, p2, p3]) = mtext_bg_quad(ctx.d, t, &l, bg.scale)
    {
        let n = b.list.prims.len();
        let use_mask = (bg.mask & 2) != 0 || bg.color.is_none();
        let fill_ink = match bg.color {
            Some(c) if !use_mask => ink(c, layer_color, ctx.block_color),
            _ => Ink { rgb: Rgb(255, 255, 255), aci7: false, aci: 0 },
        };
        b.tris(ctx, fill_ink, &[p0, p1, p2, p0, p2, p3]);
        if use_mask && let Some(p) = b.list.prims.get_mut(n) {
            p.kind = super::Kind::Mask;
        }
    }
    for p in &l.pieces {
        b.shaped(ctx, mtext_color(p.color, rgb), lw, &p.shaped);
    }
}

fn mtext_bg_quad(d: &Drawing, t: &pilotcad_doc::MText, l: &pilotcad_fonts::MTextLayout, scale: f64) -> Option<[pilotcad_geom::Vec2; 4]> {
    let rot = if t.rotation.is_finite() { t.rotation } else { 0.0 };
    let u_owned;
    let u = if rot == 0.0 {
        l
    } else {
        u_owned = layout_mtext_entity(d, &pilotcad_doc::MText { rotation: 0.0, background: None, ..t.clone() });
        &u_owned
    };
    let mut bounds = u.bounds;
    for q in u.strokes.iter().flatten() {
        if q.is_finite() {
            bounds.add(*q);
        }
    }
    if !(bounds.width().is_finite() && bounds.height().is_finite()) || bounds.width() <= 0.0 || bounds.height() <= 0.0 {
        return None;
    }
    let gap = (scale - 1.0).clamp(0.0, 4.0) * t.height.max(0.0);
    let (lo, hi) = (bounds.min - pilotcad_geom::Vec2::new(gap, gap), bounds.max + pilotcad_geom::Vec2::new(gap, gap));
    let at = t.insert.xy();
    let (x, y) = (pilotcad_geom::Vec2::from_angle(rot), pilotcad_geom::Vec2::from_angle(rot).perp());
    let turn = |p: pilotcad_geom::Vec2| at + x * (p.x - at.x) + y * (p.y - at.y);
    Some([turn(lo), turn(pilotcad_geom::Vec2::new(hi.x, lo.y)), turn(hi), turn(pilotcad_geom::Vec2::new(lo.x, hi.y))])
}

/// A TEXT's justification as the fonts' alignment (used where text is placed outside a build).
pub fn text_align(h: pilotcad_doc::HAlign, v: pilotcad_doc::VAlign) -> (pilotcad_fonts::Align, pilotcad_fonts::VAlign) {
    align(h, v)
}

fn align(h: pilotcad_doc::HAlign, v: pilotcad_doc::VAlign) -> (pilotcad_fonts::Align, pilotcad_fonts::VAlign) {
    use pilotcad_fonts::{Align as A, VAlign as V};
    let ha = match h {
        pilotcad_doc::HAlign::Left => A::Left,
        pilotcad_doc::HAlign::Center => A::Center,
        pilotcad_doc::HAlign::Right => A::Right,
        pilotcad_doc::HAlign::Aligned => A::Aligned,
        pilotcad_doc::HAlign::Middle => A::Middle,
        pilotcad_doc::HAlign::Fit => A::Fit,
    };
    let va = match v {
        pilotcad_doc::VAlign::Baseline => V::Baseline,
        pilotcad_doc::VAlign::Bottom => V::Bottom,
        pilotcad_doc::VAlign::Middle => V::Middle,
        pilotcad_doc::VAlign::Top => V::Top,
    };
    (ha, va)
}
