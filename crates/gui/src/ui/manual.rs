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
    // Raw manual-file name and device key of the entry being edited, if any.
    pub editing: Option<(String, String)>,
}

impl App {
    fn open_manual(&mut self) {
        self.combo = None;
        self.manual_edit = Some(ManualEdit { name: String::new(), address: String::new(), error: None, editing: None });
        self.text_carets.insert(Id::ManualNameBox, 0);
        self.text_carets.insert(Id::ManualAddressBox, 0);
        self.focus = Some(Id::ManualNameBox);
        self.kb_focus = Some(Id::ManualNameBox);
        self.focus_visible = false;
        self.caret_epoch = Instant::now();
        self.anims.remove(&(Id::Modal, 2));
    }

    pub(super) fn open_edit_manual(&mut self, index: usize) {
        if self.mirror != Mirror::Idle {
            return;
        }
        let Some((name, key, address)) = self.devices.get(index).filter(|d| d.manual).map(|entry| {
            let device = &entry.device;
            let address = match device.addrs.iter().find(|a| a.is_ipv4()).or(device.addrs.first()) {
                Some(ip) if ip.is_ipv6() => format!("[{ip}]:{}", device.port),
                Some(ip) => format!("{ip}:{}", device.port),
                None => String::new(),
            };
            (device.instance.clone(), entry.key.clone(), address)
        }) else {
            return;
        };
        self.combo = None;
        self.manual_edit = Some(ManualEdit {
            name: name.clone(),
            address,
            error: None,
            editing: Some((name, key)),
        });
        let (name_len, address_len) = self
            .manual_edit
            .as_ref()
            .map(|edit| (edit.name.chars().count(), edit.address.chars().count()))
            .unwrap_or((0, 0));
        self.text_carets.insert(Id::ManualNameBox, name_len);
        self.text_carets.insert(Id::ManualAddressBox, address_len);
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
        let Some((name, address, editing)) = self
            .manual_edit
            .as_ref()
            .map(|edit| (edit.name.trim().to_owned(), edit.address.trim().to_owned(), edit.editing.clone()))
        else {
            return;
        };
        if let Some((old_name, _)) = &editing
            && !old_name.eq_ignore_ascii_case(&name)
            && self.devices.iter().any(|d| d.manual && d.device.instance.eq_ignore_ascii_case(&name))
        {
            if let Some(edit) = self.manual_edit.as_mut() {
                edit.error = Some(t("send.manual.duplicate").to_owned());
            }
            return;
        }
        let was_edit = editing.is_some();
        let outcome = match editing {
            Some((old_name, old_key)) => match airsling_tx::update_manual_device(&old_name, &name, &address) {
                Ok(device) => {
                    let new_key = crate::backend::device_key(&device);
                    Ok((device, Some((old_key, new_key))))
                }
                Err(_) => Err(()),
            },
            None => match airsling_tx::add_manual_device(&name, &address) {
                Ok(device) => Ok((device, None)),
                Err(_) => Err(()),
            },
        };
        match outcome {
            Ok((device, rename)) => {
                if let Some((old_key, new_key)) = rename {
                    self.rename_manual_in_settings(&old_key, &new_key, &name);
                }
                self.manual_edit = None;
                self.text_carets.remove(&Id::ManualNameBox);
                self.text_carets.remove(&Id::ManualAddressBox);
                self.focus = None;
                self.kb_focus = None;
                let key = if was_edit { "send.manual.updated" } else { "send.manual.added" };
                let message = tf(key, &[("name", &device.display_name())]);
                self.toast(&message);
                self.send(Command::Discover);
            }
            Err(()) => {
                if let Some(edit) = self.manual_edit.as_mut() {
                    edit.error = Some(t("send.manual.invalid").to_owned());
                }
            }
        }
    }

    fn rename_manual_in_settings(&mut self, old_key: &str, new_key: &str, new_name: &str) {
        if old_key == new_key {
            return;
        }
        for favorite in &mut self.settings.favorites {
            if favorite.key.eq_ignore_ascii_case(old_key) {
                favorite.key = new_key.to_owned();
                favorite.name = new_name.to_owned();
            }
        }
        if self.settings.last_device.eq_ignore_ascii_case(old_key) {
            self.settings.last_device = new_key.to_owned();
        }
        self.settings.set_alias(old_key, "");
        self.settings.save();
    }

    pub(super) fn remove_manual_device(&mut self, name: &str, key: &str) {
        match airsling_tx::remove_manual_device(name) {
            Ok(_) => {
                self.settings.favorites.retain(|f| !f.key.eq_ignore_ascii_case(key));
                if self.settings.last_device.eq_ignore_ascii_case(key) {
                    self.settings.last_device.clear();
                }
                self.settings.set_alias(key, "");
                self.settings.save();
                let removed = tf("send.manual.removed", &[("name", &name)]);
                self.toast(&removed);
                self.send(Command::Discover);
            }
            Err(_) => {
                let failed = tf("send.manual.remove_failed", &[("name", &name)]);
                self.toast(&failed);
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

    pub(super) fn manual_char(&mut self, c: char) {
        let Some(id) = self.focus.filter(|id| matches!(id, Id::ManualNameBox | Id::ManualAddressBox)) else {
            return;
        };
        if self.manual_edit.is_none() {
            return;
        }
        match c {
            '\r' => self.submit_manual(),
            '\u{1b}' => self.cancel_manual(),
            '\t' => {}
            _ => {
                let Some(mut text) = self.text_value(id) else { return };
                let mut caret = self.text_caret(id, &text);
                match c {
                    '\u{8}' => super::backspace(&mut text, &mut caret),
                    c if !c.is_control() => {
                        let limit = if id == Id::ManualNameBox { NAME_MAX } else { ADDRESS_MAX };
                        super::insert_char(&mut text, &mut caret, c, limit);
                    }
                    _ => return,
                }
                self.set_text_value(id, text);
                self.text_carets.insert(id, caret);
                self.caret_epoch = Instant::now();
            }
        }
    }

    pub(super) fn manual_paste(&mut self, text: &str) {
        let Some(id) = self.focus.filter(|id| matches!(id, Id::ManualNameBox | Id::ManualAddressBox)) else {
            return;
        };
        let Some(mut value) = self.text_value(id) else { return };
        let limit = if id == Id::ManualNameBox { NAME_MAX } else { ADDRESS_MAX };
        let mut caret = self.text_caret(id, &value);
        super::insert_str(&mut value, &mut caret, text, limit);
        self.set_text_value(id, value);
        self.text_carets.insert(id, caret);
        self.caret_epoch = Instant::now();
    }

    pub(super) fn draw_manual(&mut self, w: f32, h: f32) {
        let Some((name, address, error, editing)) = self
            .manual_edit
            .as_ref()
            .map(|edit| (edit.name.clone(), edit.address.clone(), edit.error.clone(), edit.editing.is_some()))
        else {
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
        let title = if editing { t("send.manual.edit_title") } else { t("send.manual.title") };
        self.gfx.text(title, Font::Subtitle, Rect::new(x, y, cw, 28.0), th.text, Align::Start);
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
        let (label, icon) = if editing { (t("common.save"), glyph::EDIT) } else { (t("send.manual.add"), glyph::ADD) };
        self.button(Id::ManualAdd, Rect::new(x, y, bw, 32.0), label, Some(icon), Style::Accent, true);
        self.button(Id::ManualCancel, Rect::new(x + bw + 8.0, y, bw, 32.0), t("common.cancel"), None, Style::Standard, true);
        self.gfx.pop_layer();
    }
}
