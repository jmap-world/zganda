// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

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

    /// One line per field, written for this test: the snapshot is read by a person in review, so
    /// it is not a serialised form of the view model.
    fn shown(view: &ViewModel) -> String {
        let service_answer = view
            .service_answer
            .map_or_else(|| "none".to_owned(), |answer| answer.to_string());
        let helper_bytes = view
            .helper_bytes
            .map_or_else(|| "none".to_owned(), |bytes| bytes.to_string());
        let helper_error = view.helper_error.as_deref().unwrap_or("none");
        format!(
            "service answer: {service_answer}\nhelper bytes: {helper_bytes}\nhelper error: {helper_error}\n"
        )
    }

    #[test]
    fn the_view_after_a_press_and_both_answers_reads_as_reviewed() {
        let mut model = Model::default();
        for event in [
            Event::Pressed,
            Event::ServiceAnswered(42),
            Event::HelperAnswered(6),
        ] {
            let _effects = update(&mut model, event);
        }
        insta::assert_snapshot!(shown(&view(&model)));
    }

    #[test]
    fn a_failed_helper_is_shown_not_lost() {
        let mut model = Model::default();
        let _effects = update(&mut model, Event::HelperFailed("exited early".to_owned()));
        assert_eq!(view(&model).helper_error.as_deref(), Some("exited early"));
    }
}

#[cfg(test)]
mod models {
    use proptest::prelude::*;
    use proptest_state_machine::{ReferenceStateMachine, StateMachineTest, prop_state_machine};

    use super::*;

    /// What a shell should show after `event`, written as the plainest form of the table.
    fn expected(view: ViewModel, event: &Event) -> ViewModel {
        match event {
            Event::Pressed => view,
            Event::ServiceAnswered(answer) => ViewModel {
                service_answer: Some(*answer),
                ..view
            },
            Event::HelperAnswered(bytes) => ViewModel {
                helper_bytes: Some(*bytes),
                helper_error: None,
                ..view
            },
            Event::HelperFailed(message) => ViewModel {
                helper_error: Some(message.clone()),
                ..view
            },
        }
    }

    /// The reference: the view model a shell should see, kept by `expected`.
    struct Table;

    impl ReferenceStateMachine for Table {
        type State = ViewModel;
        type Transition = Event;

        fn init_state() -> BoxedStrategy<ViewModel> {
            Just(ViewModel {
                service_answer: None,
                helper_bytes: None,
                helper_error: None,
            })
            .boxed()
        }

        // Every event can arrive in every state: answers come back in any order.
        fn transitions(_state: &ViewModel) -> BoxedStrategy<Event> {
            prop_oneof![
                Just(Event::Pressed),
                any::<u32>().prop_map(Event::ServiceAnswered),
                any::<u64>().prop_map(Event::HelperAnswered),
                "[a-z ]{0,12}".prop_map(Event::HelperFailed),
            ]
            .boxed()
        }

        fn apply(state: ViewModel, transition: &Event) -> ViewModel {
            expected(state, transition)
        }
    }

    /// The system under test: the real `update` on a real `Model`.
    struct CoreUnderTest;

    impl StateMachineTest for CoreUnderTest {
        type SystemUnderTest = Model;
        type Reference = Table;

        fn init_test(_ref_state: &ViewModel) -> Model {
            Model::default()
        }

        fn apply(mut state: Model, _ref_state: &ViewModel, transition: Event) -> Model {
            let wanted = if transition == Event::Pressed {
                vec![
                    Effect::AskService,
                    Effect::AskHelper(PLACEHOLDER_PAYLOAD.to_vec()),
                ]
            } else {
                Vec::new()
            };
            let effects = update(&mut state, transition);
            assert_eq!(
                effects, wanted,
                "a press asks for both effects, any other event for none"
            );
            state
        }

        fn check_invariants(state: &Model, ref_state: &ViewModel) {
            assert_eq!(view(state), *ref_state, "the view follows the table");
        }
    }

    prop_state_machine! {
        #[test]
        fn update_agrees_with_the_table_after_every_event(sequential 1..30 => CoreUnderTest);
    }
}
