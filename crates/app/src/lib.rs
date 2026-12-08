// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! The core: events, the model, the view model and effects, with `update` and `view`. It is not
//! written yet: it holds a placeholder core, in which a press asks the engine's service for its
//! number and the helper process to count some bytes, so that every part of the program, from
//! the window to the helper, runs end to end.

#![forbid(unsafe_code)]

/// The bytes the placeholder core asks the helper to read.
pub const PLACEHOLDER_PAYLOAD: &[u8] = b"zganda";

/// Something that happened: a press in the interface, or an answer to an effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// The placeholder's button was pressed.
    Pressed,
    /// The service answered with its number.
    ServiceAnswered(u32),
    /// The helper answered with the number of bytes it read.
    HelperAnswered(u64),
    /// The helper failed; the text says how.
    HelperFailed(String),
}

/// Work the core asks the runtime to do; its answer comes back as an [`Event`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Ask the service for its number.
    AskService,
    /// Ask the helper to read these bytes.
    AskHelper(Vec<u8>),
}

/// The core's state. Its fields are private: a shell sees only the [`ViewModel`].
#[derive(Debug, Default)]
pub struct Model {
    service_answer: Option<u32>,
    helper_bytes: Option<u64>,
    helper_error: Option<String>,
}

/// What a shell shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewModel {
    /// The service's number, once it has answered.
    pub service_answer: Option<u32>,
    /// The number of bytes the helper read, once it has answered.
    pub helper_bytes: Option<u64>,
    /// How the helper failed, if it did.
    pub helper_error: Option<String>,
}

/// Applies an event to the model and returns the effects it asks for.
pub fn update(model: &mut Model, event: Event) -> Vec<Effect> {
    match event {
        Event::Pressed => vec![
            Effect::AskService,
            Effect::AskHelper(PLACEHOLDER_PAYLOAD.to_vec()),
        ],
        Event::ServiceAnswered(answer) => {
            model.service_answer = Some(answer);
            Vec::new()
        }
        Event::HelperAnswered(bytes) => {
            model.helper_bytes = Some(bytes);
            model.helper_error = None;
            Vec::new()
        }
        Event::HelperFailed(message) => {
            model.helper_error = Some(message);
            Vec::new()
        }
    }
}

/// Derives what a shell shows from the model.
#[must_use]
pub fn view(model: &Model) -> ViewModel {
    ViewModel {
        service_answer: model.service_answer,
        helper_bytes: model.helper_bytes,
        helper_error: model.helper_error.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn update_and_view_follow_the_table() {
        let mut model = Model::default();
        assert_eq!(
            update(&mut model, Event::Pressed),
            vec![
                Effect::AskService,
                Effect::AskHelper(PLACEHOLDER_PAYLOAD.to_vec())
            ]
        );
        assert_eq!(update(&mut model, Event::ServiceAnswered(42)), vec![]);
        assert_eq!(update(&mut model, Event::HelperAnswered(6)), vec![]);
        assert_eq!(
            view(&model),
            ViewModel {
                service_answer: Some(42),
                helper_bytes: Some(6),
                helper_error: None
            }
        );
    }

    #[test]
    fn a_failed_helper_is_shown_not_lost() {
        let mut model = Model::default();
        let _effects = update(&mut model, Event::HelperFailed("exited early".to_owned()));
        assert_eq!(view(&model).helper_error.as_deref(), Some("exited early"));
    }
}
