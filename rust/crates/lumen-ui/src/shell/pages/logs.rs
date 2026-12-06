//! Log controls and selectable entries from `LogsPage.qml`.

use std::sync::LazyLock;
use std::time::{Duration, Instant};

use egui::{
    Align, Color32, FontId, Frame, Id, Layout, Margin, Rect, RichText, ScrollArea, Sense, Stroke,
    TextEdit, TextFormat, Ui, text::LayoutJob, vec2,
};
use lumen_core::{i18n::tr, log_utils::LogEntry};
use regex::Regex;

use super::PageContext;
use super::diagnostics_export::{DiagnosticsExport, ExportResponse};
use super::text_edit_menu;
use crate::shell::theme::{Theme, bold, semibold};

const LEVELS: [(&str, &str); 5] = [
    ("all", "Все"),
    ("error", "Ошибки"),
    ("warning", "Предупреждения"),
    ("success", "События"),
    ("info", "Работа"),
];
const SEARCH_DEBOUNCE: Duration = Duration::from_millis(160);

pub(super) struct LogsPage {
    search: String,
    search_due: Option<Instant>,
    auto_scroll: bool,
    previous_count: Option<usize>,
    export: DiagnosticsExport,
    export_open: bool,
}

impl Default for LogsPage {
    fn default() -> Self {
        Self {
            search: String::new(),
            search_due: None,
            auto_scroll: true,
            previous_count: None,
            export: DiagnosticsExport::new(),
            export_open: false,
        }
    }
}

impl LogsPage {
    pub(super) fn on_hidden(&mut self) {
        self.previous_count = None;
    }

    pub(super) fn render(&mut self, ui: &mut Ui, page: &mut PageContext<'_>) {
        let theme = page.theme;
        let bridge = &mut *page.bridge;
        let spacing = ui.spacing_mut();
        spacing.item_spacing.y = theme.spacing as f32;
        spacing.button_padding = vec2(14.0, 0.0);
        ui.label(RichText::new(tr("Логи и диагностика", &[])).font(bold(theme.font_title as f32)));
        let control_height = theme.control_height as f32;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), control_height),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if crate::shell::widgets::FluentButton::new(
                    crate::shell::widgets::ButtonKind::Accent,
                    "\u{ede1}",
                    &tr("Экспорт диагностики", &[]),
                )
                .show(ui, theme)
                .clicked()
                {
                    self.export = DiagnosticsExport::new();
                    self.export_open = true;
                }
                if crate::shell::widgets::FluentButton::new(
                    crate::shell::widgets::ButtonKind::Ghost,
                    "\u{e74d}",
                    &tr("Очистить", &[]),
                )
                .show(ui, theme)
                .clicked()
                {
                    self.search.clear();
                    self.search_due = None;
                    bridge.log_filter.set_search_text("");
                    bridge.log_filter.set_level_filter("all");
                    bridge.clear_logs();
                }
                let (rect, _) = ui.allocate_exact_size(
                    vec2(ui.available_width(), control_height),
                    Sense::hover(),
                );
                ui.painter()
                    .rect_filled(rect, theme.radius_small as u8, theme.card);
                let edit = ui.place(
                    rect.shrink2(vec2(12.0, 0.0)),
                    |ui: &mut Ui| {
                        text_edit_menu::show(
                            ui,
                            TextEdit::singleline(&mut self.search)
                                .frame(Frame::NONE)
                                .margin(Margin::ZERO)
                                .align(egui::Align2::LEFT_CENTER)
                                .hint_text(RichText::new(tr("Фильтр логов", &[])).color(theme.text_faint)),
                            "log-filter",
                            true,
                            false,
                        )
                    },
                );
                let border = if edit.has_focus() {
                    theme.accent
                } else {
                    theme.border_solid
                };
                ui.painter().rect_stroke(
                    rect,
                    theme.radius_small as u8,
                    Stroke::new(1.0, border),
                    egui::StrokeKind::Inside,
                );
                if edit.changed() {
                    self.search_due = Some(Instant::now() + SEARCH_DEBOUNCE);
                }
            },
        );
        if let Some(due) = self.search_due {
            let now = Instant::now();
            if now >= due {
                bridge.log_filter.set_search_text(&self.search);
                self.search_due = None;
            } else {
                ui.ctx().request_repaint_after(due - now);
            }
        }

        let mut follow_now = false;
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), control_height),
            Layout::right_to_left(Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                ui.add_space(3.0);
                follow_now = auto_scroll_switch(ui, theme, &mut self.auto_scroll);
                let captions = LEVELS.map(|(key, title)| (key, tr(title, &[])));
                ui.with_layout(
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        let size = theme.font_normal as f32;
                        let widths: Vec<f32> = captions
                            .iter()
                            .map(|(key, title)| {
                                let font = if bridge.log_filter.level == *key {
                                    semibold(size)
                                } else {
                                    FontId::proportional(size)
                                };
                                crate::shell::widgets::galley(ui, title, font, theme.text)
                                    .size()
                                    .x
                                    .ceil()
                                    + 22.0
                            })
                            .collect();
                        let total_w = widths.iter().sum::<f32>()
                            + (captions.len().saturating_sub(1) as f32) * 4.0;
                        let (bar_rect, _) =
                            ui.allocate_exact_size(vec2(total_w.max(1.0), control_height), Sense::hover());
                        let mut pill_rects = Vec::with_capacity(captions.len());
                        let mut active_idx = 0usize;
                        let mut px = bar_rect.left();
                        for (idx, ((key, _), w)) in captions.iter().zip(&widths).enumerate() {
                            let r = Rect::from_min_size(
                                egui::pos2(px, bar_rect.top() + 1.0),
                                vec2(*w, control_height - 2.0),
                            );
                            px += *w + 4.0;
                            if bridge.log_filter.level == *key {
                                active_idx = idx;
                            }
                            pill_rects.push(r);
                        }
                        if let Some(&target) = pill_rects.get(active_idx) {
                            let cap_id = Id::unique("logs-level-capsule");
                            let (cx, vel_x) = crate::shell::motion::spring(
                                ui.ctx(),
                                theme,
                                cap_id.with("x"),
                                target.center().x,
                                3.5,
                                0.28,
                            );
                            let (cw, _) = crate::shell::motion::spring(
                                ui.ctx(),
                                theme,
                                cap_id.with("w"),
                                target.width(),
                                3.5,
                                0.28,
                            );
                            let stretch = 1.0 + (vel_x.abs() * 0.00018).min(0.06);
                            let capsule = Rect::from_center_size(
                                egui::pos2(cx, target.center().y),
                                vec2(cw * stretch, target.height()),
                            );
                            let (glass_fill, glass_rim) = if theme.dark {
                                (
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 24),
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 44),
                                )
                            } else {
                                (
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 200),
                                    Color32::from_rgba_unmultiplied(15, 23, 42, 28),
                                )
                            };
                            crate::shell::widgets::bordered_rect(
                                ui.painter(),
                                capsule,
                                12.0,
                                glass_fill,
                                glass_rim,
                            );
                        }
                        for ((key, title), rect) in captions.iter().zip(pill_rects) {
                            let resp = crate::shell::widgets::hit(
                                ui,
                                rect,
                                Id::unique(("logs-level-pill", *key)),
                            );
                            let active = bridge.log_filter.level == *key;
                            if !active && resp.hovered() {
                                ui.painter().rect_filled(
                                    rect,
                                    12.0,
                                    Color32::from_white_alpha(if theme.dark { 10 } else { 70 }),
                                );
                            }
                            let font = if active {
                                semibold(size)
                            } else {
                                FontId::proportional(size)
                            };
                            let color = if active || resp.hovered() {
                                theme.text
                            } else {
                                theme.text_muted
                            };
                            let galley = crate::shell::widgets::galley(ui, title, font, color);
                            ui.painter().galley(
                                rect.center() - galley.size() / 2.0,
                                galley,
                                color,
                            );
                            if resp.clicked() {
                                bridge.log_filter.set_level_filter(key);
                            }
                        }
                    },
                );
            },
        );

        let entries: Vec<_> = bridge
            .log_model
            .lines()
            .iter()
            .filter(|entry| bridge.log_filter.filter_accepts(entry))
            .collect();
        let previous_count = self.previous_count.replace(entries.len());
        let scroll_to_end =
            self.auto_scroll && (follow_now || previous_count != Some(entries.len()));
        let action = crate::shell::widgets::card_frame(theme, theme.spacing_large as f32)
            .hoverable(false)
            .show(ui, |ui| {
                if entries.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(RichText::new(tr("Логи пусты", &[])).color(theme.text_faint))
                    });
                    return None;
                }
                ScrollArea::vertical()
                    .id_salt("lumen-log-list")
                    .auto_shrink([false, false])
                    .stick_to_bottom(self.auto_scroll)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        let mut action = None;
                        for (index, entry) in entries.iter().enumerate() {
                            action = render_entry(ui, theme, index, entry).or(action);
                        }
                        if scroll_to_end {
                            ui.scroll_to_cursor(Some(Align::BOTTOM));
                        }
                        action
                    })
                    .inner
            })
            .inner;
        if let Some(action) = action {
            bridge.run_toast_action(&action);
        }

        if self.export_open {
            match self
                .export
                .show(page.ctx, theme, bridge.diagnostics_upload_enabled())
            {
                ExportResponse::Open => {}
                ExportResponse::Cancel => self.export_open = false,
                ExportResponse::Submit(request) => {
                    self.export_open = false;
                    bridge.run_diagnostics_export(&request);
                }
            }
        }
    }
}

fn auto_scroll_switch(ui: &mut Ui, theme: &Theme, checked: &mut bool) -> bool {
    let label = tr("Автопрокрутка", &[]);
    let mut changed = false;
    if let Some(next) = crate::shell::pages::settings::switch_widget(ui, theme, *checked, true) {
        *checked = next;
        changed = true;
    }
    ui.add_space(6.0);
    ui.label(RichText::new(label).color(theme.text_muted));
    changed
}

fn render_entry(ui: &mut Ui, theme: &Theme, index: usize, entry: &LogEntry) -> Option<String> {
    static PREFIX: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)^(?:ERROR|WARNING|WARN|INFO|DEBUG|FATAL|PANIC|CRITICAL)\b[\s:\-]*")
            .unwrap()
    });

    let (level, color) = match entry.level.as_str() {
        "error" => ("ERROR", theme.danger),
        "warning" => ("WARNING", theme.warning),
        "success" => ("EVENT", theme.success),
        _ => ("INFO", theme.text_muted),
    };
    let mut text = LayoutJob::default();
    let format = |color| TextFormat {
        font_id: FontId::proportional(theme.font_normal as f32),
        color,
        ..Default::default()
    };
    text.append(
        &format!("{} {} {level}  ", entry.timestamp, entry.source),
        0.0,
        format(color),
    );
    text.append(&PREFIX.replace(&entry.message, ""), 0.0, format(theme.text));
    if !entry.details.is_empty() && entry.details != entry.message {
        text.append("\n", 0.0, format(theme.text));
        text.append(&PREFIX.replace(&entry.details, ""), 0.0, format(theme.text));
    }

    let text_height = theme.font_normal as f32 + 5.0;
    let row_height = if entry.action_id.is_empty() {
        text_height
    } else {
        text_height.max(theme.control_height as f32)
    };
    let row = Frame::new()
        .fill(if index % 2 == 0 {
            Color32::TRANSPARENT
        } else {
            theme.card
        })
        .corner_radius(theme.radius_small as u8)
        .inner_margin(Margin {
            left: 15,
            right: 10,
            top: 6,
            bottom: 6,
        })
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), row_height),
                Layout::right_to_left(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let action = !entry.action_id.is_empty()
                        && crate::shell::widgets::FluentButton::new(
                            crate::shell::widgets::ButtonKind::Ghost,
                            "",
                            &tr(&entry.action_label, &[]),
                        )
                        .show(ui, theme)
                        .clicked();
                    ui.allocate_ui_with_layout(
                        vec2(ui.available_width(), text_height),
                        Layout::top_down(Align::Min),
                        |ui| {
                            let mut body = text.text.as_str();
                            let mut layout = |ui: &Ui, _: &dyn egui::TextBuffer, width| {
                                let mut job = text.clone();
                                job.wrap.max_width = width;
                                ui.fonts_mut(|fonts| fonts.layout_job(job))
                            };
                            text_edit_menu::show(
                                ui,
                                TextEdit::multiline(&mut body)
                                    .frame(Frame::NONE)
                                    .margin(Margin::ZERO)
                                    .desired_rows(1)
                                    .desired_width(f32::INFINITY)
                                    .layouter(&mut layout),
                                ("log-entry", index, &entry.timestamp, &entry.message),
                                false,
                                false,
                            );
                        },
                    );
                    action.then(|| entry.action_id.clone())
                },
            )
            .inner
        });
    let rect = row.response.rect;
    ui.painter().rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(rect.left() + 4.0, rect.top() + 4.0),
            egui::pos2(rect.left() + 7.0, rect.bottom() - 4.0),
        ),
        2.0,
        color,
    );
    row.inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumen_core::log_utils::parse_log_line;

    #[test]
    fn log_rows_follow_text_height_in_a_tall_viewport() {
        let ctx = egui::Context::default();
        let theme = Theme::resolve(&Default::default());
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(480.0, 700.0),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let mut entry = parse_log_line("[APP] INFO Starting local diagnostics", None);
            let start = ui.next_widget_position().y;
            render_entry(ui, &theme, 0, &entry);
            let after_short = ui.next_widget_position().y;
            let short_height = after_short - start;
            assert!((25.0..=40.0).contains(&short_height));

            entry.details = "Additional information about the connection. ".repeat(5);
            render_entry(ui, &theme, 1, &entry);
            let long_height = ui.next_widget_position().y - after_short;
            assert!(long_height > short_height);
            assert!(long_height < 150.0);
        });
        output.textures_delta.clear();
    }
}
