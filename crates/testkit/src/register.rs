// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The register of deviations and limitations of the test servers, the table of those servers,
//! and the checks that tie both to the recorded exchanges.
//!
//! A recording is a WARC file (see [`crate::warc`]). Its first record is a `warcinfo` whose block
//! is `Name: value` lines. The lines of the other records are looked at as bytes, with plain
//! loops: a recording holds protocol text that is not always UTF-8, and a regular expression is no
//! way to read a grammar.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::warc::{Record, records};

/// What stands in a recording in place of every credential.
pub const PLACEHOLDER: &str = "zganda-credential-removed";

/// The fields a `warcinfo` record must hold. `entries` may have an empty value.
const REQUIRED_FIELDS: [&str; 6] = [
    "server", "release", "image", "digest", "protocol", "entries",
];

/// The domains that RFC 2606 and RFC 6761 reserve, and the example domains, under which every
/// address in a recording must be.
const RESERVED_DOMAINS: [&str; 7] = [
    "test",
    "example",
    "invalid",
    "localhost",
    "example.com",
    "example.net",
    "example.org",
];

/// The whole register file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Register {
    /// The entries, in the order of the file.
    #[serde(default)]
    pub entry: Vec<Entry>,
}

/// One observation about a server.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// A name that no other entry has, and that the recordings which are evidence for the entry
    /// list in their `warcinfo`.
    pub id: String,
    /// Whether the server departs from a standard or cannot do something.
    pub kind: Kind,
    /// The name of the server in the server table.
    pub server: String,
    /// The release of the server that showed it.
    pub seen: String,
    /// The release that stopped showing it, once there is one.
    pub fixed: Option<String>,
    /// The standard the server departs from, or the one that asks for what it cannot do.
    pub standard: String,
    /// The part of that standard.
    pub section: String,
    /// What was seen, in one sentence.
    pub summary: String,
    /// The recordings that are evidence, as paths under `servers/exchanges/`.
    pub exchanges: Vec<String>,
}

/// The two sorts of entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// The server departs from a standard, or uses a freedom of it that a client is likely to
    /// assume away.
    Deviation,
    /// The server cannot do something, which excuses it from a live test.
    Limitation,
}

/// The server table, of which this crate reads only the names. The other fields are read by the
/// script that starts the servers.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ServerTable {
    /// One row for each server.
    pub server: Vec<ServerName>,
}

/// A row of the server table.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ServerName {
    /// The name that entries and recordings use for the server.
    pub name: String,
}

/// Reads the register file.
///
/// # Errors
///
/// When the text is not TOML, or an entry lacks a field, has an unknown field or has a kind that
/// is neither `deviation` nor `limitation`.
pub fn read_register(text: &str) -> Result<Register, toml::de::Error> {
    toml::from_str(text)
}

/// Reads the names of the servers from the server table.
///
/// # Errors
///
/// When the text is not TOML or a server has no name.
pub fn read_servers(text: &str) -> Result<ServerTable, toml::de::Error> {
    toml::from_str(text)
}

/// Every problem with one recording: its `warcinfo`, its credentials and its addresses.
///
/// Each is a line that says what is wrong and in which record. A line never repeats a credential
/// or an address, since nothing private may reach a log.
#[must_use]
pub fn check_recording(bytes: &[u8]) -> Vec<String> {
    let found = match records(bytes) {
        Ok(found) => found,
        Err(error) => return vec![format!("not a WARC file: {error}")],
    };
    let mut problems = warcinfo_problems(&found);
    problems.extend(credential_problems(&found));
    problems.extend(address_problems(&found));
    problems
}

/// Every disagreement between the register, the recordings under `corpus` and the server table.
///
/// A corpus directory that does not exist holds no recording.
#[must_use]
pub fn check_both_sides(register: &Register, servers: &ServerTable, corpus: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let mut ids = BTreeSet::new();
    for entry in &register.entry {
        if !ids.insert(entry.id.as_str()) {
            problems.push(format!("entry {}: the identifier is used twice", entry.id));
        }
        if !servers.server.iter().any(|row| row.name == entry.server) {
            problems.push(format!(
                "entry {}: the server {} is not in the server table",
                entry.id, entry.server
            ));
        }
        if entry.exchanges.is_empty() {
            problems.push(format!("entry {}: it names no recording", entry.id));
        }
        for exchange in &entry.exchanges {
            problems.extend(exchange_problems(entry, exchange, corpus));
        }
    }
    for path in recordings(corpus, &mut problems) {
        let shown = path
            .strip_prefix(corpus)
            .unwrap_or(&path)
            .display()
            .to_string();
        let Some(named) = fs::read(&path).ok().and_then(|bytes| entries_of(&bytes)) else {
            problems.push(format!("{shown}: the recording cannot be read"));
            continue;
        };
        for id in named {
            if !ids.contains(id.as_str()) {
                problems.push(format!(
                    "{shown}: it names the entry {id}, which does not exist"
                ));
            }
        }
    }
    problems
}

/// What is wrong with one exchange an entry names.
fn exchange_problems(entry: &Entry, exchange: &str, corpus: &Path) -> Vec<String> {
    let relative = Path::new(exchange);
    if !relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return vec![format!(
            "entry {}: the exchange {exchange} is not a path under the corpus",
            entry.id
        )];
    }
    let mut problems = Vec::new();
    match fs::read(corpus.join(relative)) {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            problems.push(format!(
                "entry {}: the exchange {exchange} does not exist",
                entry.id
            ));
        }
        Err(error) => {
            problems.push(format!(
                "entry {}: the exchange {exchange} cannot be read: {}",
                entry.id,
                error.kind()
            ));
        }
        Ok(bytes) => match entries_of(&bytes) {
            None => problems.push(format!(
                "entry {}: the exchange {exchange} has no warcinfo with entries",
                entry.id
            )),
            Some(named) if !named.contains(&entry.id) => problems.push(format!(
                "entry {}: the exchange {exchange} does not name it in its warcinfo",
                entry.id
            )),
            Some(_) => {}
        },
    }
    if entry.fixed.is_some() && !has_release_in_name(relative, &entry.server) {
        problems.push(format!(
            "entry {}: it is fixed, so the exchange {exchange} must carry the release in its \
             name, as <exchange>.{}-<release>.warc",
            entry.id, entry.server
        ));
    }
    problems
}

/// Whether the file name is `<exchange>.<server>-<release>.warc`, with a release.
fn has_release_in_name(path: &Path, server: &str) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let Some(stem) = name.strip_suffix(".warc") else {
        return false;
    };
    let marker = format!(".{server}-");
    stem.split_once(&marker)
        .is_some_and(|(_, release)| !release.is_empty())
}

/// The `.warc` files under `root`, in the order of their paths. A directory that is missing has
/// none; one that cannot be read is a problem.
fn recordings(root: &Path, problems: &mut Vec<String>) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let listing = match fs::read_dir(&directory) {
            Ok(listing) => listing,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => {
                problems.push(format!(
                    "{}: the directory cannot be read: {}",
                    directory.display(),
                    error.kind()
                ));
                continue;
            }
        };
        for item in listing.flatten() {
            let path = item.path();
            if path.is_dir() {
                pending.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "warc")
            {
                found.push(path);
            } else {
                // Not a recording: the directory holds only what `exchanges.toml` says.
            }
        }
    }
    found.sort();
    found
}

/// The ids in the `entries` field of a recording's first record, or `None` when the first record
/// is no `warcinfo` or has no such field, or the file is not WARC.
fn entries_of(bytes: &[u8]) -> Option<Vec<String>> {
    let found = records(bytes).ok()?;
    let first = found.first()?;
    if !is_type(first, "warcinfo") {
        return None;
    }
    let value = field(first.block, "entries")?;
    Some(
        value
            .split(|byte| *byte == b',')
            .map(<[u8]>::trim_ascii)
            .filter(|id| !id.is_empty())
            .map(|id| String::from_utf8_lossy(id).into_owned())
            .collect(),
    )
}

/// Whether the record's `WARC-Type` is `kind`.
fn is_type(record: &Record<'_>, kind: &str) -> bool {
    record
        .header("WARC-Type")
        .is_some_and(|value| value.eq_ignore_ascii_case(kind.as_bytes()))
}

/// The value of the first `Name: value` line of a block that has that name, without the blanks
/// around it.
fn field<'a>(block: &'a [u8], name: &str) -> Option<&'a [u8]> {
    lines(block).find_map(|line| {
        let (head, value) = split_once(line, b':')?;
        head.trim_ascii()
            .eq_ignore_ascii_case(name.as_bytes())
            .then(|| value.trim_ascii())
    })
}

/// The lines of a block, without their line ends and without the empty ones.
fn lines(block: &[u8]) -> impl Iterator<Item = &[u8]> {
    block
        .split(|byte| *byte == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .filter(|line| !line.is_empty())
}

/// The bytes before and after the first `separator`.
fn split_once(line: &[u8], separator: u8) -> Option<(&[u8], &[u8])> {
    let at = line.iter().position(|byte| *byte == separator)?;
    let (head, tail) = line.split_at(at);
    Some((head, tail.get(1..)?))
}

/// The first record must be a `warcinfo`, with every field the checks rely on.
fn warcinfo_problems(found: &[Record<'_>]) -> Vec<String> {
    let Some(first) = found.first() else {
        return vec!["the file holds no record".to_owned()];
    };
    if !is_type(first, "warcinfo") {
        return vec!["record 1: the first record is not a warcinfo".to_owned()];
    }
    REQUIRED_FIELDS
        .iter()
        .filter(|name| field(first.block, name).is_none())
        .map(|name| format!("record 1: the warcinfo has no {name} field"))
        .collect()
}

/// What a line says when it signs in with a mechanism other than PLAIN: this check reads only
/// PLAIN, so such a line is refused instead of passed.
const UNCHECKED_MECHANISM: &str =
    "an AUTH or AUTHENTICATE mechanism other than PLAIN is used and cannot be checked";

/// What a client is waiting to send after an `AUTHENTICATE PLAIN` or `AUTH PLAIN` that carried no
/// initial response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waiting {
    /// Nothing: the next line is an ordinary one.
    Nothing,
    /// The client's next line is IMAP's response to a continuation.
    Imap,
    /// The client's next line is SMTP's response to a 334.
    Smtp,
    /// The client's next line answers the challenge of a `ManageSieve` server.
    Sieve,
}

/// Every credential in a client's bytes that is not the placeholder. The client's bytes are the
/// `request` records; the server's `response` records say whether a prompt was answered.
fn credential_problems(found: &[Record<'_>]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut waiting = Waiting::Nothing;
    for (index, record) in found.iter().enumerate() {
        let number = index.saturating_add(1);
        if is_type(record, "request") {
            for line in lines(record.block) {
                if let Some(form) = credential_in(line, &mut waiting) {
                    problems.push(format!("record {number}: {form}"));
                }
            }
        } else if is_type(record, "response") {
            for line in lines(record.block) {
                waiting = after_server_line(waiting, line);
            }
        } else {
            // A `warcinfo` or any other record holds no client bytes.
        }
    }
    problems
}

/// Whether a credential field is the placeholder, with quotes around it allowed.
fn is_placeholder(value: &[u8]) -> bool {
    unquoted(value) == PLACEHOLDER.as_bytes()
}

/// A word without the double quotes around it.
fn unquoted(word: &[u8]) -> &[u8] {
    word.strip_prefix(b"\"")
        .and_then(|inner| inner.strip_suffix(b"\""))
        .unwrap_or(word)
}

/// Whether the word, if there is one, is `text`, whatever the case and the quotes.
fn is_word(candidate: Option<&[u8]>, text: &str) -> bool {
    candidate.is_some_and(|word| unquoted(word).eq_ignore_ascii_case(text.as_bytes()))
}

/// Checks one client line. It returns what kind of credential the line holds when that is not
/// the placeholder, and sets what the line leaves the client waiting to send.
fn credential_in(line: &[u8], waiting: &mut Waiting) -> Option<&'static str> {
    let before = std::mem::replace(waiting, Waiting::Nothing);
    if before != Waiting::Nothing {
        return (!is_placeholder(line)).then_some(match before {
            Waiting::Imap | Waiting::Nothing => {
                "an IMAP AUTHENTICATE PLAIN response is not the placeholder"
            }
            Waiting::Smtp => "an SMTP AUTH PLAIN response is not the placeholder",
            Waiting::Sieve => "a ManageSieve AUTHENTICATE response is not the placeholder",
        });
    }
    if let Some(found) = authorization_in(line) {
        return Some(found);
    }
    let words: Vec<&[u8]> = line
        .split(|byte| *byte == b' ')
        .filter(|word| !word.is_empty())
        .collect();
    let at = |index: usize| words.get(index).copied();
    if is_word(at(0), "AUTH") {
        if !is_word(at(1), "PLAIN") {
            return Some(UNCHECKED_MECHANISM);
        }
        return argument_or_wait(
            at(2),
            Waiting::Smtp,
            waiting,
            "an SMTP AUTH PLAIN argument is not the placeholder",
        );
    }
    if is_word(at(0), "AUTHENTICATE") {
        if !is_word(at(1), "PLAIN") {
            return Some(UNCHECKED_MECHANISM);
        }
        return argument_or_wait(
            at(2),
            Waiting::Sieve,
            waiting,
            "a ManageSieve AUTHENTICATE argument is not the placeholder",
        );
    }
    if is_word(at(1), "LOGIN") {
        // A literal puts the value on a later line, and a missing word leaves nothing to check.
        return match (at(2), at(3)) {
            (Some(user), Some(password)) if !is_literal(user) && !is_literal(password) => {
                (!is_placeholder(password))
                    .then_some("an IMAP LOGIN password is not the placeholder")
            }
            _ => Some("an IMAP LOGIN has no password word, or a literal, and cannot be checked"),
        };
    }
    if is_word(at(1), "AUTHENTICATE") {
        if !is_word(at(2), "PLAIN") {
            return Some(UNCHECKED_MECHANISM);
        }
        return argument_or_wait(
            at(3),
            Waiting::Imap,
            waiting,
            "an IMAP AUTHENTICATE PLAIN initial response is not the placeholder",
        );
    }
    None
}

/// Whether a word is an IMAP literal marker, `{n}` or `{n+}`.
fn is_literal(word: &[u8]) -> bool {
    word.starts_with(b"{")
}

/// The check of an argument that follows `PLAIN`, or the wait for the line that carries it.
fn argument_or_wait(
    argument: Option<&[u8]>,
    wait: Waiting,
    waiting: &mut Waiting,
    form: &'static str,
) -> Option<&'static str> {
    if let Some(value) = argument {
        return (!is_placeholder(value)).then_some(form);
    }
    *waiting = wait;
    None
}

/// The credentials of an HTTP `Authorization` or `Proxy-Authorization` header line: what follows
/// the scheme.
fn authorization_in(line: &[u8]) -> Option<&'static str> {
    let (name, rest) = split_once(line, b':')?;
    let header = name.trim_ascii();
    if !(header.eq_ignore_ascii_case(b"authorization")
        || header.eq_ignore_ascii_case(b"proxy-authorization"))
    {
        return None;
    }
    let value = rest.trim_ascii();
    // A value with no space after the scheme is not split: all of it is taken as the credential,
    // so that a token written without a scheme is not let through.
    let credentials = split_once(value, b' ').map_or(value, |(_scheme, after)| after.trim_ascii());
    (!credentials.is_empty() && credentials != PLACEHOLDER.as_bytes())
        .then_some("an HTTP Authorization credential is not the placeholder")
}

/// What the server's line says about the wait: a prompt keeps it, any other line ends it.
fn after_server_line(waiting: Waiting, line: &[u8]) -> Waiting {
    let prompted = match waiting {
        Waiting::Nothing => return Waiting::Nothing,
        // An untagged line may come before the continuation request.
        Waiting::Imap => line.starts_with(b"+") || line.starts_with(b"*"),
        Waiting::Smtp => line.starts_with(b"334"),
        Waiting::Sieve => line.starts_with(b"\"") || line.starts_with(b"{"),
    };
    if prompted { waiting } else { Waiting::Nothing }
}

/// Every address in a block at a domain that is not reserved.
fn address_problems(found: &[Record<'_>]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, record) in found.iter().enumerate() {
        let number = index.saturating_add(1);
        for at in record
            .block
            .iter()
            .enumerate()
            .filter_map(|(at, byte)| (*byte == b'@').then_some(at))
        {
            if has_foreign_domain(record.block, at) {
                problems.push(format!(
                    "record {number}: an address at byte {at} of the block is not at a reserved \
                     domain"
                ));
            }
        }
    }
    problems
}

/// Whether the `@` at `at` has a local part before it and a domain after it that is not
/// reserved.
fn has_foreign_domain(block: &[u8], at: usize) -> bool {
    let has_local = block
        .get(..at)
        .and_then(|before| before.last())
        .is_some_and(|byte| is_local_byte(*byte));
    if !has_local {
        return false;
    }
    let Some(after) = block.get(at.saturating_add(1)..) else {
        return false;
    };
    let length = after
        .iter()
        .take_while(|byte| is_domain_byte(**byte))
        .count();
    let mut domain = after.get(..length).unwrap_or_default();
    while let Some(trimmed) = domain.strip_suffix(b".") {
        domain = trimmed;
    }
    !domain.is_empty() && !RESERVED_DOMAINS.iter().any(|name| is_under(domain, name))
}

/// Whether `domain` is `reserved` or a subdomain of it, whatever the case.
fn is_under(domain: &[u8], reserved: &str) -> bool {
    let reserved_bytes = reserved.as_bytes();
    let Some(cut) = domain.len().checked_sub(reserved_bytes.len()) else {
        return false;
    };
    let (head, tail) = domain.split_at(cut);
    tail.eq_ignore_ascii_case(reserved_bytes) && (head.is_empty() || head.ends_with(b"."))
}

/// A byte that may end the local part of an address.
const fn is_local_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'%' | b'+' | b'-') || byte >= 0x80
}

/// A byte that may be in the domain of an address. Bytes outside ASCII count, so that a domain
/// in another script is looked at and refused, not cut short.
const fn is_domain_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-') || byte >= 0x80
}
