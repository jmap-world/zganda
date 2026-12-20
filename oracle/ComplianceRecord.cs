// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

using MimeKit;

namespace Oracle;

/// <summary>Keeps every compliance issue MimeKit's parser reports for one message.</summary>
internal sealed class ComplianceRecord : IMimeComplianceLogger
{
    private readonly List<MimeComplianceIssue> _issues = [];

    /// <summary>The issues reported so far, in the order the parser found them.</summary>
    internal IReadOnlyList<MimeComplianceIssue> Issues => _issues;

    /// <inheritdoc/>
    public void Log(in MimeComplianceIssue issue) => _issues.Add(issue);
}
