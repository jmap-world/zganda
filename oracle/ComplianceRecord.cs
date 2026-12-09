// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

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
