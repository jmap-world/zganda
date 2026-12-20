// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The words and names each script writes with: short lists written for this crate, in NFC, so
//! that the output depends on no data of anyone else and changes only when these lists do.
//!
//! Every word of `LatinDiacritics` carries a letter beyond ASCII, and every word of `Japanese`
//! a kana, so that a subject's script can be read back from its characters.

/// A writing system the generator writes subjects, names and bodies in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Script {
    /// English words in ASCII.
    Latin,
    /// Words of European languages with letters beyond ASCII.
    LatinDiacritics,
    /// Russian words.
    Cyrillic,
    /// Arabic words, written right to left.
    Arabic,
    /// Hebrew words, written right to left.
    Hebrew,
    /// Chinese words, with no space between them.
    Chinese,
    /// Japanese words with kana, with no space between them.
    Japanese,
}

/// Every script, in the order `Mix::script_weights` gives their weights.
pub(crate) const SCRIPTS: [Script; 7] = [
    Script::Latin,
    Script::LatinDiacritics,
    Script::Cyrillic,
    Script::Arabic,
    Script::Hebrew,
    Script::Chinese,
    Script::Japanese,
];

/// The lists of one script.
#[derive(Debug)]
pub(crate) struct Lists {
    pub(crate) words: [&'static str; 12],
    pub(crate) given: [&'static str; 6],
    pub(crate) family: [&'static str; 6],
    /// What stands between two words: a space, or nothing where the script writes none.
    pub(crate) space: &'static str,
    /// What ends a paragraph.
    pub(crate) full_stop: &'static str,
    /// Whether a full name puts the family name first, with no space.
    pub(crate) family_first: bool,
}

impl Script {
    #[must_use]
    pub(crate) const fn words(self) -> &'static Lists {
        match self {
            Self::Latin => &LATIN,
            Self::LatinDiacritics => &LATIN_DIACRITICS,
            Self::Cyrillic => &CYRILLIC,
            Self::Arabic => &ARABIC,
            Self::Hebrew => &HEBREW,
            Self::Chinese => &CHINESE,
            Self::Japanese => &JAPANESE,
        }
    }
}

const LATIN: Lists = Lists {
    words: [
        "meeting", "report", "garden", "window", "river", "letter", "summer", "project", "budget",
        "travel", "coffee", "planning",
    ],
    given: ["Alice", "Brian", "Clara", "David", "Emma", "Frank"],
    family: ["Walker", "Hughes", "Turner", "Porter", "Fisher", "Baker"],
    space: " ",
    full_stop: ".",
    family_first: false,
};

const LATIN_DIACRITICS: Lists = Lists {
    words: [
        "réunion",
        "café",
        "straße",
        "año",
        "größe",
        "élève",
        "pièce",
        "señal",
        "łódka",
        "příběh",
        "smörgås",
        "façade",
    ],
    given: ["Zoë", "José", "Renée", "Jürgen", "Łukasz", "Søren"],
    family: ["Müller", "Núñez", "Dvořák", "Lefèvre", "Ångström", "Wałęsa"],
    space: " ",
    full_stop: ".",
    family_first: false,
};

const CYRILLIC: Lists = Lists {
    words: [
        "встреча",
        "отчёт",
        "сад",
        "окно",
        "река",
        "письмо",
        "лето",
        "проект",
        "бюджет",
        "поездка",
        "кофе",
        "план",
    ],
    given: ["Анна", "Борис", "Вера", "Дмитрий", "Елена", "Иван"],
    family: [
        "Смирнов",
        "Кузнецов",
        "Попов",
        "Соколов",
        "Лебедев",
        "Козлов",
    ],
    space: " ",
    full_stop: ".",
    family_first: false,
};

const ARABIC: Lists = Lists {
    words: [
        "اجتماع",
        "تقرير",
        "حديقة",
        "نافذة",
        "نهر",
        "رسالة",
        "صيف",
        "مشروع",
        "ميزانية",
        "سفر",
        "قهوة",
        "خطة",
    ],
    given: ["أحمد", "فاطمة", "عمر", "ليلى", "يوسف", "مريم"],
    family: ["الحسن", "العلي", "منصور", "حداد", "خوري", "نصار"],
    space: " ",
    full_stop: ".",
    family_first: false,
};

const HEBREW: Lists = Lists {
    words: [
        "פגישה",
        "דוח",
        "גן",
        "חלון",
        "נהר",
        "מכתב",
        "קיץ",
        "פרויקט",
        "תקציב",
        "נסיעה",
        "קפה",
        "תוכנית",
    ],
    given: ["דוד", "שרה", "יוסף", "רחל", "משה", "מרים"],
    family: ["כהן", "לוי", "מזרחי", "פרץ", "ביטון", "אברהם"],
    space: " ",
    full_stop: ".",
    family_first: false,
};

const CHINESE: Lists = Lists {
    words: [
        "会议", "报告", "花园", "窗户", "河流", "信件", "夏天", "项目", "预算", "旅行", "咖啡",
        "计划",
    ],
    given: ["伟", "芳", "娜", "敏", "静", "磊"],
    family: ["王", "李", "张", "刘", "陈", "杨"],
    space: "",
    full_stop: "。",
    family_first: true,
};

const JAPANESE: Lists = Lists {
    words: [
        "ほうこく",
        "にわ",
        "まど",
        "かわ",
        "てがみ",
        "なつ",
        "コーヒー",
        "プロジェクト",
        "よさん",
        "りょこう",
        "けいかく",
        "かいぎ",
    ],
    given: ["ひろし", "ゆき", "たろう", "はなこ", "けんじ", "まい"],
    family: ["佐藤", "鈴木", "高橋", "田中", "渡辺", "伊藤"],
    space: "",
    full_stop: "。",
    family_first: true,
};
