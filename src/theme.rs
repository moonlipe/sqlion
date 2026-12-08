//! Look and feel: palettes, egui visuals, fonts.
use crate::store::UiStyle;
use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Margin, Shadow, Stroke};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,              // window / workspace surface
    pub surface_lowest: Color32,  // recessed inputs, editor, status bar, menu bar
    pub surface_low: Color32,     // sidebar, toolbar strip, modal backdrop body
    pub panel: Color32,           // surface_container: elevated cards, pills, modal chrome
    pub surface_high: Color32,    // secondary buttons, hover, card headers
    pub surface_highest: Color32, // active neutral pills, switch off track
    pub editor: Color32,          // editor + grid background
    pub border: Color32,
    pub text: Color32,
    pub weak: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub err: Color32,
    pub zebra: Color32,
    pub hover: Color32,
    pub grid_line: Color32,
    pub cell_mod: Color32,
    pub cell_new: Color32,
    pub cell_del: Color32,
    pub header: Color32,
    pub number: Color32,
}

/// Look up the color palette for `(dark, style)`.
pub fn pal_for(dark: bool, style: UiStyle) -> Palette {
    let c = |r, g, b| Color32::from_rgb(r, g, b);
    let a = |r, g, b, a| Color32::from_rgba_unmultiplied(r, g, b, a);
    match (dark, style) {
        (true, UiStyle::Modern) => Palette {
            bg: c(17, 19, 25),
            surface_lowest: c(11, 14, 20),
            surface_low: c(25, 28, 34),
            panel: c(29, 32, 38),
            surface_high: c(39, 42, 48),
            surface_highest: c(50, 53, 59),
            editor: c(11, 14, 20),
            border: c(43, 48, 59),
            text: c(225, 226, 235),
            weak: c(140, 145, 158),
            accent: c(91, 156, 255),
            accent_soft: a(91, 156, 255, 52),
            ok: c(52, 211, 153),
            warn: c(240, 168, 48),
            err: c(255, 84, 73),
            zebra: a(255, 255, 255, 7),
            hover: a(255, 255, 255, 18),
            grid_line: a(255, 255, 255, 16),
            cell_mod: a(240, 168, 48, 55),
            cell_new: a(52, 211, 153, 55),
            cell_del: a(255, 84, 73, 55),
            header: c(39, 42, 48),
            number: c(125, 190, 255),
        },
        (false, UiStyle::Modern) => Palette {
            bg: c(249, 249, 255),
            surface_lowest: c(255, 255, 255),
            surface_low: c(242, 243, 252),
            panel: c(236, 237, 246),
            surface_high: c(230, 232, 240),
            surface_highest: c(225, 226, 235),
            editor: c(255, 255, 255),
            border: c(194, 198, 212),
            text: c(25, 28, 34),
            weak: c(80, 86, 100),
            accent: c(0, 93, 184),
            accent_soft: a(91, 156, 255, 44),
            ok: c(21, 154, 98),
            warn: c(195, 125, 0),
            err: c(186, 26, 26),
            zebra: a(20, 30, 60, 8),
            hover: a(20, 30, 60, 16),
            grid_line: a(20, 30, 60, 22),
            cell_mod: a(255, 196, 60, 90),
            cell_new: a(52, 211, 153, 80),
            cell_del: a(235, 80, 80, 70),
            header: c(230, 232, 240),
            number: c(0, 93, 184),
        },
        (true, UiStyle::Aero) => Palette {
            bg: c(8, 20, 37),
            surface_lowest: c(4, 14, 31),
            surface_low: c(13, 26, 46),
            panel: c(20, 35, 58),
            surface_high: c(30, 46, 72),
            surface_highest: c(42, 58, 86),
            editor: c(4, 14, 31),
            border: c(62, 92, 132),
            text: c(220, 232, 252),
            weak: c(142, 160, 186),
            accent: c(47, 164, 255),
            accent_soft: a(47, 164, 255, 68),
            ok: c(52, 211, 153),
            warn: c(240, 168, 48),
            err: c(255, 84, 73),
            zebra: a(155, 202, 255, 10),
            hover: a(47, 164, 255, 32),
            grid_line: a(155, 202, 255, 20),
            cell_mod: a(240, 168, 48, 55),
            cell_new: a(52, 211, 153, 55),
            cell_del: a(255, 84, 73, 55),
            header: c(26, 42, 66),
            number: c(155, 202, 255),
        },
        (false, UiStyle::Aero) => Palette {
            bg: c(210, 232, 252),
            surface_lowest: c(255, 255, 255),
            surface_low: c(222, 238, 254),
            panel: c(240, 247, 255),
            surface_high: c(210, 228, 250),
            surface_highest: c(192, 216, 246),
            editor: c(255, 255, 255),
            border: c(138, 172, 212),
            text: c(17, 28, 45),
            weak: c(58, 70, 86),
            accent: c(0, 98, 160),
            accent_soft: a(47, 164, 255, 64),
            ok: c(16, 168, 118),
            warn: c(205, 122, 0),
            err: c(186, 26, 26),
            zebra: a(17, 50, 95, 9),
            hover: a(47, 164, 255, 28),
            grid_line: a(17, 50, 95, 22),
            cell_mod: a(255, 196, 60, 90),
            cell_new: a(52, 211, 153, 80),
            cell_del: a(235, 80, 80, 70),
            header: c(216, 234, 255),
            number: c(0, 98, 160),
        },
    }
}

#[cfg(test)]
pub fn apply(ctx: &egui::Context, dark: bool, size: f32) {
    apply_style(ctx, dark, UiStyle::Modern, size);
}

pub fn apply_style(ctx: &egui::Context, dark: bool, style: UiStyle, size: f32) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("ui_style"), style));
    let p = pal_for(dark, style);
    let mut v = if dark { egui::Visuals::dark() } else { egui::Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.surface_low;
    v.extreme_bg_color = p.surface_lowest;
    v.text_edit_bg_color = Some(p.surface_lowest);
    v.faint_bg_color = p.zebra;
    v.code_bg_color = p.surface_lowest;
    v.window_stroke = Stroke::new(if style == UiStyle::Aero { 1.5 } else { 1.0 }, if style == UiStyle::Aero { p.accent.gamma_multiply(0.5) } else { p.border });
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(8);
    v.window_shadow = Shadow { offset: [0, 10], blur: 32, spread: 1, color: Color32::from_black_alpha(if dark { 165 } else { 55 }) };
    v.popup_shadow = Shadow { offset: [0, 6], blur: 20, spread: 0, color: Color32::from_black_alpha(if dark { 130 } else { 45 }) };
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0, p.accent);
    v.override_text_color = Some(p.text);
    v.interact_cursor = Some(egui::CursorIcon::PointingHand); // every egui button shows a hand
    let r = CornerRadius::same(6);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.bg_fill = p.panel;
    v.widgets.inactive.weak_bg_fill = p.surface_high;
    v.widgets.inactive.bg_fill = p.surface_high;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.hovered.weak_bg_fill = p.surface_highest;
    v.widgets.hovered.bg_fill = p.surface_highest;
    v.widgets.hovered.bg_stroke = Stroke::new(1.2, p.accent);
    v.widgets.active.weak_bg_fill = p.accent_soft;
    v.widgets.active.bg_fill = p.accent_soft;
    v.widgets.active.bg_stroke = Stroke::new(1.5, p.accent);
    v.widgets.open.weak_bg_fill = p.accent_soft;
    ctx.set_visuals(v);
    ctx.all_styles_mut(|style| {
        use egui::{FontId, TextStyle};
        style.text_styles = [
            (TextStyle::Heading, FontId::new(size + 6.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(size, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(size, FontFamily::Monospace)),
            (TextStyle::Button, FontId::new(size, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(size - 2.5, FontFamily::Proportional)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 6.0);
        style.spacing.button_padding = egui::vec2(10.0, 4.0);
        style.spacing.interact_size.y = 26.0;
        style.spacing.menu_margin = Margin::same(6);
        style.spacing.window_margin = Margin::same(14);
        style.spacing.indent = 14.0;
        style.spacing.scroll.bar_width = 8.0;
        style.spacing.scroll.floating = true;
        style.interaction.tooltip_delay = 0.4;
    });
}

/// Tries a few common system fonts for a cleaner look; falls back to egui's built-in ones.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let sans = [
        "/usr/share/fonts/TTF/Inter-Regular.ttf",
        "/usr/share/fonts/inter/Inter-Regular.otf",
        "/usr/share/fonts/TTF/FiraSans-Regular.ttf",
        "/usr/share/fonts/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/cantarell/Cantarell-VF.otf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
    ];
    let mono = [
        "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
        "/usr/share/fonts/TTF/FiraCode-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    ];
    if let Some((name, data)) = first_font(&sans) {
        fonts.font_data.insert(name.clone(), Arc::new(FontData::from_owned(data)));
        fonts.families.entry(FontFamily::Proportional).or_default().insert(0, name);
    }
    if let Some((name, data)) = first_font(&mono) {
        fonts.font_data.insert(name.clone(), Arc::new(FontData::from_owned(data)));
        fonts.families.entry(FontFamily::Monospace).or_default().insert(0, name);
    }
    ctx.set_fonts(fonts);
}

fn first_font(paths: &[&str]) -> Option<(String, Vec<u8>)> {
    for p in paths {
        if let Ok(d) = std::fs::read(p) {
            return Some((format!("sys:{}", p), d));
        }
    }
    None
}

// ---------------------------------------------------------------- SQL editor colours
/// Categories of the SQL editor highlighting, each with its own colour per theme.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SqlCat {
    Keyword,
    Function,
    Variable,
    VariableBg,
    Str,
    Quoted,
    QuotedKnown,
    Number,
    Comment,
    Table,
    Column,
    Text,
}

impl SqlCat {
    pub const ALL: [SqlCat; 12] = [
        SqlCat::Keyword,
        SqlCat::Function,
        SqlCat::Variable,
        SqlCat::VariableBg,
        SqlCat::Str,
        SqlCat::Quoted,
        SqlCat::QuotedKnown,
        SqlCat::Number,
        SqlCat::Comment,
        SqlCat::Table,
        SqlCat::Column,
        SqlCat::Text,
    ];

    /// stable name used as the key of the saved colours
    pub fn key(self) -> &'static str {
        match self {
            SqlCat::Keyword => "keyword",
            SqlCat::Function => "function",
            SqlCat::Variable => "variable",
            SqlCat::VariableBg => "variable_bg",
            SqlCat::Str => "string",
            SqlCat::Quoted => "quoted",
            SqlCat::QuotedKnown => "quoted_known",
            SqlCat::Number => "number",
            SqlCat::Comment => "comment",
            SqlCat::Table => "table",
            SqlCat::Column => "column",
            SqlCat::Text => "text",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SqlCat::Keyword => "Palavra-chave",
            SqlCat::Function => "Função",
            SqlCat::Variable => "Variável / parâmetro",
            SqlCat::VariableBg => "Fundo de variável em string",
            SqlCat::Str => "String 'aspas simples'",
            SqlCat::Quoted => "\"Aspas duplas\"",
            SqlCat::QuotedKnown => "\"Tabela ou coluna\" entre aspas",
            SqlCat::Number => "Número",
            SqlCat::Comment => "Comentário",
            SqlCat::Table => "Tabela / view",
            SqlCat::Column => "Coluna",
            SqlCat::Text => "Texto comum",
        }
    }
}

/// Colours of the SQL editor, indexed by [`SqlCat`].
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SqlPalette(pub [Color32; 12]);

impl SqlPalette {
    pub fn get(&self, c: SqlCat) -> Color32 {
        self.0[c as usize]
    }
}

pub fn default_sql_palette(dark: bool) -> SqlPalette {
    let c = |r, g, b| Color32::from_rgb(r, g, b);
    let a = |r, g, b, a| Color32::from_rgba_unmultiplied(r, g, b, a);
    // same order as SqlCat::ALL
    SqlPalette(if dark {
        [
            c(86, 156, 214),
            c(220, 220, 170),
            c(255, 121, 198),
            a(255, 121, 198, 40),
            c(206, 145, 120),
            c(240, 170, 60),
            c(90, 190, 235),
            c(181, 206, 168),
            c(106, 153, 85),
            c(184, 160, 214),
            c(80, 200, 195),
            c(212, 212, 212),
        ]
    } else {
        [
            c(0, 0, 192),
            c(121, 94, 38),
            c(190, 0, 120),
            a(190, 0, 120, 30),
            c(42, 120, 42),
            c(190, 110, 0),
            c(0, 120, 175),
            c(160, 80, 0),
            c(110, 130, 110),
            c(125, 90, 165),
            c(0, 135, 135),
            c(30, 30, 30),
        ]
    })
}

/// Default palette of the theme with the user's colours (category key -> RGBA) on top; unknown keys are ignored.
pub fn sql_palette(overrides: &std::collections::BTreeMap<String, [u8; 4]>, dark: bool) -> SqlPalette {
    let mut p = default_sql_palette(dark);
    for cat in SqlCat::ALL {
        if let Some([r, g, b, al]) = overrides.get(cat.key()) {
            p.0[cat as usize] = Color32::from_rgba_unmultiplied(*r, *g, *b, *al);
        }
    }
    p
}

#[cfg(test)]
mod sql_palette_tests {
    use super::*;

    #[test]
    fn default_colours_are_distinct_in_each_theme() {
        for dark in [true, false] {
            let p = default_sql_palette(dark);
            for (i, a) in p.0.iter().enumerate() {
                for b in &p.0[i + 1..] {
                    assert_ne!(a, b, "dark={dark}");
                }
            }
        }
        for (i, c) in SqlCat::ALL.iter().enumerate() {
            assert_eq!(*c as usize, i);
        }
    }

    #[test]
    fn overrides_apply_per_theme_and_ignore_unknown_keys() {
        let mut m = std::collections::BTreeMap::new();
        m.insert("table".to_string(), [0, 255, 0, 255]);
        m.insert("nao_existe".to_string(), [1, 2, 3, 4]);
        let p = sql_palette(&m, true);
        assert_eq!(p.get(SqlCat::Table), Color32::from_rgb(0, 255, 0));
        assert_eq!(p.get(SqlCat::Keyword), default_sql_palette(true).get(SqlCat::Keyword));
        assert_eq!(sql_palette(&Default::default(), false), default_sql_palette(false));
    }

    #[test]
    fn four_theme_palettes_are_distinct() {
        let md = pal_for(true, UiStyle::Modern);
        let ml = pal_for(false, UiStyle::Modern);
        let ad = pal_for(true, UiStyle::Aero);
        let al = pal_for(false, UiStyle::Aero);
        assert_ne!(md.bg, ad.bg);
        assert_ne!(ml.bg, al.bg);
        assert_ne!(md.accent, ad.accent);
        assert_ne!(md.bg, ml.bg);
        assert_ne!(ad.bg, al.bg);
        assert!(al.weak.r() < 80 && al.weak.g() < 90 && al.weak.b() < 100);
        assert_ne!(al.surface_low, Color32::WHITE);
    }
}
