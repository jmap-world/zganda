// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Properties of names, subjects and previews.

#[cfg(test)]
mod props {
    use icu_normalizer::ComposingNormalizerBorrowed;
    use proptest::prelude::*;
    use unicode_segmentation::UnicodeSegmentation as _;
    use zganda_domain::parsed::{Tolerance, Tolerated};
    use zganda_domain::text::{
        AccountName, DisplayName, MAILBOX_NAME_MAX_OCTETS, MailboxName, PREVIEW_MAX_OCTETS,
        Preview, SUBJECT_MAX_OCTETS, Subject, TextError,
    };
    use zganda_testkit::generators::text::{
        account_name, display_name, mailbox_name, preview, subject, unicode_text,
    };

    /// Whether the clusters of `cut` are the first clusters of `whole`, each whole.
    fn clusters_are_a_prefix(cut: &str, whole: &str) -> bool {
        let cut_clusters: Vec<&str> = cut.graphemes(true).collect();
        let whole_clusters: Vec<&str> = whole.graphemes(true).collect();
        whole_clusters.starts_with(&cut_clusters)
    }

    /// Checks that `kept` is `whole` cut maximally within `max_octets` at a cluster boundary,
    /// and that `tolerances` report the cut, and only it, where it falls.
    fn check_cut(
        kept: &str,
        whole: &str,
        max_octets: usize,
        tolerances: &[Tolerated],
    ) -> Result<(), TestCaseError> {
        prop_assert!(
            kept.len() <= max_octets,
            "the kept text is within the bound"
        );
        prop_assert!(
            clusters_are_a_prefix(kept, whole),
            "the cut is at a cluster boundary"
        );
        if kept.len() == whole.len() {
            prop_assert!(tolerances.is_empty(), "text kept whole reports no cut");
        } else {
            let next = whole
                .get(kept.len()..)
                .and_then(|rest| rest.graphemes(true).next())
                .unwrap_or_default();
            prop_assert!(
                kept.len().saturating_add(next.len()) > max_octets,
                "the next cluster would pass the bound, so the cut is as late as it can be",
            );
            prop_assert_eq!(tolerances.len(), 1, "one cut is reported");
            for tolerated in tolerances {
                prop_assert_eq!(tolerated.tolerance(), Tolerance::TextCut);
                prop_assert_eq!(tolerated.offset().get(), kept.len());
            }
        }
        Ok(())
    }

    /// Checks one name type's laws on one input.
    macro_rules! name_laws {
        ($name:ident, $text:expr) => {{
            let text: &str = $text;
            if let Ok(typed) = $name::typed(text) {
                let received = $name::received(text).expect("typed text is received too");
                prop_assert_eq!(received.value(), &typed);
                prop_assert!(received.tolerances().is_empty());
            }
            if let Ok(first) = $name::received(text) {
                let second = $name::received(first.value().as_str())
                    .expect("a received name's text is received again");
                prop_assert_eq!(second.value(), first.value());
                prop_assert!(second.tolerances().is_empty());
            }
        }};
    }

    /// Checks one as-sent type's laws on one input.
    macro_rules! as_sent_laws {
        ($name:ident, $text:expr) => {{
            let text: &str = $text;
            if let Ok(typed) = $name::typed(text) {
                let received = $name::received(text);
                prop_assert_eq!(received.value(), &typed);
                prop_assert!(received.tolerances().is_empty());
            }
            let first = $name::received(text);
            let second = $name::received(first.value().as_str());
            prop_assert_eq!(second.value(), first.value());
            prop_assert!(second.tolerances().is_empty());
        }};
    }

    proptest! {
        #[test]
        fn typed_then_as_str_reads_back_the_same_name(
            mailbox in mailbox_name(),
            display in display_name(),
            account in account_name(),
        ) {
            prop_assert_eq!(MailboxName::typed(mailbox.as_str()), Ok(mailbox));
            prop_assert_eq!(DisplayName::typed(display.as_str()), Ok(display));
            prop_assert_eq!(AccountName::typed(account.as_str()), Ok(account));
        }

        #[test]
        fn typed_then_as_str_reads_back_the_same_subject_and_preview(
            subject in subject(),
            preview in preview(),
        ) {
            prop_assert_eq!(Subject::typed(subject.as_str()), Ok(subject));
            prop_assert_eq!(Preview::typed(preview.as_str()), Ok(preview));
        }

        #[test]
        fn whatever_typed_accepts_received_accepts_without_tolerance(text in unicode_text()) {
            name_laws!(MailboxName, &text);
            name_laws!(DisplayName, &text);
            name_laws!(AccountName, &text);
            as_sent_laws!(Subject, &text);
            as_sent_laws!(Preview, &text);
        }

        #[test]
        fn received_twice_changes_nothing_more(text in unicode_text()) {
            let padded = format!("{}{text}", "a".repeat(MAILBOX_NAME_MAX_OCTETS - 8));
            name_laws!(MailboxName, &padded);
            name_laws!(DisplayName, &padded);
            name_laws!(AccountName, &padded);
            as_sent_laws!(Subject, &padded);
            as_sent_laws!(Preview, &padded);
        }
    }

    proptest! {
        // Each case cuts thousands of octets three times, so the fast group runs half the usual
        // cases. The environment's count replaces this one.
        #![proptest_config(ProptestConfig::with_cases(128))]

        #[test]
        fn a_cut_never_lands_inside_a_cluster(
            padding in prop_oneof![0..=1_100_usize, 3_000..=4_200_usize],
            text in unicode_text(),
        ) {
            let input = format!("{}{text}", "a".repeat(padding));
            let normal = ComposingNormalizerBorrowed::new_nfc().normalize(&input);
            match MailboxName::received(&input) {
                Ok(name) => check_cut(
                    name.value().as_str(),
                    &normal,
                    MAILBOX_NAME_MAX_OCTETS,
                    name.tolerances(),
                )?,
                Err(problems) => {
                    let first = normal.graphemes(true).next().unwrap_or_default();
                    let expected = if normal.is_empty() {
                        TextError::Empty
                    } else {
                        prop_assert!(first.len() > MAILBOX_NAME_MAX_OCTETS);
                        TextError::TooLong
                    };
                    prop_assert_eq!(problems.first(), &expected);
                }
            }
            let preview = Preview::received(&input);
            check_cut(preview.value().as_str(), &input, PREVIEW_MAX_OCTETS, preview.tolerances())?;
            let subject = Subject::received(&input);
            check_cut(subject.value().as_str(), &input, SUBJECT_MAX_OCTETS, subject.tolerances())?;
        }
    }
}
