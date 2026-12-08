// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

//! A corpus and its messages: the draws for one index, put together by `mail-builder`. Every
//! value the library would otherwise take from the clock or the host, the `Date` and the
//! `Message-ID`, is supplied, and each body is handed over already encoded, with its
//! `Content-Transfer-Encoding` set, so that the library writes it as given.

use mail_builder::MessageBuilder;
use mail_builder::headers::address::Address as BuilderAddress;
use mail_builder::headers::content_type::ContentType;
use mail_builder::mime::MimePart;
use rand::RngExt as _;
use rand::seq::IndexedRandom as _;
use rand_pcg::Pcg64;

use crate::body;
use crate::mix::Mix;
use crate::record::{Address, ENCODINGS, KEYWORDS, Leaf, MAILBOXES, Part, Record};
use crate::stream::{Tag, chance, pick, stream};
use crate::words::{SCRIPTS, Script};

/// The first second a message may be dated: 2000-01-01T00:00:00Z.
const FIRST_DATE: u64 = 946_684_800;
/// The last second a message may be dated: 9999-12-31T23:59:59Z, the last a four-digit year
/// writes.
const LAST_DATE: u64 = 253_402_300_799;
/// The seconds between the dates of two neighbouring indices, on average.
const DATE_SPACING: u64 = 300;
/// The indices dated at `DATE_SPACING`, each later than every index before it: from 2000 to
/// about the year 7100. Those after share the rest of the range up to `LAST_DATE`.
const SPACED_INDICES: u64 = 1 << 29;

/// The messages of one seed and mix. A message depends on the seed, the mix and its index alone,
/// so any index can be made in any order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corpus {
    seed: u64,
    mix: Mix,
}

/// One generated message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// The message, in RFC 5322 and MIME, with CRLF line ends.
    pub bytes: Vec<u8>,
    /// What the bytes were made from.
    pub record: Record,
    /// Each leaf's content once its transfer encoding is undone, in the depth-first order of
    /// the record's parts. Kept apart from the record, so that a caller who keeps many records
    /// keeps no bodies.
    pub leaves: Vec<Vec<u8>>,
}

impl Corpus {
    /// The corpus of `seed`, drawn in the proportions of `mix`.
    #[must_use]
    pub const fn new(seed: u64, mix: Mix) -> Self {
        Self { seed, mix }
    }

    /// Message `index` of the corpus. A pure function: the same corpus and index give the same
    /// message, whatever was made before.
    #[must_use]
    pub fn message(&self, index: u64) -> Message {
        let seed = self.seed;
        let draw = |tag| stream(seed, index, 0, tag);
        let script = pick(&mut draw(Tag::Script), &SCRIPTS, &self.mix.script_weights);

        let from = address(&mut draw(Tag::Sender), script);
        let mut recipients = draw(Tag::Recipients);
        let to_count = recipients.random_range(1..=3_usize);
        let to = std::iter::repeat_with(|| address(&mut recipients, script))
            .take(to_count)
            .collect::<Vec<_>>();
        let cc_count = recipients.random_range(0..=2_usize);
        let cc = std::iter::repeat_with(|| address(&mut recipients, script))
            .take(cc_count)
            .collect::<Vec<_>>();
        let subject = subject(&mut draw(Tag::Subject), script);
        let date = date(&mut draw(Tag::Date), index);
        let message_id = format!("{index:016x}.{seed:016x}@zganda.example");
        let mailbox = pick(
            &mut draw(Tag::Mailbox),
            &MAILBOXES,
            &self.mix.mailbox_weights,
        );
        let mut keyword_draws = draw(Tag::Keywords);
        let keywords = KEYWORDS
            .iter()
            .zip(self.mix.keyword_per_mille)
            .filter(|&(_, per_mille)| chance(&mut keyword_draws, per_mille))
            .map(|(&keyword, _)| keyword)
            .collect();

        let text = body::text(&mut draw(Tag::Text), script, self.mix.paragraph_count_max);
        let drawn = pick(
            &mut draw(Tag::Encoding),
            &ENCODINGS,
            &self.mix.encoding_weights,
        );
        let (encoding, encoded) = body::encode(&text, drawn);
        let charset = body::charset(&text);
        let part = MimePart::new(
            ContentType::new("text/plain").attribute("charset", charset),
            encoded,
        )
        .transfer_encoding(encoding.as_str());

        let mut builder = MessageBuilder::new()
            .message_id(message_id.as_str())
            .date(date)
            .from(builder_address(&from))
            .to(BuilderAddress::new_list(
                to.iter().map(builder_address).collect(),
            ));
        if !cc.is_empty() {
            builder = builder.cc(BuilderAddress::new_list(
                cc.iter().map(builder_address).collect(),
            ));
        }
        let mut bytes = Vec::new();
        builder
            .subject(subject.as_str())
            .body(part)
            .serialize(&mut bytes);

        let record = Record {
            index,
            from,
            to,
            cc,
            subject,
            date,
            message_id,
            in_reply_to: None,
            references: Vec::new(),
            mailbox,
            keywords,
            size: octets(bytes.len()),
            body: Part::Leaf(Leaf {
                content_type: "text/plain".to_owned(),
                charset: Some(charset.to_owned()),
                encoding,
                file_name: None,
                decoded_length: octets(text.len()),
            }),
        };
        Message {
            bytes,
            record,
            leaves: vec![text.into_bytes()],
        }
    }
}

/// A length in octets as the record holds it.
fn octets(length: usize) -> u64 {
    u64::try_from(length).expect("a length in memory fits in 64 bits")
}

/// A person writing in `script`, at a numbered address under a domain RFC 2606 reserves.
fn address(rng: &mut Pcg64, script: Script) -> Address {
    const DOMAINS: [&str; 3] = ["example.org", "example.net", "example.com"];
    let words = script.words();
    let given = *words
        .given
        .choose(rng)
        .expect("every script has given names");
    let family = *words
        .family
        .choose(rng)
        .expect("every script has family names");
    let number = rng.random_range(0..1000_u32);
    let domain = *DOMAINS
        .choose(rng)
        .expect("the list of domains is not empty");
    let name = if words.family_first {
        format!("{family}{given}")
    } else {
        format!("{given} {family}")
    };
    Address {
        name,
        email: format!("user{number}@{domain}"),
    }
}

fn builder_address(address: &Address) -> BuilderAddress<'_> {
    BuilderAddress::new_address(Some(address.name.as_str()), address.email.as_str())
}

/// Two to six of the script's words.
fn subject(rng: &mut Pcg64, script: Script) -> String {
    let words = script.words();
    let count = rng.random_range(2..=6_usize);
    std::iter::repeat_with(|| {
        *words
            .words
            .choose(rng)
            .expect("every script has a list of words")
    })
    .take(count)
    .collect::<Vec<_>>()
    .join(words.space)
}

/// The date of message `index`, in Unix seconds. The first `SPACED_INDICES` indices each get a
/// second of their own window of `DATE_SPACING` seconds, so each is dated after every lower
/// index; later indices are spread over what is left up to `LAST_DATE`, never later than it, by
/// a product computed in 128 bits that cannot overflow.
fn date(rng: &mut Pcg64, index: u64) -> i64 {
    let offset = if index < SPACED_INDICES {
        index
            .checked_mul(DATE_SPACING)
            .and_then(|start| start.checked_add(rng.random_range(0..DATE_SPACING)))
            .expect("a spaced index's offset is below 2^38")
    } else {
        let spaced = SPACED_INDICES.strict_mul(DATE_SPACING);
        let rest = LAST_DATE.strict_sub(FIRST_DATE).strict_sub(spaced);
        let product = u128::from(index.strict_sub(SPACED_INDICES)).strict_mul(u128::from(rest));
        let share =
            u64::try_from(product.wrapping_shr(64)).expect("the high half of a u128 fits in a u64");
        spaced.strict_add(share)
    };
    i64::try_from(FIRST_DATE.strict_add(offset)).expect("a date up to the year 9999 fits in an i64")
}
