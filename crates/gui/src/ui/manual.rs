// Add a TV by IP address: a small modal with two text boxes, stored in manual_devices.txt.

use std::time::Instant;

use super::widgets::Style;
use super::{App, Id, Mirror, glyph};
use crate::backend::Command;
use crate::gfx::{Align, Font, Rect};
use crate::i18n::{t, tf};

const NAME_MAX: usize = 48;
const ADDRESS_MAX: usize = 80;

pub(super) struct ManualEdit {
    pub name: String,
    pub address: String,
    pub error: Option<String>,
}

impl App {
    fn open_manual(&mut self) {
        self.combo = None;
        self.manual_edit = Some(ManualEdit { name: String::new(), address: String::new(), error: None });
        self.focus = Some(Id::ManualNameBox);
        self.kb_focus = Some(Id::ManualNameBox);
        self.focus_visible = false;
        self.caret_epoch = Instant::now();
        self.anims.remove(&(Id::Modal, 2));
    }

    pub(super) fn cancel_manual(&mut self) {
        self.manual_edit = None;
        if matches!(self.focus, Some(Id::ManualNameBox | Id::ManualAddressBox)) {
            self.focus = None;
        }
        if matches!(self.kb_focus, Some(Id::ManualNameBox | Id::ManualAddressBox | Id::ManualAdd | Id::ManualCancel)) {
            self.kb_focus = None;
        }
    }

    pub(super) fn submit_manual(&mut self) {
        let Some(edit) = &self.manual_edit else { return };
        let (name, address) = (edit.name.trim().to_owned(), edit.address.trim().to_owned());
        match airsling_tx::add_manual_device(&name, &address) {
            Ok(device) => {
                self.manual_edit = None;
                self.focus = None;
                self.kb_focus = None;
                let added = tf("send.manual.added", &[("name", &device.display_name())]);
                self.toast(&added);
                self.send(Command::Discover);
            }
            Err(_) => {
                if let Some(edit) = self.manual_edit.as_mut() {
                    edit.error = Some(t("send.manual.invalid").to_owned());
                }
            }
        }
    }

    pub(super) fn manual_click(&mut self, id: Id) -> bool {
        match id {
            Id::ManualOpen => {
                if self.mirror == Mirror::Idle {
                    self.open_manual();
                }
            }
            Id::ManualAdd => self.submit_manual(),
            Id::ManualCancel => self.cancel_manual(),
            _ => return false,
        }
        true
    }

    fn manual_field(&mut self) -> Option<&mut String> {
        match self.focus {
            Some(Id::ManualNameBox) => self.manual_edit.as_mut().map(|edit| &mut edit.name),
            Some(Id::ManualAddressBox) => self.manual_edit.as_mut().map(|edit| &mut edit.address),
            _ => None,
        }
    }

    pub(super) fn manual_char(&mut self, c: char) {
        match c {
            '\r' => {
                if self.manual_field().is_some() {
                    self.submit_manual();
                }
            }
            '\u{1b}' => self.cancel_manual(),
            '\t' => {}
            '\u{8}' => {
                if let Some(field) = self.manual_field() {
                    field.pop();
                }
                if let Some(edit) = self.manual_edit.as_mut() {
                    edit.error = None;
                }
            }
            c if !c.is_control() => {
                let limit = if self.focus == Some(Id::ManualNameBox) { NAME_MAX } else { ADDRESS_MAX };
                if let Some(field) = self.manual_field() {
                    if field.chars().count() < limit {
                        field.push(c);
                    }
                }
                if let Some(edit) = self.manual_edit.as_mut() {
                    edit.error = None;
                }
            }
            _ => {}
        }
    }

    pub(super) fn manual_paste(&mut self, text: &str) {
        let limit = if self.focus == Some(Id::ManualNameBox) { NAME_MAX } else { ADDRESS_MAX };
        if let Some(field) = self.manual_field() {
            for c in text.chars().filter(|c| !c.is_control()) {
                if field.chars().count() < limit {
                    field.push(c);
                }
            }
        }
        if let Some(edit) = self.manual_edit.as_mut() {
            edit.error = None;
        }
    }

    pub(super) fn draw_manual(&mut self, w: f32, h: f32) {
        let Some((name, address, error)) = self.manual_edit.as_ref().map(|edit| (edit.name.clone(), edit.address.clone(), edit.error.clone())) else {
            return;
        };
        let th = self.theme;
        let fade = self.anim((Id::Modal, 2), 1.0, 16.0);
        self.region(Rect::new(0.0, 0.0, w, h), Id::Modal);
        self.gfx.fill(Rect::new(0.0, 0.0, w, h), 0.0, th.smoke.alpha(fade));
        let dw = 480.0;
        let body = t("send.manual.body");
        let (_, body_h) = self.gfx.measure(body, Font::Body, dw - 48.0, true);
        let (_, error_h) = error.as_ref().map_or((0.0, 0.0), |message| self.gfx.measure(message, Font::Caption, dw - 48.0, true));
        let dh = 24.0 + 28.0 + 8.0 + body_h + 4.0 + 16.0 + 18.0 + 4.0 + 32.0 + 12.0 + 18.0 + 4.0 + 32.0
            + if error.is_some() { 8.0 + error_h } else { 0.0 }
            + 20.0 + 32.0 + 24.0;
        let rect = Rect::new((w - dw) / 2.0, (h - dh) / 2.0 + 16.0 * (1.0 - fade), dw, dh);
        self.gfx.push_layer(fade, 0.0);
        self.shadow(rect, 8.0, 32.0);
        self.gfx.fill(rect, 8.0, th.dialog);
        self.gfx.stroke(rect, 8.0, 1.0, th.flyout_stroke);
        let x = rect.x + 24.0;
        let cw = dw - 48.0;
        let mut y = rect.y + 24.0;
        self.gfx.text(t("send.manual.title"), Font::Subtitle, Rect::new(x, y, cw, 28.0), th.text, Align::Start);
        y += 28.0 + 8.0;
        self.gfx.paragraph(body, Font::Body, Rect::new(x, y, cw, body_h + 4.0), th.text_secondary);
        y += body_h + 4.0 + 16.0;
        self.gfx.text(t("send.manual.name"), Font::Caption, Rect::new(x, y, cw, 18.0), th.text_secondary, Align::Start);
        y += 18.0 + 4.0;
        self.text_box(Id::ManualNameBox, Rect::new(x, y, cw, 32.0), &name, true);
        y += 32.0 + 12.0;
        self.gfx.text(t("send.manual.address"), Font::Caption, Rect::new(x, y, cw, 18.0), th.text_secondary, Align::Start);
        y += 18.0 + 4.0;
        self.text_box(Id::ManualAddressBox, Rect::new(x, y, cw, 32.0), &address, true);
        y += 32.0;
        if let Some(error) = &error {
            y += 8.0;
            self.gfx.paragraph(error, Font::Caption, Rect::new(x, y, cw, error_h + 4.0), th.critical);
            y += error_h;
        }
        y += 20.0;
        let bw = (cw - 8.0) / 2.0;
        self.button(Id::ManualAdd, Rect::new(x, y, bw, 32.0), t("send.manual.add"), Some(glyph::ADD), Style::Accent, true);
        self.button(Id::ManualCancel, Rect::new(x + bw + 8.0, y, bw, 32.0), t("common.cancel"), None, Style::Standard, true);
        self.gfx.pop_layer();
    }
}
