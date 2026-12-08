//! Vector icons drawn with the painter (no emoji / icon fonts needed) and the Stitch UI component kit.
use crate::store::UiStyle;
use crate::theme::{pal_for, Palette};
use egui::{pos2, vec2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui};

/// Active visual preset stored on the egui context by `theme::apply_style`.
pub fn ui_style(ui: &Ui) -> UiStyle {
    ui.ctx().data(|d| d.get_temp::<UiStyle>(egui::Id::new("ui_style")).unwrap_or(UiStyle::Modern))
}

/// Active palette matching both dark mode and the current `UiStyle`.
pub fn current_pal(ui: &Ui) -> Palette {
    pal_for(ui.visuals().dark_mode, ui_style(ui))
}

/// Paints a 4-stop Windows 7 / Frutiger Aero 50%-split vertical gradient mesh inside `rect` (inset by 1px to sit inside rounded borders).
pub fn paint_vgrad_split(pt: &Painter, rect: Rect, c0: Color32, c49: Color32, c50: Color32, c100: Color32) {
    let r = rect.shrink(1.0);
    if r.width() <= 0.0 || r.height() <= 0.0 {
        return;
    }
    let ym = r.top() + r.height() * 0.49;
    let ym2 = r.top() + r.height() * 0.51;
    let mut mesh = egui::Mesh::default();
    let v = [
        (pos2(r.left(), r.top()), c0),
        (pos2(r.right(), r.top()), c0),
        (pos2(r.left(), ym), c49),
        (pos2(r.right(), ym), c49),
        (pos2(r.left(), ym2), c50),
        (pos2(r.right(), ym2), c50),
        (pos2(r.left(), r.bottom()), c100),
        (pos2(r.right(), r.bottom()), c100),
    ];
    for (pos, color) in v {
        mesh.colored_vertex(pos, color);
    }
    for base in [0u32, 2, 4] {
        mesh.add_triangle(base, base + 1, base + 2);
        mesh.add_triangle(base + 1, base + 3, base + 2);
    }
    pt.add(Shape::mesh(mesh));
}

/// Paints the Frutiger Aero aurora stage glow orbs behind panels when `UiStyle::Aero` is active.
pub fn paint_aero_stage(pt: &Painter, rect: Rect, dark: bool) {
    let orbs: [(f32, f32, f32, Color32); 3] = if dark {
        [
            (0.14, 0.16, 260.0, Color32::from_rgba_unmultiplied(47, 164, 255, 22)),
            (0.86, 0.18, 240.0, Color32::from_rgba_unmultiplied(16, 185, 129, 16)),
            (0.76, 0.85, 250.0, Color32::from_rgba_unmultiplied(240, 168, 48, 14)),
        ]
    } else {
        [
            (0.12, 0.18, 260.0, Color32::from_rgba_unmultiplied(0, 180, 255, 28)),
            (0.86, 0.14, 240.0, Color32::from_rgba_unmultiplied(52, 211, 153, 22)),
            (0.74, 0.84, 250.0, Color32::from_rgba_unmultiplied(240, 168, 48, 18)),
        ]
    };
    for (fx, fy, rad, col) in orbs {
        let center = pos2(rect.left() + rect.width() * fx, rect.top() + rect.height() * fy);
        for step in (1..=4).rev() {
            let t = step as f32 / 4.0;
            pt.circle_filled(center, rad * t, col.gamma_multiply(0.35 * (1.2 - t * 0.6)));
        }
    }
}

/// Stitch `.aero-glass-pill` toolbar group container.
pub fn glass_pill(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    let pl = current_pal(ui);
    let aero = ui_style(ui) == UiStyle::Aero;
    let dark = ui.visuals().dark_mode;
    let fill = if aero {
        if dark { Color32::from_rgba_unmultiplied(16, 33, 58, 225) } else { Color32::from_rgba_unmultiplied(240, 247, 255, 240) }
    } else {
        pl.panel
    };
    let border = if aero {
        if dark { Color32::from_rgba_unmultiplied(125, 180, 240, 110) } else { Color32::from_rgba_unmultiplied(124, 162, 208, 200) }
    } else {
        pl.border
    };
    let resp = egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::symmetric(5, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                add_contents(ui);
            });
        });
    if aero {
        let r = resp.response.rect;
        let top_gloss = Rect::from_min_max(pos2(r.left() + 1.0, r.top() + 1.0), pos2(r.right() - 1.0, r.center().y));
        ui.painter().rect_filled(top_gloss, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, Color32::from_rgba_unmultiplied(255, 255, 255, if dark { 20 } else { 72 }));
        let spec = Color32::from_rgba_unmultiplied(255, 255, 255, if dark { 75 } else { 205 });
        ui.painter().line_segment([pos2(r.left() + 6.0, r.top() + 1.0), pos2(r.right() - 6.0, r.top() + 1.0)], Stroke::new(1.0, spec));
    }
}

/// Recessed segmented-control track (`surface_lowest` + 1px border).
pub fn seg_track(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui)) {
    let pl = current_pal(ui);
    egui::Frame::new()
        .fill(pl.surface_lowest)
        .stroke(Stroke::new(1.0, pl.border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::same(2))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                add_contents(ui);
            });
        });
}

/// Segment pill inside `seg_track` (optional custom active tint such as `pl.warn` for Manual/Production).
pub fn seg_item(ui: &mut Ui, text: &str, active: bool, active_color: Option<Color32>) -> Response {
    let pl = current_pal(ui);
    let aero = ui_style(ui) == UiStyle::Aero;
    let font = egui::TextStyle::Small.resolve(ui.style());
    let g = ui.painter().layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER);
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 18.0, 22.0), Sense::click());
    let pt = ui.painter();
    let col = active_color.unwrap_or(pl.accent);
    if active {
        pt.rect_filled(rect, CornerRadius::same(4), col.gamma_multiply(0.22));
        if aero {
            let top = Rect::from_min_max(rect.min, pos2(rect.right(), rect.center().y));
            pt.rect_filled(top, CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }, Color32::from_rgba_unmultiplied(255, 255, 255, 32));
        }
        pt.rect_stroke(rect, CornerRadius::same(4), Stroke::new(1.0, col.gamma_multiply(0.65)), StrokeKind::Inside);
    } else if resp.hovered() {
        pt.rect_filled(rect, CornerRadius::same(4), pl.hover);
    }
    let fg = if active { col } else if resp.hovered() { pl.text } else { pl.weak };
    pt.galley(pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5), g, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Stitch secondary button (`surface_high` + `1px border`).
pub fn secondary_btn(ui: &mut Ui, text: &str) -> Response {
    let pl = current_pal(ui);
    let aero = ui_style(ui) == UiStyle::Aero;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let g = ui.painter().layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER);
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 24.0, 30.0), Sense::click());
    let pt = ui.painter();
    let bg = if resp.hovered() { pl.surface_highest } else { pl.surface_high };
    pt.rect_filled(rect, CornerRadius::same(6), bg);
    if aero {
        let top = Rect::from_min_max(rect.min, pos2(rect.right(), rect.center().y));
        pt.rect_filled(top, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, Color32::from_rgba_unmultiplied(255, 255, 255, if ui.visuals().dark_mode { 22 } else { 110 }));
    }
    pt.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, if resp.hovered() { pl.accent } else { pl.border }), StrokeKind::Inside);
    pt.galley(pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5), g, pl.text);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Stitch rounded pill toggle switch (`42x22`).
pub fn toggle_switch(ui: &mut Ui, on: &mut bool) -> Response {
    let pl = current_pal(ui);
    let aero = ui_style(ui) == UiStyle::Aero;
    let (rect, mut resp) = ui.allocate_exact_size(vec2(42.0, 22.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool(resp.id, *on);
    let pt = ui.painter();
    let track_bg = if *on { pl.accent } else { pl.surface_highest };
    pt.rect_filled(rect, CornerRadius::same(11), track_bg);
    if aero && *on {
        let top = Rect::from_min_max(rect.min, pos2(rect.right(), rect.center().y));
        pt.rect_filled(top, CornerRadius { nw: 11, ne: 11, sw: 0, se: 0 }, Color32::from_rgba_unmultiplied(255, 255, 255, 55));
    }
    pt.rect_stroke(rect, CornerRadius::same(11), Stroke::new(1.0, if *on { pl.accent } else { pl.border }), StrokeKind::Inside);
    let cx = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
    let thumb_col = if *on { Color32::WHITE } else { pl.weak };
    pt.circle_filled(pos2(cx, rect.center().y), 8.0, thumb_col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Stitch horizontal top tab with bottom `2.5px` accent underline when active.
pub fn underline_tab(ui: &mut Ui, icon: Icon, text: &str, active: bool) -> Response {
    let pl = current_pal(ui);
    let isz = icon_size(ui) - 1.0;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let g = ui.painter().layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER);
    let w = 14.0 * 2.0 + isz + 7.0 + g.size().x;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    let pt = ui.painter();
    if resp.hovered() && !active {
        pt.rect_filled(rect, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, pl.hover);
    }
    let fg = if active { pl.text } else if resp.hovered() { pl.text } else { pl.weak };
    let ic = if active { pl.accent } else { fg };
    let irect = Rect::from_min_size(pos2(rect.left() + 14.0, rect.center().y - isz * 0.5), vec2(isz, isz));
    paint(pt, irect, icon, ic);
    pt.galley(pos2(irect.right() + 7.0, rect.center().y - g.size().y * 0.5), g, fg);
    if active {
        let bar = Rect::from_min_max(pos2(rect.left() + 4.0, rect.bottom() - 2.5), pos2(rect.right() - 4.0, rect.bottom()));
        pt.rect_filled(bar, CornerRadius::same(1), pl.accent);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Stitch 2-column selectable Aesthetic Preset card (`Modern Clean` vs `Glass / Frutiger Aero`).
pub fn preset_card(ui: &mut Ui, title: &str, desc: &str, selected: bool, aero_preview: bool, width: f32) -> Response {
    let pl = current_pal(ui);
    let fill = if selected { pl.surface_high } else { pl.surface_low };
    let border = if selected { Stroke::new(2.0, pl.accent) } else { Stroke::new(1.0, pl.border) };
    let inner = egui::Frame::new()
        .fill(fill)
        .stroke(border)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
        .show(ui, |ui| {
            ui.set_width((width - 28.0).max(160.0));
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).strong().color(pl.text));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (cr, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                    if selected {
                        ui.painter().circle_filled(cr.center(), 7.5, pl.accent);
                        paint(ui.painter(), cr.shrink(3.0), Icon::Check, Color32::WHITE);
                    } else {
                        ui.painter().circle_stroke(cr.center(), 7.0, Stroke::new(1.3, pl.weak));
                    }
                });
            });
            ui.add_space(4.0);
            // Mini visual preview swatch bar
            let (sw, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
            if aero_preview {
                paint_vgrad_split(
                    ui.painter(),
                    sw,
                    Color32::from_rgb(152, 217, 255),
                    Color32::from_rgb(79, 180, 255),
                    Color32::from_rgb(36, 138, 235),
                    Color32::from_rgb(72, 175, 255),
                );
                ui.painter().rect_stroke(sw, CornerRadius::same(4), Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 140)), StrokeKind::Inside);
            } else {
                ui.painter().rect_filled(sw, CornerRadius::same(4), pl.surface_lowest);
                let pill = Rect::from_min_size(pos2(sw.left() + 4.0, sw.top() + 3.0), vec2(44.0, 12.0));
                ui.painter().rect_filled(pill, CornerRadius::same(3), Color32::from_rgb(91, 156, 255));
                let pill2 = Rect::from_min_size(pos2(sw.left() + 54.0, sw.top() + 3.0), vec2(32.0, 12.0));
                ui.painter().rect_filled(pill2, CornerRadius::same(3), Color32::from_rgb(240, 168, 48));
                ui.painter().rect_stroke(sw, CornerRadius::same(4), Stroke::new(1.0, pl.border), StrokeKind::Inside);
            }
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(desc).small().color(pl.weak)).wrap());
        });
    let resp = ui.interact(inner.response.rect, ui.id().with(title), Sense::click());
    if resp.hovered() && !selected {
        ui.painter().rect_stroke(inner.response.rect, CornerRadius::same(10), Stroke::new(1.2, pl.accent.gamma_multiply(0.6)), StrokeKind::Inside);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Selectable tile for Database Engine (`New Connection`) and Output Format (`Export Data`).
pub fn selectable_tile(ui: &mut Ui, badge: Option<&crate::db::BadgeStyle>, icon: Option<Icon>, label: &str, selected: bool, size: egui::Vec2) -> Response {
    let pl = current_pal(ui);
    let aero = ui_style(ui) == UiStyle::Aero;
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let pt = ui.painter();
    let fill = if selected {
        pl.accent.gamma_multiply(0.18)
    } else if resp.hovered() {
        pl.surface_high
    } else {
        pl.surface_low
    };
    pt.rect_filled(rect, CornerRadius::same(7), fill);
    if aero && selected {
        let top = Rect::from_min_max(rect.min, pos2(rect.right(), rect.center().y));
        pt.rect_filled(top, CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, Color32::from_rgba_unmultiplied(255, 255, 255, 34));
    }
    let stroke = if selected {
        Stroke::new(2.0, pl.accent)
    } else if resp.hovered() {
        Stroke::new(1.0, pl.accent.gamma_multiply(0.6))
    } else {
        Stroke::new(1.0, pl.border)
    };
    pt.rect_stroke(rect, CornerRadius::same(7), stroke, StrokeKind::Inside);
    let font = egui::TextStyle::Small.resolve(ui.style());
    let g = pt.layout_no_wrap(label.to_string(), font, Color32::PLACEHOLDER);
    if let Some(bs) = badge {
        let br = Rect::from_center_size(pos2(rect.center().x, rect.top() + 15.0), vec2(28.0, 17.0));
        conn_badge(pt, br, bs);
        pt.galley(pos2(rect.center().x - g.size().x * 0.5, rect.bottom() - g.size().y - 6.0), g, if selected { pl.text } else { pl.weak });
    } else if let Some(ic) = icon {
        let isz = 14.0;
        let total_w = isz + 6.0 + g.size().x;
        let x0 = rect.center().x - total_w * 0.5;
        paint(pt, Rect::from_min_size(pos2(x0, rect.center().y - isz * 0.5), vec2(isz, isz)), ic, if selected { pl.accent } else { pl.weak });
        pt.galley(pos2(x0 + isz + 6.0, rect.center().y - g.size().y * 0.5), g, if selected { pl.text } else { pl.weak });
    } else {
        pt.galley(pos2(rect.center().x - g.size().x * 0.5, rect.center().y - g.size().y * 0.5), g, if selected { pl.text } else { pl.weak });
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Stitch setting row inside a section card: bold label + muted description on left, right-aligned control on right.
pub fn setting_row(ui: &mut Ui, title: &str, desc: &str, divider: bool, add_control: impl FnOnce(&mut Ui)) {
    let pl = current_pal(ui);
    if divider {
        ui.add_space(4.0);
        let r = ui.available_rect_before_wrap();
        ui.painter().line_segment([pos2(r.left(), r.top()), pos2(r.right(), r.top())], Stroke::new(1.0, pl.border.gamma_multiply(0.55)));
        ui.add_space(6.0);
    }
    ui.horizontal(|ui| {
        let avail = ui.available_width();
        let left_w = (avail * 0.58).max(160.0);
        ui.vertical(|ui| {
            ui.set_max_width(left_w);
            ui.label(RichText::new(title).strong().color(pl.text));
            if !desc.is_empty() {
                ui.add(egui::Label::new(RichText::new(desc).small().color(pl.weak)).wrap());
            }
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            add_control(ui);
        });
    });
}

/// Elevated Stitch section card with header title, optional right subtitle, bottom header divider, and Aero liquid-glass specular edge.
pub fn section_card_header(ui: &mut Ui, title: &str, subtitle: &str, add_contents: impl FnOnce(&mut Ui)) {
    let pl = current_pal(ui);
    let aero = ui_style(ui) == UiStyle::Aero;
    let dark = ui.visuals().dark_mode;
    let border = if aero {
        if dark { Color32::from_rgba_unmultiplied(155, 202, 255, 78) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 215) }
    } else {
        pl.border
    };
    let resp = egui::Frame::new()
        .fill(pl.panel)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(title).size(14.5).strong().color(pl.text));
                    if !subtitle.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(subtitle).small().color(pl.weak));
                        });
                    }
                });
                ui.add_space(4.0);
                let r = ui.available_rect_before_wrap();
                ui.painter().line_segment([pos2(r.left(), r.top()), pos2(r.right(), r.top())], Stroke::new(1.0, pl.border.gamma_multiply(0.7)));
                ui.add_space(8.0);
            }
            add_contents(ui);
        });
    if aero {
        let r = resp.response.rect;
        let highlight = Color32::from_rgba_unmultiplied(255, 255, 255, if dark { 55 } else { 210 });
        ui.painter().line_segment([pos2(r.left() + 10.0, r.top() + 1.0), pos2(r.right() - 10.0, r.top() + 1.0)], Stroke::new(1.0, highlight));
    }
}

/// Section card container used across Preferences, Connection, Export and other dialogs.
pub fn section_card(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    section_card_header(ui, title, "", add_contents);
}

/// Stitch modal footer bar with hint/status on left, action buttons on right, and a subtle corner resize grip.
pub fn modal_footer(ui: &mut Ui, hint: &str, add_right_buttons: impl FnOnce(&mut Ui)) {
    let pl = current_pal(ui);
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(pl.panel)
        .stroke(Stroke::new(1.0, pl.border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Subtle resize grip cue at far right
                let (gr, _) = ui.allocate_exact_size(vec2(10.0, 14.0), Sense::hover());
                let pt = ui.painter();
                for d in [3.0f32, 7.0] {
                    pt.line_segment([pos2(gr.right() - d, gr.bottom()), pos2(gr.right(), gr.bottom() - d)], Stroke::new(1.2, pl.weak.gamma_multiply(0.75)));
                }
                ui.add_space(4.0);
                add_right_buttons(ui);
                let rem_w = ui.available_width();
                if !hint.is_empty() && rem_w > 24.0 {
                    ui.allocate_ui_with_layout(vec2(rem_w, 18.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(RichText::new(hint).small().color(pl.weak)).truncate());
                    });
                }
            });
        });
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Table,
    View,
    Database,
    Key,
    Link,
    Play,
    PlayAll,
    Plus,
    Check,
    Cross,
    Save,
    Undo,
    Refresh,
    Export,
    Search,
    Script,
    Plan,
    Format,
    Folder,
    Diagram,
    Filter,
    Copy,
    Grid,
    Text,
    Record,
    Plug,
    Trash,
    Column,
    Home,
    Lock,
    Settings,
    Panel,
    Null,
    Sun,
    Moon,
    Func,
    Proc,
    Bolt,
    Seq,
    Clock,
    User,
    Type,
    Puzzle,
    Index,
}

fn p(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.left() + r.width() * x, r.top() + r.height() * y)
}

#[allow(clippy::too_many_arguments)]
fn arc(r: Rect, cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32, n: usize) -> Vec<Pos2> {
    (0..=n)
        .map(|i| {
            let t = a0 + (a1 - a0) * i as f32 / n as f32;
            p(r, cx + rx * t.cos(), cy + ry * t.sin())
        })
        .collect()
}

pub fn paint(pt: &Painter, r: Rect, icon: Icon, col: Color32) {
    let s = Stroke::new(1.4, col);
    let line = |pts: Vec<Pos2>| pt.add(Shape::line(pts, s));
    let fill = |pts: Vec<Pos2>| pt.add(Shape::convex_polygon(pts, col, Stroke::NONE));
    let soft = col.gamma_multiply(0.35);
    let rect_o = |a: Rect, rad: u8| pt.rect_stroke(a, CornerRadius::same(rad), s, StrokeKind::Inside);
    let sub = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(p(r, x0, y0), p(r, x1, y1));
    use std::f32::consts::PI;
    match icon {
        Icon::Table => {
            pt.rect_filled(sub(0.1, 0.15, 0.9, 0.4), CornerRadius { nw: 2, ne: 2, sw: 0, se: 0 }, soft);
            rect_o(sub(0.1, 0.15, 0.9, 0.85), 2);
            line(vec![p(r, 0.1, 0.4), p(r, 0.9, 0.4)]);
            line(vec![p(r, 0.1, 0.62), p(r, 0.9, 0.62)]);
            line(vec![p(r, 0.42, 0.4), p(r, 0.42, 0.85)]);
        }
        Icon::View => {
            let mut top = arc(r, 0.5, 0.75, 0.46, 0.5, -PI * 0.84, -PI * 0.16, 14);
            let bot = arc(r, 0.5, 0.25, 0.46, 0.5, PI * 0.16, PI * 0.84, 14);
            top.extend(bot);
            top.push(top[0]);
            line(top);
            pt.circle_filled(p(r, 0.5, 0.5), r.width() * 0.13, col);
        }
        Icon::Database => {
            let mut body = vec![p(r, 0.16, 0.22)];
            body.extend(arc(r, 0.5, 0.78, 0.34, 0.12, PI, 0.0, 10));
            body.push(p(r, 0.84, 0.22));
            line(body);
            line(arc(r, 0.5, 0.22, 0.34, 0.12, 0.0, 2.0 * PI, 16));
            line(arc(r, 0.5, 0.5, 0.34, 0.12, 0.0, PI, 10));
        }
        Icon::Key => {
            line(arc(r, 0.3, 0.5, 0.2, 0.2, 0.0, 2.0 * PI, 14));
            line(vec![p(r, 0.5, 0.5), p(r, 0.92, 0.5)]);
            line(vec![p(r, 0.76, 0.5), p(r, 0.76, 0.72)]);
            line(vec![p(r, 0.9, 0.5), p(r, 0.9, 0.66)]);
        }
        Icon::Link => {
            line(vec![p(r, 0.2, 0.8), p(r, 0.78, 0.22)]);
            line(vec![p(r, 0.42, 0.2), p(r, 0.8, 0.2), p(r, 0.8, 0.58)]);
        }
        Icon::Play => {
            fill(vec![p(r, 0.28, 0.14), p(r, 0.28, 0.86), p(r, 0.86, 0.5)]);
        }
        Icon::PlayAll => {
            fill(vec![p(r, 0.08, 0.2), p(r, 0.08, 0.8), p(r, 0.5, 0.5)]);
            fill(vec![p(r, 0.5, 0.2), p(r, 0.5, 0.8), p(r, 0.92, 0.5)]);
        }
        Icon::Plus => {
            line(vec![p(r, 0.5, 0.18), p(r, 0.5, 0.82)]);
            line(vec![p(r, 0.18, 0.5), p(r, 0.82, 0.5)]);
        }
        Icon::Check => {
            line(vec![p(r, 0.16, 0.54), p(r, 0.4, 0.78), p(r, 0.86, 0.24)]);
        }
        Icon::Cross => {
            line(vec![p(r, 0.24, 0.24), p(r, 0.76, 0.76)]);
            line(vec![p(r, 0.76, 0.24), p(r, 0.24, 0.76)]);
        }
        Icon::Save => {
            rect_o(sub(0.14, 0.14, 0.86, 0.86), 2);
            rect_o(sub(0.3, 0.14, 0.68, 0.38), 0);
            rect_o(sub(0.28, 0.56, 0.72, 0.86), 0);
        }
        Icon::Undo => {
            line(arc(r, 0.5, 0.58, 0.32, 0.3, PI * 1.05, PI * 2.1, 14));
            fill(vec![p(r, 0.1, 0.18), p(r, 0.1, 0.5), p(r, 0.4, 0.4)]);
        }
        Icon::Refresh => {
            line(arc(r, 0.5, 0.5, 0.34, 0.34, -PI * 0.2, PI * 1.35, 18));
            fill(vec![p(r, 0.88, 0.1), p(r, 0.9, 0.46), p(r, 0.58, 0.36)]);
        }
        Icon::Export => {
            line(vec![p(r, 0.14, 0.62), p(r, 0.14, 0.86), p(r, 0.86, 0.86), p(r, 0.86, 0.62)]);
            line(vec![p(r, 0.5, 0.7), p(r, 0.5, 0.14)]);
            line(vec![p(r, 0.3, 0.34), p(r, 0.5, 0.14), p(r, 0.7, 0.34)]);
        }
        Icon::Search => {
            line(arc(r, 0.42, 0.42, 0.28, 0.28, 0.0, 2.0 * PI, 18));
            line(vec![p(r, 0.62, 0.62), p(r, 0.9, 0.9)]);
        }
        Icon::Script => {
            line(vec![p(r, 0.2, 0.1), p(r, 0.62, 0.1), p(r, 0.82, 0.3), p(r, 0.82, 0.9), p(r, 0.2, 0.9), p(r, 0.2, 0.1)]);
            line(vec![p(r, 0.62, 0.1), p(r, 0.62, 0.3), p(r, 0.82, 0.3)]);
            line(vec![p(r, 0.32, 0.5), p(r, 0.7, 0.5)]);
            line(vec![p(r, 0.32, 0.68), p(r, 0.7, 0.68)]);
        }
        Icon::Plan => {
            pt.rect_filled(sub(0.14, 0.5, 0.32, 0.88), 1.0, col);
            pt.rect_filled(sub(0.41, 0.3, 0.59, 0.88), 1.0, col);
            pt.rect_filled(sub(0.68, 0.12, 0.86, 0.88), 1.0, col);
        }
        Icon::Format => {
            for (i, w) in [0.8, 0.55, 0.7, 0.4].iter().enumerate() {
                let y = 0.2 + i as f32 * 0.2;
                line(vec![p(r, 0.12, y), p(r, 0.12 + w, y)]);
            }
        }
        Icon::Folder => {
            line(vec![p(r, 0.1, 0.8), p(r, 0.1, 0.2), p(r, 0.4, 0.2), p(r, 0.5, 0.34), p(r, 0.9, 0.34), p(r, 0.9, 0.8), p(r, 0.1, 0.8)]);
        }
        Icon::Diagram => {
            rect_o(sub(0.08, 0.1, 0.4, 0.38), 1);
            rect_o(sub(0.6, 0.62, 0.92, 0.9), 1);
            rect_o(sub(0.6, 0.1, 0.92, 0.38), 1);
            line(vec![p(r, 0.4, 0.24), p(r, 0.6, 0.24)]);
            line(vec![p(r, 0.24, 0.38), p(r, 0.24, 0.76), p(r, 0.6, 0.76)]);
        }
        Icon::Filter => {
            line(vec![p(r, 0.1, 0.16), p(r, 0.9, 0.16), p(r, 0.58, 0.54), p(r, 0.58, 0.86), p(r, 0.42, 0.76), p(r, 0.42, 0.54), p(r, 0.1, 0.16)]);
        }
        Icon::Copy => {
            rect_o(sub(0.3, 0.3, 0.88, 0.88), 2);
            line(vec![p(r, 0.3, 0.7), p(r, 0.12, 0.7), p(r, 0.12, 0.12), p(r, 0.7, 0.12), p(r, 0.7, 0.3)]);
        }
        Icon::Grid => {
            rect_o(sub(0.1, 0.1, 0.9, 0.9), 2);
            line(vec![p(r, 0.1, 0.37), p(r, 0.9, 0.37)]);
            line(vec![p(r, 0.1, 0.63), p(r, 0.9, 0.63)]);
            line(vec![p(r, 0.37, 0.1), p(r, 0.37, 0.9)]);
            line(vec![p(r, 0.63, 0.1), p(r, 0.63, 0.9)]);
        }
        Icon::Text => {
            for i in 0..4 {
                let y = 0.2 + i as f32 * 0.2;
                line(vec![p(r, 0.12, y), p(r, if i == 3 { 0.5 } else { 0.88 }, y)]);
            }
        }
        Icon::Record => {
            for i in 0..3 {
                let y = 0.22 + i as f32 * 0.28;
                line(vec![p(r, 0.1, y), p(r, 0.34, y)]);
                line(vec![p(r, 0.46, y), p(r, 0.9, y)]);
            }
        }
        Icon::Plug => {
            rect_o(sub(0.28, 0.38, 0.72, 0.7), 3);
            line(vec![p(r, 0.4, 0.38), p(r, 0.4, 0.14)]);
            line(vec![p(r, 0.6, 0.38), p(r, 0.6, 0.14)]);
            line(vec![p(r, 0.5, 0.7), p(r, 0.5, 0.9)]);
        }
        Icon::Trash => {
            line(vec![p(r, 0.12, 0.26), p(r, 0.88, 0.26)]);
            line(vec![p(r, 0.38, 0.26), p(r, 0.38, 0.12), p(r, 0.62, 0.12), p(r, 0.62, 0.26)]);
            line(vec![p(r, 0.2, 0.26), p(r, 0.26, 0.9), p(r, 0.74, 0.9), p(r, 0.8, 0.26)]);
            line(vec![p(r, 0.42, 0.42), p(r, 0.42, 0.74)]);
            line(vec![p(r, 0.58, 0.42), p(r, 0.58, 0.74)]);
        }
        Icon::Column => {
            pt.circle_filled(p(r, 0.5, 0.5), r.width() * 0.12, col);
        }
        Icon::Home => {
            line(vec![p(r, 0.1, 0.5), p(r, 0.5, 0.12), p(r, 0.9, 0.5)]);
            line(vec![p(r, 0.22, 0.44), p(r, 0.22, 0.88), p(r, 0.78, 0.88), p(r, 0.78, 0.44)]);
        }
        Icon::Lock => {
            rect_o(sub(0.22, 0.44, 0.78, 0.88), 2);
            line(arc(r, 0.5, 0.44, 0.2, 0.26, PI, 2.0 * PI, 10));
        }
        Icon::Func => {
            // f(x): a curly bracket pair
            line(vec![p(r, 0.36, 0.14), p(r, 0.26, 0.2), p(r, 0.26, 0.42), p(r, 0.12, 0.5), p(r, 0.26, 0.58), p(r, 0.26, 0.8), p(r, 0.36, 0.86)]);
            line(vec![p(r, 0.64, 0.14), p(r, 0.74, 0.2), p(r, 0.74, 0.42), p(r, 0.88, 0.5), p(r, 0.74, 0.58), p(r, 0.74, 0.8), p(r, 0.64, 0.86)]);
        }
        Icon::Proc => {
            rect_o(sub(0.1, 0.12, 0.9, 0.88), 3);
            fill(vec![p(r, 0.38, 0.3), p(r, 0.38, 0.7), p(r, 0.7, 0.5)]);
        }
        Icon::Bolt => {
            fill(vec![p(r, 0.58, 0.06), p(r, 0.2, 0.56), p(r, 0.46, 0.56), p(r, 0.38, 0.94), p(r, 0.8, 0.4), p(r, 0.54, 0.4)]);
        }
        Icon::Seq => {
            for i in 0..3 {
                let x = 0.18 + i as f32 * 0.28;
                pt.rect_filled(sub(x, 0.62 - i as f32 * 0.2, x + 0.18, 0.86), 1.0, col);
            }
        }
        Icon::Clock => {
            line(arc(r, 0.5, 0.5, 0.38, 0.38, 0.0, 2.0 * PI, 20));
            line(vec![p(r, 0.5, 0.26), p(r, 0.5, 0.5), p(r, 0.68, 0.6)]);
        }
        Icon::User => {
            line(arc(r, 0.5, 0.3, 0.17, 0.17, 0.0, 2.0 * PI, 14));
            line(arc(r, 0.5, 0.92, 0.34, 0.4, PI * 1.12, PI * 1.88, 12));
        }
        Icon::Type => {
            line(vec![p(r, 0.18, 0.2), p(r, 0.82, 0.2)]);
            line(vec![p(r, 0.5, 0.2), p(r, 0.5, 0.84)]);
        }
        Icon::Puzzle => {
            rect_o(sub(0.14, 0.3, 0.86, 0.86), 2);
            rect_o(sub(0.38, 0.12, 0.62, 0.3), 2);
        }
        Icon::Index => {
            line(vec![p(r, 0.14, 0.26), p(r, 0.86, 0.26)]);
            line(vec![p(r, 0.14, 0.5), p(r, 0.66, 0.5)]);
            line(vec![p(r, 0.14, 0.74), p(r, 0.46, 0.74)]);
            fill(vec![p(r, 0.7, 0.62), p(r, 0.9, 0.62), p(r, 0.8, 0.82)]);
        }
        Icon::Sun => {
            line(arc(r, 0.5, 0.5, 0.2, 0.2, 0.0, 2.0 * PI, 14));
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                line(vec![p(r, 0.5 + 0.3 * a.cos(), 0.5 + 0.3 * a.sin()), p(r, 0.5 + 0.42 * a.cos(), 0.5 + 0.42 * a.sin())]);
            }
        }
        Icon::Moon => {
            // crescent: long outer arc, then back along a shorter inner arc
            let mut pts = arc(r, 0.5, 0.5, 0.38, 0.38, -PI / 3.0, -PI * 1.78, 22);
            pts.extend(arc(r, 0.78, 0.46, 0.29, 0.29, 1.54, 4.41, 16));
            pt.add(Shape::line(pts, s));
        }
        Icon::Settings => {
            // three sliders
            for (i, k) in [0.3f32, 0.7, 0.45].iter().enumerate() {
                let y = 0.22 + i as f32 * 0.28;
                line(vec![p(r, 0.1, y), p(r, 0.9, y)]);
                pt.circle_filled(p(r, *k, y), r.width() * 0.12, col);
            }
        }
        Icon::Panel => {
            rect_o(sub(0.1, 0.14, 0.9, 0.86), 2);
            line(vec![p(r, 0.62, 0.14), p(r, 0.62, 0.86)]);
        }
        Icon::Null => {
            line(arc(r, 0.5, 0.5, 0.3, 0.3, 0.0, 2.0 * PI, 16));
            line(vec![p(r, 0.28, 0.72), p(r, 0.72, 0.28)]);
        }
    }
}

pub fn icon_size(ui: &Ui) -> f32 {
    (ui.text_style_height(&egui::TextStyle::Body) + 2.0).max(14.0)
}

/// A small colored badge with two letters, used for the database type.
pub fn badge(pt: &Painter, rect: Rect, text: &str, color: Color32) {
    pt.rect_filled(rect, CornerRadius::same(4), color);
    pt.text(rect.center(), egui::Align2::CENTER_CENTER, text, FontId::proportional(rect.height() * 0.58), contrast(color));
}

/// Text/icon colour that stays readable on `bg`: dark on light fills, white on dark ones.
pub fn contrast(bg: Color32) -> Color32 {
    let lin = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let l = 0.2126 * lin(bg.r()) + 0.7152 * lin(bg.g()) + 0.0722 * lin(bg.b());
    if l > 0.40 {
        Color32::from_rgb(25, 28, 34)
    } else {
        Color32::WHITE
    }
}

/// Icons a connection can use instead of a text label: (stored name, label in the picker).
pub const PICKABLE: &[(&str, Icon)] = &[
    ("database", Icon::Database),
    ("table", Icon::Table),
    ("key", Icon::Key),
    ("script", Icon::Script),
    ("diagram", Icon::Diagram),
    ("bolt", Icon::Bolt),
    ("lock", Icon::Lock),
    ("home", Icon::Home),
    ("puzzle", Icon::Puzzle),
    ("clock", Icon::Clock),
    ("user", Icon::User),
    ("folder", Icon::Folder),
];

pub fn icon_by_name(name: &str) -> Option<Icon> {
    PICKABLE.iter().find(|(n, _)| *n == name).map(|(_, i)| *i)
}

/// A connection badge: a coloured rounded square with a vector icon or a short label.
pub fn conn_badge(pt: &Painter, rect: Rect, style: &crate::db::BadgeStyle) {
    let (r, g, b) = style.color;
    let fill = Color32::from_rgb(r, g, b);
    match style.icon.as_deref().and_then(icon_by_name) {
        Some(icon) => {
            pt.rect_filled(rect, CornerRadius::same(4), fill);
            let side = rect.height() * 0.78;
            paint(pt, Rect::from_center_size(rect.center(), vec2(side, side)), icon, contrast(fill));
        }
        None => badge(pt, rect, &style.label, fill),
    }
}

/// Flat button with an icon and optional text.
pub fn button(ui: &mut Ui, icon: Icon, text: &str) -> Response {
    styled_button(ui, icon, text, false)
}

/// Filled accent button for the primary action.
pub fn primary(ui: &mut Ui, icon: Icon, text: &str) -> Response {
    styled_button(ui, icon, text, true)
}

fn styled_button(ui: &mut Ui, icon: Icon, text: &str, primary: bool) -> Response {
    let pl = current_pal(ui);
    let aero = ui_style(ui) == UiStyle::Aero;
    let enabled = ui.is_enabled();
    let isz = icon_size(ui);
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = if text.is_empty() { None } else { Some(ui.painter().layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER)) };
    let pad = if primary { 11.0 } else { 8.0 };
    let w = pad * 2.0 + isz + galley.as_ref().map(|g| g.size().x + 6.0).unwrap_or(0.0);
    let h = if primary { 30.0 } else { 28.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), if enabled { Sense::click() } else { Sense::hover() });
    let hovered = resp.hovered() && enabled;
    let (bg, fg) = if primary {
        let bg = if hovered { pl.accent.gamma_multiply(1.12) } else { pl.accent };
        let fg = if aero || !ui.visuals().dark_mode { Color32::WHITE } else { Color32::from_rgb(0, 27, 62) };
        (bg, fg)
    } else {
        let dis_fg = Color32::from_rgba_unmultiplied(pl.weak.r(), pl.weak.g(), pl.weak.b(), 175);
        (if hovered { pl.surface_high } else { Color32::TRANSPARENT }, if enabled { pl.text } else { dis_fg })
    };
    let pt = ui.painter();
    if aero && primary && enabled {
        // Outer soft sky glow
        pt.rect_filled(rect.expand(2.0), CornerRadius::same(8), Color32::from_rgba_unmultiplied(47, 164, 255, if hovered { 68 } else { 38 }));
        pt.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(18, 120, 216));
        let (t1, t2, b1, b2) = if hovered {
            (Color32::from_rgb(86, 180, 255), Color32::from_rgb(38, 142, 236), Color32::from_rgb(18, 120, 218), Color32::from_rgb(48, 156, 248))
        } else {
            (Color32::from_rgb(66, 166, 250), Color32::from_rgb(24, 128, 224), Color32::from_rgb(10, 106, 204), Color32::from_rgb(32, 142, 238))
        };
        paint_vgrad_split(pt, rect, t1, t2, b1, b2);
        let edge = if ui.visuals().dark_mode { Color32::from_rgba_unmultiplied(155, 202, 255, 190) } else { Color32::from_rgb(10, 88, 168) };
        pt.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, edge), StrokeKind::Inside);
        pt.line_segment([pos2(rect.left() + 6.0, rect.top() + 1.5), pos2(rect.right() - 6.0, rect.top() + 1.5)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 155)));
    } else {
        pt.rect_filled(rect, CornerRadius::same(6), if enabled || !primary { bg } else { pl.weak.gamma_multiply(0.35) });
    }
    if resp.is_pointer_button_down_on() && enabled {
        pt.rect_filled(rect, CornerRadius::same(6), pl.accent_soft);
    }
    let irect = Rect::from_min_size(pos2(rect.left() + pad, rect.center().y - isz / 2.0), vec2(isz, isz));
    paint(pt, irect, icon, if primary || !enabled { fg } else { icon_color(icon, &pl, fg) });
    if let Some(g) = galley {
        pt.galley(pos2(irect.right() + 6.0, rect.center().y - g.size().y / 2.0), g, fg);
    }
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Gives actions a recognisable tint (green play, red trash...).
pub fn icon_color(icon: Icon, pl: &crate::theme::Palette, fallback: Color32) -> Color32 {
    match icon {
        Icon::Play | Icon::PlayAll | Icon::Check | Icon::Plus => pl.ok,
        Icon::Trash | Icon::Cross => pl.err,
        Icon::Save | Icon::Undo => pl.warn,
        Icon::Key => pl.warn,
        Icon::Table | Icon::View | Icon::Database | Icon::Search | Icon::Refresh | Icon::Export | Icon::Diagram | Icon::Plug => pl.accent,
        _ => fallback,
    }
}

/// Segmented-control style toggle button.
pub fn segment(ui: &mut Ui, icon: Icon, text: &str, active: bool) -> Response {
    let pl = current_pal(ui);
    let aero = ui_style(ui) == UiStyle::Aero;
    let isz = icon_size(ui) - 2.0;
    let font = egui::TextStyle::Button.resolve(ui.style());
    let g = ui.painter().layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER);
    let w = 10.0 * 2.0 + isz + g.size().x + 6.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click());
    let pt = ui.painter();
    let bg = if active { pl.accent_soft } else if resp.hovered() { pl.surface_high } else { Color32::TRANSPARENT };
    pt.rect_filled(rect, CornerRadius::same(6), bg);
    if active {
        if aero {
            let top = Rect::from_min_max(rect.min, pos2(rect.right(), rect.center().y));
            pt.rect_filled(top, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, Color32::from_rgba_unmultiplied(255, 255, 255, 36));
        }
        pt.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, pl.accent), StrokeKind::Inside);
    }
    let col = if active { pl.accent } else { pl.text };
    let irect = Rect::from_min_size(pos2(rect.left() + 10.0, rect.center().y - isz / 2.0), vec2(isz, isz));
    paint(pt, irect, icon, col);
    pt.galley(pos2(irect.right() + 6.0, rect.center().y - g.size().y / 2.0), g, col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A row for the navigator tree: icon + text + optional dim suffix.
pub enum Lead<'a> {
    Icon(Icon, Color32),
    Conn(&'a crate::db::BadgeStyle),
}

pub fn tree_row(ui: &mut Ui, lead: Lead, dot: Option<Color32>, text: RichText, suffix: &str, selected: bool, tint: Option<Color32>) -> Response {
    let pl = current_pal(ui);
    let isz = icon_size(ui) - 1.0;
    let font = egui::TextStyle::Body.resolve(ui.style());
    let g = ui.painter().layout_no_wrap(text.text().to_string(), font.clone(), Color32::PLACEHOLDER);
    let gs = if suffix.is_empty() { None } else { Some(ui.painter().layout_no_wrap(suffix.to_string(), egui::TextStyle::Small.resolve(ui.style()), Color32::PLACEHOLDER)) };
    let w = (isz + 20.0 + g.size().x + gs.as_ref().map(|s| s.size().x + 10.0).unwrap_or(0.0) + 14.0).max(60.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click_and_drag());
    let pt = ui.painter();
    if let Some(t) = tint {
        pt.rect_filled(rect, CornerRadius::same(6), t);
    }
    if selected {
        pt.rect_filled(rect, CornerRadius::same(6), pl.accent.gamma_multiply(0.16));
        pt.rect_stroke(rect, CornerRadius::same(6), Stroke::new(1.0, pl.accent.gamma_multiply(0.45)), StrokeKind::Inside);
    } else if resp.hovered() {
        pt.rect_filled(rect, CornerRadius::same(6), pl.surface_high);
    }
    let mut x0 = rect.left() + 6.0;
    let irect = match lead {
        Lead::Icon(icon, col) => {
            let r = Rect::from_min_size(pos2(x0, rect.center().y - isz / 2.0), vec2(isz, isz));
            paint(pt, r, icon, col);
            r
        }
        Lead::Conn(style) => {
            let r = Rect::from_min_size(pos2(x0, rect.center().y - isz / 2.0), vec2(isz + 8.0, isz));
            conn_badge(pt, r, style);
            r
        }
    };
    x0 = irect.right() + 7.0;
    let tc = if tint.is_some() { Color32::from_rgb(35, 38, 45) } else { pl.text };
    pt.galley(pos2(x0, rect.center().y - g.size().y / 2.0), g.clone(), tc);
    let mut rx = x0 + g.size().x + 8.0;
    if let Some(s) = gs {
        pt.galley(pos2(rx, rect.center().y - s.size().y / 2.0), s.clone(), pl.weak);
        rx += s.size().x + 8.0;
    }
    if let Some(d) = dot {
        pt.circle_filled(pos2(rx + 3.0, rect.center().y), 3.5, d);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// An editor tab; returns (select response, close clicked).
pub fn tab_item(ui: &mut Ui, icon: Icon, title: &str, active: bool, dirty: bool) -> (Response, bool) {
    let pl = current_pal(ui);
    let isz = icon_size(ui) - 1.0;
    let font = egui::TextStyle::Body.resolve(ui.style());
    let g = ui.painter().layout_no_wrap(title.to_string(), font, Color32::PLACEHOLDER);
    let dirty_extra = if dirty { 10.0 } else { 0.0 };
    let w = 12.0 + isz + 6.0 + g.size().x + dirty_extra + 10.0 + 16.0 + 8.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 32.0), Sense::click());
    let close_rect = Rect::from_center_size(pos2(rect.right() - 14.0, rect.center().y), vec2(16.0, 16.0));
    let close_resp = ui.interact(close_rect, resp.id.with("close"), Sense::click());
    let pt = ui.painter();
    let cr = CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 };
    let bg = if active { pl.surface_lowest } else if resp.hovered() { pl.panel } else { Color32::TRANSPARENT };
    pt.rect_filled(rect, cr, bg);
    if active {
        pt.line_segment([rect.left_bottom(), rect.left_top()], Stroke::new(1.0, pl.border));
        pt.line_segment([rect.right_top(), rect.right_bottom()], Stroke::new(1.0, pl.border));
        pt.rect_filled(Rect::from_min_size(rect.left_top(), vec2(rect.width(), 2.5)), CornerRadius { nw: 7, ne: 7, sw: 0, se: 0 }, pl.accent);
    }
    let col = if active { pl.text } else { pl.weak };
    let irect = Rect::from_min_size(pos2(rect.left() + 11.0, rect.center().y - isz / 2.0), vec2(isz, isz));
    paint(pt, irect, icon, if active { icon_color(icon, &pl, col) } else { col });
    pt.galley(pos2(irect.right() + 6.0, rect.center().y - g.size().y / 2.0), g.clone(), col);
    if dirty {
        let star = pt.layout_no_wrap("*".into(), FontId::monospace(14.0), pl.warn);
        pt.galley(pos2(irect.right() + 8.0 + g.size().x, rect.center().y - star.size().y * 0.5), star, pl.warn);
    }
    if resp.hovered() || active || close_resp.hovered() {
        if close_resp.hovered() {
            pt.rect_filled(close_rect, CornerRadius::same(4), pl.surface_high);
        }
        paint(pt, close_rect.shrink(3.5), Icon::Cross, if close_resp.hovered() { pl.text } else { pl.weak });
    }
    let close_clicked = close_resp.clicked();
    let _ = close_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    (resp.on_hover_cursor(egui::CursorIcon::PointingHand), close_clicked)
}

/// Thin section title for panels.
pub fn section(ui: &mut Ui, text: &str) {
    let pl = current_pal(ui);
    ui.label(RichText::new(text).strong().color(pl.text));
}

/// A chip (rounded label) such as "somente leitura".
pub fn chip(ui: &mut Ui, icon: Option<Icon>, text: &str, color: Color32) {
    let isz = icon_size(ui) - 3.0;
    let font = egui::TextStyle::Small.resolve(ui.style());
    let g = ui.painter().layout_no_wrap(text.to_string(), font, Color32::PLACEHOLDER);
    let w = 16.0 + g.size().x + if icon.is_some() { isz + 4.0 } else { 0.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
    let pt = ui.painter();
    pt.rect_filled(rect, CornerRadius::same(11), color.gamma_multiply(0.18));
    pt.rect_stroke(rect, CornerRadius::same(11), Stroke::new(1.0, color.gamma_multiply(0.45)), StrokeKind::Inside);
    let mut x = rect.left() + 8.0;
    if let Some(i) = icon {
        paint(pt, Rect::from_min_size(pos2(x, rect.center().y - isz / 2.0), vec2(isz, isz)), i, color);
        x += isz + 4.0;
    }
    pt.galley(pos2(x, rect.center().y - g.size().y / 2.0), g, color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{CursorIcon, Event, RawInput};

    fn run(ctx: &egui::Context, pos: Option<Pos2>, t: f64, rect_out: &mut Option<Rect>, what: u8) -> CursorIcon {
        let mut input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 300.0))), time: Some(t), ..Default::default() };
        if let Some(p) = pos {
            input.events.push(Event::PointerMoved(p));
        }
        let mut out = ctx.run_ui(input, |ui| {
            let r = match what {
                0 => button(ui, Icon::Settings, ""),
                1 => button(ui, Icon::Moon, "Escuro"),
                2 => ui.add(egui::Button::new("padrão")),
                _ => segment(ui, Icon::Grid, "Grade", false),
            };
            *rect_out = Some(r.rect);
        });
        out.textures_delta.clear();
        out.platform_output.cursor_icon
    }

    #[test]
    fn hand_cursor_over_buttons() {
        for what in 0..4u8 {
            let ctx = egui::Context::default();
            crate::theme::apply(&ctx, true, 14.0);
            let mut rect = None;
            let mut t = 0.0;
            for _ in 0..2 {
                t += 0.05;
                run(&ctx, None, t, &mut rect, what);
            }
            let center = rect.unwrap().center();
            assert_eq!(run(&ctx, Some(Pos2::new(5.0, 250.0)), t + 0.05, &mut rect, what), CursorIcon::Default, "away from the button");
            let mut cur = CursorIcon::Default;
            for i in 0..3 {
                cur = run(&ctx, Some(center), t + 0.1 + i as f64 * 0.05, &mut rect, what);
            }
            assert_eq!(cur, CursorIcon::PointingHand, "button kind {}", what);
        }
    }

    #[test]
    fn modal_footer_hint_never_overlaps_buttons() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, true, 14.0);
        let mut btn_left = f32::MAX;
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(600.0, 200.0))), time: Some(0.1), ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            ui.set_width(520.0);
            modal_footer(ui, "Texto de ajuda bem longo que antes invadia o espaco dos botoes na barra inferior", |ui| {
                let r1 = primary(ui, Icon::Play, "Executar consulta (Ctrl+Enter)");
                let r2 = secondary_btn(ui, "Cancelar (Esc)");
                btn_left = r1.rect.left().min(r2.rect.left());
            });
        });
        out.textures_delta.clear();
        assert!(btn_left > 100.0 && btn_left < 520.0, "buttons positioned cleanly on right: {btn_left}");
    }
}
