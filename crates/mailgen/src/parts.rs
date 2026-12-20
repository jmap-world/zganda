// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The MIME tree of a message: one text part, a text and its HTML twin as
//! `multipart/alternative`, or a body and attachments as `multipart/mixed`. Each part is built
//! twice over, once for `mail-builder` and once for the record, from the same values.
//!
//! Each part draws from generators of its own ordinal, fixed by its role and not by its position
//! in the tree, so that the shape of one message changes no draw of a part they share.

use mail_builder::headers::content_type::ContentType;
use mail_builder::mime::{BodyPart, MimePart};
use rand::RngExt as _;
use rand::seq::IndexedRandom as _;

use crate::body;
use crate::mix::Mix;
use crate::record::{ENCODINGS, Encoding, Leaf, Multipart, Part};
use crate::stream::{Tag, chance, pick, stream};
use crate::words::Script;

/// The ordinal of the plain text part.
const PLAIN: u32 = 0;
/// The ordinal of the HTML part.
const HTML: u32 = 1;
/// The ordinal of the first attachment; the others follow it.
const FIRST_ATTACHMENT: u32 = 2;

/// The chance, per mille, that the body of a `multipart/mixed` message is a
/// `multipart/alternative` and not a plain text part.
const NESTED_ALTERNATIVE_PER_MILLE: u32 = 500;

/// The form of a message's body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// One `text/plain` part.
    Plain,
    /// `multipart/alternative`: the text and its HTML twin.
    Alternative,
    /// `multipart/mixed`: a body, then one or more attachments.
    Mixed,
}

/// Every shape, in the order `Mix::shape_weights` gives their weights.
pub(crate) const SHAPES: [Shape; 3] = [Shape::Plain, Shape::Alternative, Shape::Mixed];

/// The media types of attachments, each with the extension its file name ends in.
const ATTACHMENT_KINDS: [(&str, &str); 5] = [
    ("application/pdf", "pdf"),
    ("image/png", "png"),
    ("image/jpeg", "jpg"),
    ("application/zip", "zip"),
    ("application/octet-stream", "bin"),
];

/// A part as `mail-builder` takes it, the record of it, and the decoded content of its leaves
/// in depth-first order.
#[derive(Debug)]
pub(crate) struct Built {
    pub mime: MimePart<'static>,
    pub part: Part,
    pub leaves: Vec<Vec<u8>>,
}

/// What every part of one message is drawn from.
struct Draw<'m> {
    seed: u64,
    index: u64,
    mix: &'m Mix,
    script: Script,
}

/// The body of message `index`, in `script`.
#[must_use]
pub(crate) fn body(seed: u64, index: u64, mix: &Mix, script: Script) -> Built {
    let draw = Draw {
        seed,
        index,
        mix,
        script,
    };
    let text = body::text(
        &mut stream(seed, index, PLAIN, Tag::Text),
        script,
        mix.paragraph_count_max,
    );
    match pick(
        &mut stream(seed, index, 0, Tag::Shape),
        &SHAPES,
        &mix.shape_weights,
    ) {
        Shape::Plain => draw.text_leaf(&text, "text/plain", PLAIN),
        Shape::Alternative => draw.alternative(&text, 0),
        Shape::Mixed => draw.mixed(&text),
    }
}

impl Draw<'_> {
    /// The boundary of the multipart at `depth`: a pure function of the seed, the index and the
    /// depth, so that no clock decides it. Neither base64 nor the words of any script hold a
    /// hyphen, so no body line can begin with it.
    fn boundary(&self, depth: u32) -> String {
        format!("zg-{:016x}-{:016x}-{depth}", self.seed, self.index)
    }

    fn multipart(&self, subtype: Multipart, depth: u32, children: Vec<Built>) -> Built {
        let media_type = match subtype {
            Multipart::Alternative => "multipart/alternative",
            Multipart::Mixed => "multipart/mixed",
        };
        let mut mimes = Vec::with_capacity(children.len());
        let mut parts = Vec::with_capacity(children.len());
        let mut leaves = Vec::new();
        for child in children {
            mimes.push(child.mime);
            parts.push(child.part);
            leaves.extend(child.leaves);
        }
        Built {
            mime: MimePart::new(
                ContentType::new(media_type).attribute("boundary", self.boundary(depth)),
                BodyPart::Multipart(mimes),
            ),
            part: Part::Multipart { subtype, parts },
            leaves,
        }
    }

    /// A text part holding `text`, in the transfer encoding drawn for part `ordinal`.
    fn text_leaf(&self, text: &str, media_type: &'static str, ordinal: u32) -> Built {
        let drawn = pick(
            &mut stream(self.seed, self.index, ordinal, Tag::Encoding),
            &ENCODINGS,
            &self.mix.encoding_weights,
        );
        let (encoding, encoded) = body::encode(text, drawn);
        let charset = body::charset(text);
        Built {
            mime: MimePart::new(
                ContentType::new(media_type).attribute("charset", charset),
                encoded,
            )
            .transfer_encoding(encoding.as_str()),
            part: Part::Leaf(Leaf {
                content_type: media_type.to_owned(),
                charset: Some(charset.to_owned()),
                encoding,
                file_name: None,
                decoded_length: octets(text.len()),
            }),
            leaves: vec![text.as_bytes().to_vec()],
        }
    }

    fn alternative(&self, text: &str, depth: u32) -> Built {
        let html = body::html(text);
        self.multipart(
            Multipart::Alternative,
            depth,
            vec![
                self.text_leaf(text, "text/plain", PLAIN),
                self.text_leaf(&html, "text/html", HTML),
            ],
        )
    }

    fn mixed(&self, text: &str) -> Built {
        let nested = chance(
            &mut stream(self.seed, self.index, 0, Tag::MixedBody),
            NESTED_ALTERNATIVE_PER_MILLE,
        );
        let first = if nested {
            self.alternative(text, 1)
        } else {
            self.text_leaf(text, "text/plain", PLAIN)
        };
        let count = stream(self.seed, self.index, 0, Tag::AttachmentCount)
            .random_range(1..=self.mix.attachment_count_max.max(1));
        let children = std::iter::once(first)
            .chain((0..count).map(|number| self.attachment(FIRST_ATTACHMENT.strict_add(number))))
            .collect();
        self.multipart(Multipart::Mixed, 0, children)
    }

    /// An attachment of random bytes, in base64, named with one or two of the script's words and
    /// an extension that fits its media type. A name beyond ASCII is written with RFC 2231.
    fn attachment(&self, ordinal: u32) -> Built {
        let draw = |tag| stream(self.seed, self.index, ordinal, tag);
        let &(media_type, extension) = ATTACHMENT_KINDS
            .choose(&mut draw(Tag::AttachmentKind))
            .expect("the list of attachment kinds is not empty");
        let words = self.script.words();
        let mut naming = draw(Tag::AttachmentName);
        let word_count = naming.random_range(1..=2_usize);
        let stem = std::iter::repeat_with(|| {
            *words
                .words
                .choose(&mut naming)
                .expect("every script has a list of words")
        })
        .take(word_count)
        .collect::<Vec<_>>()
        .join(words.space);
        let file_name = format!("{stem}.{extension}");
        let size = draw(Tag::AttachmentSize).random_range(1..=self.mix.attachment_size_max.max(1));
        let mut content =
            vec![0_u8; usize::try_from(size).expect("an attachment's size fits in memory")];
        draw(Tag::AttachmentBytes).fill(content.as_mut_slice());
        Built {
            mime: MimePart::new(
                ContentType::new(media_type),
                BodyPart::Binary(body::base64_lines(&content).into_bytes().into()),
            )
            .transfer_encoding(Encoding::Base64.as_str())
            .attachment(file_name.clone()),
            part: Part::Leaf(Leaf {
                content_type: media_type.to_owned(),
                charset: None,
                encoding: Encoding::Base64,
                file_name: Some(file_name),
                decoded_length: octets(content.len()),
            }),
            leaves: vec![content],
        }
    }
}

/// A length in octets as the record holds it.
#[must_use]
pub(crate) fn octets(length: usize) -> u64 {
    u64::try_from(length).expect("a length in memory fits in 64 bits")
}
