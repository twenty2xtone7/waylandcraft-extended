use std::sync::{Arc, Mutex};

use crate::{WLCState, utils::new_serial};
use smithay::reexports::{
    wayland_protocols::wp::text_input::zv3::server::{
        zwp_text_input_manager_v3 as ti_manager,
        zwp_text_input_manager_v3::ZwpTextInputManagerV3 as TiManager,
        zwp_text_input_v3::{self as ti, ZwpTextInputV3 as Ti},
    },
    wayland_server::{
        Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource,
        protocol::wl_surface::WlSurface,
    },
};

/* Which client currently has text input focus, and whether that client asked to
 * be fed committed text. Text input v3 is what applications use for anything
 * that is not a plain key press: input method commits, dead keys, CJK, emoji.
 * A nested compositor cannot run an input method engine, so committed text comes
 * from the host: Minecraft hands us the characters it already resolved.
 */
pub struct WLCTextInputState {
    inputs: Vec<Ti>,
    focus: Option<WlSurface>,
    enabled: Arc<Mutex<bool>>,
}

impl WLCTextInputState {
    pub fn new() -> Self {
        Self {
            inputs: vec![],
            focus: None,
            enabled: Arc::new(Mutex::new(false)),
        }
    }

    pub fn create_global(&self, disp: &DisplayHandle) {
        disp.create_global::<WLCState, TiManager, ()>(1, ());
    }

    pub fn is_enabled(&self) -> bool {
        *self.enabled.lock().unwrap()
    }

    /* Keyboard focus moved: tell every text input about it. */
    pub fn enter(&mut self, surface: Option<WlSurface>) {
        let previous = self.focus.take();

        if let Some(prev) = previous {
            for input in &self.inputs {
                if !input.is_alive() {
                    continue;
                }
                input.leave(&prev);
                input.done(new_serial());
            }
        }

        if let Some(s) = surface {
            for input in &self.inputs {
                if !input.is_alive() {
                    continue;
                }
                if input.client().zip(s.client()).is_some_and(|(a, b)| a == b) {
                    input.enter(&s);
                    input.done(new_serial());
                }
            }
            self.focus = Some(s);
        }
    }

    /* Hand committed text to the focused client. */
    pub fn commit_text(&mut self, text: &str) {
        if text.is_empty() || !self.is_enabled() {
            return;
        }

        let focus = match &self.focus {
            Some(f) => f.clone(),
            None => return,
        };

        for input in &self.inputs {
            if !input.is_alive() {
                continue;
            }
            if input.client().zip(focus.client()).is_some_and(|(a, b)| a == b) {
                input.commit_string(Some(text.to_string()));
                input.done(new_serial());
            }
        }
    }
}

impl GlobalDispatch<TiManager, ()> for WLCState {
    fn bind(
        _state: &mut Self,
        _handle: &DisplayHandle,
        _client: &Client,
        resource: New<TiManager>,
        _data: &(),
        data_init: &mut DataInit<'_, Self>,
    ) {
        let _manager: TiManager = data_init.init(resource, ());
    }
}

impl Dispatch<TiManager, ()> for WLCState {
    fn request(
        state: &mut Self,
        _client: &Client,
        _manager: &TiManager,
        request: ti_manager::Request,
        _data: &(),
        _disp: &DisplayHandle,
        data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            ti_manager::Request::GetTextInput { id, seat: _ } => {
                let input: Ti = data_init.init(id, ());
                state.text_input.inputs.push(input);
            }
            ti_manager::Request::Destroy => {}
            _ => unreachable!(),
        }
    }
}

impl Dispatch<Ti, ()> for WLCState {
    fn request(
        state: &mut Self,
        _client: &Client,
        _input: &Ti,
        request: ti::Request,
        _data: &(),
        _disp: &DisplayHandle,
        _data_init: &mut DataInit<'_, Self>,
    ) {
        match request {
            ti::Request::Enable | ti::Request::Disable => {}
            ti::Request::Commit => {
                // Only the focused client counts.
                *state.text_input.enabled.lock().unwrap() = state.text_input.focus.is_some();
            }
            ti::Request::Destroy => {}
            _ => {}
        }
    }

    fn destroyed(
        state: &mut Self,
        _client: smithay::reexports::wayland_server::backend::ClientId,
        input: &Ti,
        _data: &(),
    ) {
        state.text_input.inputs.retain(|i| i != input);
    }
}
