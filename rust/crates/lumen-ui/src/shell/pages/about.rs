//! Project information page (`RemontyashConnect`).

use egui::{Color32, RichText, ScrollArea, Ui, vec2};
use lumen_core::i18n::tr;

use super::PageContext;
use crate::shell::theme::{Theme, semibold};
use crate::shell::widgets;

pub(in crate::shell) const DONATION_URL: &str =
    "https://www.donationalerts.com/r/studiobebraedition";
pub(in crate::shell) const USDT_ADDRESS: &str = "TWHsuUDru4pXBcGpfeKfzymbkfajyFnb2s";

#[derive(Default)]
pub(super) struct AboutPage;

impl AboutPage {
    pub(super) fn render(&mut self, ui: &mut Ui, page: &mut PageContext<'_>) {
        let theme = page.theme;
        let bridge = &*page.bridge;
        ScrollArea::vertical()
            .id_salt("about-page")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                widgets::card_frame(theme, 24.0)
                    .hoverable(false)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.spacing_mut().item_spacing.y = 14.0;

                        ui.label(
                            RichText::new(bridge.app_name())
                                .font(semibold(theme.font_title as f32 + 4.0))
                                .color(theme.text),
                        );
                        ui.label(
                            RichText::new(format!("v{}", bridge.app_version()))
                                .size(theme.font_small as f32)
                                .color(theme.text_faint),
                        );
                        divider(ui, theme);
                        ui.label(
                            RichText::new(tr(
                                "RemontyashConnect — самостоятельный Windows-клиент для VPN/TUN, системного прокси, гибкой маршрутизации и обхода DPI (Zapret 2.0 Flowseal).",
                                &[],
                            ))
                            .size(15.0)
                            .color(theme.text),
                        );
                        ui.label(
                            RichText::new(tr(
                                "Интерфейс на Rust + egui с матовым стеклом Liquid Acrylic, адаптивным Noise Gradient и оффлайн-совместимостью.",
                                &[],
                            ))
                            .size(theme.font_normal as f32)
                            .color(theme.text_muted),
                        );
                    });
            });
    }
}

fn divider(ui: &mut Ui, theme: &Theme) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme.divider);
}

pub(in crate::shell) fn open_url(ui: &Ui, url: &str) {
    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
}
