//! Whose turn it is: of the forms on the desktop only the one pressed last has the keys, and each is
//! drawn with its own look of the window.

use super::*;

impl DeskForms {
    /// A press gives the keys to the form under it; one over neither (a list dropped down) leaves them.
    pub(crate) fn turn(&mut self, ctx: &egui::Context) {
        let pressed = ctx.input(|input| input.pointer.any_pressed().then(|| input.pointer.interact_pos()).flatten());
        let Some(at) = pressed else { return };
        if let Some(name) = self.floats.iter().copied().find(|name| qnc_float_panels::is_at(ctx, name, true, at)) {
            self.active = Some(name);
        } else if ctx.layer_id_at(at).is_some_and(|layer| layer.order <= egui::Order::Middle) && !self.shown.is_empty() {
            self.active = None;
        }
    }

    /// Draws the form `name` with its own look, and without the keys when they are another's.
    pub(crate) fn with<R>(&mut self, ctx: &egui::Context, name: &str, keys: bool, draw: impl FnOnce(&mut Form) -> R) -> Option<R> {
        let form = self.made.get_mut(name)?;
        let desk = ctx.style();
        if let Some(own) = self.looks.get(name) {
            ctx.set_style(own.clone());
        }
        let held = (!keys).then(|| ctx.input_mut(|input| {
            let (keys, rest) = std::mem::take(&mut input.events).into_iter().partition(is_key);
            input.events = rest;
            keys
        }));
        let answer = draw(form);
        if let Some(keys) = held {
            ctx.input_mut(|input| input.events.extend::<Vec<egui::Event>>(keys));
        }
        self.looks.insert(name.to_string(), ctx.style());
        ctx.set_style(desk);
        Some(answer)
    }
}

fn is_key(event: &egui::Event) -> bool {
    use egui::Event::*;
    matches!(event, Key { .. } | Text(_) | Copy | Cut | Paste(_) | Ime(_))
}
