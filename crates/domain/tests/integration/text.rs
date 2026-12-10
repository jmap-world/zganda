// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! Properties of names, subjects and previews.

#[cfg(test)]
mod props {
    use icu_normalizer::ComposingNormalizerBorrowed;
    use proptest::prelude::*;
    use unicode_segmentation::UnicodeSegmentation as _;
    use zganda_domain::parsed::Tolerance;
    use zganda_domain::text::{
        AccountName, DisplayName, MAILBOX_NAME_MAX_OCTETS, MailboxName, Preview, Subject,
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

        #[test]
        fn a_cut_never_lands_inside_a_cluster(padding in 0..=1_100_usize, text in unicode_text()) {
            let input = format!("{}{text}", "a".repeat(padding));
            let normal = ComposingNormalizerBorrowed::new_nfc().normalize(&input);
            if let Ok(name) = MailboxName::received(&input) {
                prop_assert!(clusters_are_a_prefix(name.value().as_str(), &normal));
                for tolerated in name.tolerances() {
                    prop_assert_eq!(tolerated.tolerance(), Tolerance::TextCut);
                    prop_assert_eq!(tolerated.offset().get(), name.value().as_str().len());
                }
            }
            let preview = Preview::received(&input);
            prop_assert!(clusters_are_a_prefix(preview.value().as_str(), &input));
            let subject = Subject::received(&input);
            prop_assert!(clusters_are_a_prefix(subject.value().as_str(), &input));
        }
    }
}
