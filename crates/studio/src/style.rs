use eframe::egui::{
    self, Align, Align2, Color32, FontFamily, FontId, Image, Layout, Painter, Pos2, Rect, Response,
    Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder, Vec2, pos2, vec2,
};

pub const TEXT: Color32 = Color32::from_rgb(248, 244, 244);
pub const MUTED: Color32 = Color32::from_rgb(155, 143, 145);
pub const EDGE: Color32 = Color32::from_rgb(58, 31, 34);
pub const ACCENT: Color32 = Color32::from_rgb(240, 20, 47);
const DISPLAY_FONT: &str = "WarrWallpaper Display";
const SECONDARY_FONT: &str = "WarrWallpaper Secondary";
const HOVER: Color32 = Color32::from_rgba_premultiplied(18, 18, 18, 18);

pub fn style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut secondary_fonts = vec!["Ubuntu-Light".to_owned(), "egui-icons".to_owned()];
    if let Some(windows) = std::env::var_os("WINDIR") {
        let fonts_dir = std::path::PathBuf::from(windows).join("Fonts");
        if let Ok(font) = std::fs::read(fonts_dir.join("segoeui.ttf")) {
            fonts.font_data.insert(
                "Segoe UI".into(),
                std::sync::Arc::new(egui::FontData::from_owned(font)),
            );
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "Segoe UI".into());
        }
        if let Ok(font) = std::fs::read(fonts_dir.join("bahnschrift.ttf")) {
            fonts.font_data.insert(
                "Bahnschrift".into(),
                std::sync::Arc::new(egui::FontData::from_owned(font)),
            );
            fonts.families.insert(
                FontFamily::Name(SECONDARY_FONT.into()),
                vec![
                    "Bahnschrift".into(),
                    "Ubuntu-Light".into(),
                    "egui-icons".into(),
                ],
            );
            secondary_fonts.insert(0, "Bahnschrift".into());
        }
    }
    fonts
        .families
        .insert(FontFamily::Name(SECONDARY_FONT.into()), secondary_fonts);
    fonts.font_data.insert(
        "Knight Warrior".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../../../assets/brand/knight_warrior.otf"
        ))),
    );
    fonts.families.insert(
        FontFamily::Name(DISPLAY_FONT.into()),
        vec!["Knight Warrior".into()],
    );
    ctx.set_fonts(fonts);
    let mut value = (*ctx.global_style()).clone();
    value.visuals = egui::Visuals::dark();
    value.visuals.override_text_color = Some(TEXT);
    value.visuals.panel_fill = Color32::TRANSPARENT;
    value.visuals.window_fill = Color32::from_rgb(14, 11, 12);
    value.visuals.extreme_bg_color = Color32::from_rgb(8, 7, 8);
    value.visuals.selection.bg_fill = Color32::from_rgb(124, 13, 27);
    value.visuals.widgets.inactive.bg_fill = Color32::from_rgb(27, 21, 22);
    value.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(27, 21, 22);
    value.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, EDGE);
    value.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    value.visuals.widgets.hovered.bg_fill = Color32::from_rgb(53, 19, 24);
    value.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    value.visuals.widgets.active.bg_fill = Color32::from_rgb(124, 13, 27);
    value.visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    value.visuals.hyperlink_color = ACCENT;
    value.visuals.slider_trailing_fill = true;
    value.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::new(18.0, FontFamily::Name(SECONDARY_FONT.into())),
    );
    value.spacing.item_spacing = vec2(8.0, 8.0);
    value.spacing.button_padding = vec2(9.0, 5.0);
    value.spacing.slider_width = 115.0;
    ctx.set_global_style(value);
}

pub fn display_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(DISPLAY_FONT.into()))
}

pub fn secondary_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(SECONDARY_FONT.into()))
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

pub fn text(painter: &Painter, at: Pos2, align: Align2, label: &str, size: f32, color: Color32) {
    painter.text(
        at,
        align,
        label,
        FontId::new(size, FontFamily::Proportional),
        color,
    );
}

pub fn text_with_font(
    painter: &Painter,
    at: Pos2,
    align: Align2,
    label: &str,
    font: FontId,
    color: Color32,
) {
    painter.text(at, align, label, font, color);
}

pub fn clipped_text(painter: &Painter, r: Rect, label: &str, size: f32, color: Color32) {
    let galley = painter.layout_job(egui::text::LayoutJob {
        wrap: egui::text::TextWrapping {
            max_width: r.width(),
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('…'),
        },
        ..egui::text::LayoutJob::simple_singleline(label.into(), FontId::proportional(size), color)
    });
    painter.galley(
        pos2(r.left(), r.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
}

pub fn background(p: &Painter, r: Rect, nav: Rect, inspector: Rect, header: Rect) {
    p.rect_filled(r, 0.0, Color32::from_rgb(10, 8, 9));
    p.rect_filled(nav, 0.0, Color32::from_rgb(14, 11, 12));
    p.rect_filled(inspector, 0.0, Color32::from_rgb(14, 11, 12));
    p.rect_filled(header, 0.0, Color32::from_rgb(8, 7, 8));
    let divider = Stroke::new(1.0, EDGE);
    p.line_segment([header.left_bottom(), header.right_bottom()], divider);
    p.line_segment([nav.right_top(), nav.right_bottom()], divider);
    p.line_segment([inspector.left_top(), inspector.left_bottom()], divider);
}

pub fn panel(p: &Painter, r: Rect, radius: u8) {
    p.rect(
        r,
        radius,
        Color32::from_rgb(23, 18, 19),
        Stroke::new(1.0, EDGE),
        StrokeKind::Inside,
    );
}

pub fn accent_surface(p: &Painter, r: Rect, radius: u8, quiet: bool) {
    let fill = if quiet {
        Color32::from_rgb(57, 17, 24)
    } else {
        Color32::from_rgb(155, 13, 31)
    };
    p.rect_filled(r, radius, fill);
    p.rect_stroke(
        r,
        radius,
        Stroke::new(1.0, Color32::from_rgb(190, 31, 47)),
        StrokeKind::Inside,
    );
}

pub fn button(ui: &mut Ui, r: Rect, label: &str, symbol: Option<&str>, tone: Tone) -> Response {
    let response = ui.interact(
        r,
        ui.scope_id().with(("button", label, symbol)),
        Sense::click(),
    );
    let accessible = if label.is_empty() {
        match symbol.unwrap_or_default() {
            "win_minimize" => "Minimize",
            "win_maximize" => "Maximize",
            "win_restore" => "Restore",
            "win_close" => "Close Studio",
            "more_dots" => "Wallpaper options",
            "star_filled" => "Remove from Favorites",
            "star_outline" => "Add to Favorites",
            "play" => "Resume wallpaper",
            "pause" => "Pause wallpaper",
            "volume_high" => "Mute wallpaper",
            "volume_mute" => "Unmute wallpaper",
            _ => "",
        }
    } else {
        label
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, accessible));
    let p = ui.painter();
    let radius = if tone == Tone::Selected { 7 } else { 6 };
    match tone {
        Tone::Primary => accent_surface(p, r, radius, false),
        Tone::Selected => accent_surface(p, r, radius, true),
        Tone::Neutral => panel(p, r, radius),
        Tone::Bare => {}
    }
    if response.hovered() || response.has_focus() {
        p.rect_filled(r, radius, HOVER);
        if tone != Tone::Bare {
            p.rect_stroke(
                r,
                radius,
                Stroke::new(1.0, Color32::from_white_alpha(45)),
                StrokeKind::Inside,
            );
        }
    }
    let size = if tone == Tone::Selected { 15.0 } else { 13.5 };
    let icon_size = if label.is_empty() { 19.0 } else { 15.0 };
    if let Some(symbol) = symbol {
        let width = if label.is_empty() {
            icon_size
        } else {
            p.layout_no_wrap(label.to_string(), FontId::proportional(size), TEXT)
                .size()
                .x
                + icon_size
                + 7.0
        };
        let x = r.center().x - width / 2.0;
        icon(
            ui,
            Rect::from_center_size(
                pos2(x + icon_size / 2.0, r.center().y),
                Vec2::splat(icon_size),
            ),
            symbol,
        );
        if !label.is_empty() {
            text(
                p,
                pos2(x + icon_size + 7.0, r.center().y),
                Align2::LEFT_CENTER,
                label,
                size,
                TEXT,
            );
        }
    } else {
        text(p, r.center(), Align2::CENTER_CENTER, label, size, TEXT);
    }
    response
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Primary,
    Selected,
    Neutral,
    Bare,
}

pub fn navigation(ui: &mut Ui, r: Rect, label: &str, symbol: &str, active: bool) -> Response {
    let response = ui.interact(r, ui.scope_id().with(("navigation", label)), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    if active {
        accent_surface(ui.painter(), r, 7, true);
    }
    if response.hovered() || response.has_focus() {
        ui.painter().rect_filled(r, 7, HOVER);
        if !active {
            ui.painter().rect_stroke(
                r,
                7,
                Stroke::new(1.0, Color32::from_white_alpha(28)),
                StrokeKind::Inside,
            );
        }
    }
    icon(
        ui,
        rect(r.left() + 12.0, r.center().y - 10.0, 20.0, 20.0),
        symbol,
    );
    text(
        ui.painter(),
        pos2(r.left() + 46.0, r.center().y),
        Align2::LEFT_CENTER,
        label,
        15.5,
        TEXT,
    );
    response
}

pub fn tag(ui: &mut Ui, at: Pos2, label: &str, size: f32) -> f32 {
    let width = ui
        .painter()
        .layout_no_wrap(label.into(), FontId::proportional(size), TEXT)
        .size()
        .x
        + 14.0;
    let r = rect(at.x, at.y, width, 21.0);
    panel(ui.painter(), r, 5);
    text(
        ui.painter(),
        r.center(),
        Align2::CENTER_CENTER,
        label,
        size,
        TEXT,
    );
    width + 6.0
}

pub fn active(p: &Painter, at: Pos2) {
    let r = rect(at.x, at.y, 59.0, 22.0);
    p.rect(
        r,
        6,
        Color32::from_rgb(57, 17, 24),
        Stroke::new(1.0, Color32::from_rgb(190, 31, 47)),
        StrokeKind::Inside,
    );
    p.circle_filled(pos2(r.left() + 11.0, r.center().y), 3.2, ACCENT);
    text(
        p,
        pos2(r.left() + 20.0, r.center().y),
        Align2::LEFT_CENTER,
        "Active",
        12.0,
        TEXT,
    );
}

pub fn toggle(ui: &mut Ui, r: Rect, key: &str, selected: bool) -> Response {
    let id = ui.scope_id().with(key);
    let response = ui.interact(r, id, Sense::click()).on_hover_text(key);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, true, selected, key));
    let animation = ui
        .ctx()
        .animate_bool_with_time(id.with("position"), selected, 0.16);
    let off = Color32::from_rgb(76, 63, 65);
    let fill = egui::lerp(egui::Rgba::from(off)..=egui::Rgba::from(ACCENT), animation);
    ui.painter().rect_filled(r, 10, Color32::from(fill));
    if response.hovered() || response.has_focus() {
        ui.painter().rect_stroke(
            r,
            10,
            Stroke::new(1.0, Color32::from_white_alpha(70)),
            StrokeKind::Inside,
        );
    }
    ui.painter().circle_filled(
        pos2(
            r.left() + 10.0 + (r.width() - 20.0) * animation,
            r.center().y,
        ),
        7.5,
        TEXT,
    );
    response
}

pub fn child(ui: &mut Ui, r: Rect, id: &str) -> Ui {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(r)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(r));
    child.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
    child
}

pub fn icon(ui: &Ui, r: Rect, name: &str) {
    let bytes: &'static [u8] = match name {
        "mark" => include_bytes!("../../../assets/brand/warrwallpaper_mark.svg"),
        "library" => include_bytes!("../../../assets/icons/library.svg"),
        "shaders" => include_bytes!("../../../assets/icons/shaders.svg"),
        "gaming" => include_bytes!("../../../assets/icons/gaming.svg"),
        "audio" => include_bytes!("../../../assets/icons/audio.svg"),
        "displays" => include_bytes!("../../../assets/icons/displays.svg"),
        "settings" => include_bytes!("../../../assets/icons/settings.svg"),
        "play" => include_bytes!("../../../assets/icons/play.svg"),
        "pause" => include_bytes!("../../../assets/icons/pause.svg"),
        "volume_high" => include_bytes!("../../../assets/icons/volume_high.svg"),
        "volume_mute" => include_bytes!("../../../assets/icons/volume_mute.svg"),
        "plus" => include_bytes!("../../../assets/icons/plus.svg"),
        "search" => include_bytes!("../../../assets/icons/search.svg"),
        "star_outline" => include_bytes!("../../../assets/icons/star_outline.svg"),
        "star_filled" => include_bytes!("../../../assets/icons/star_filled.svg"),
        "more_dots" => include_bytes!("../../../assets/icons/more_dots.svg"),
        "folder_open" => include_bytes!("../../../assets/icons/folder_open.svg"),
        "trash" => include_bytes!("../../../assets/icons/trash.svg"),
        "check" => include_bytes!("../../../assets/icons/check.svg"),
        "chevron_down" => include_bytes!("../../../assets/icons/chevron_down.svg"),
        "win_minimize" => include_bytes!("../../../assets/icons/win_minimize.svg"),
        "win_maximize" => include_bytes!("../../../assets/icons/win_maximize.svg"),
        "win_restore" => include_bytes!("../../../assets/icons/win_restore.svg"),
        "win_close" => include_bytes!("../../../assets/icons/win_close.svg"),
        "battery" => include_bytes!("../../../assets/icons/battery.svg"),
        "bolt" => include_bytes!("../../../assets/icons/bolt.svg"),
        _ => return,
    };
    Image::from_bytes(format!("bytes://m7-{name}.svg"), bytes).paint_at(ui, r);
}

pub fn drag_region(ui: &mut Ui, r: Rect) {
    let drag = ui.interact(r, ui.scope_id().with("caption"), Sense::click_and_drag());
    if drag.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}
