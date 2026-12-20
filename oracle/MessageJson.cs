// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

using System.Text.Json;
using MimeKit;

namespace Oracle;

/// <summary>Writes what MimeKit reads from one message file as one JSON object.</summary>
internal static class MessageJson
{
    /// <summary>
    /// How many times each kind of violation is reported for one message at most, so that a
    /// message built to produce issues cannot make its line grow without bound.
    /// </summary>
    private const int MaxIssuesPerViolation = 100;

    /// <summary>
    /// The transfer encodings of RFC 2045 and the uuencoding MimeKit also reads, as a header
    /// names them in lower case.
    /// </summary>
    private static readonly string[] KnownEncodings =
    [
        "7bit",
        "8bit",
        "binary",
        "base64",
        "quoted-printable",
        "x-uuencode",
    ];

    /// <summary>Parses the file and writes its fields and its compliance issues.</summary>
    /// <param name="writer">The writer of the line.</param>
    /// <param name="name">The file's name, written as the field named file.</param>
    /// <param name="path">The file's path.</param>
    /// <param name="cancellationToken">Stops the parse.</param>
    /// <returns>A task that completes when the object is written.</returns>
    /// <exception cref="IOException">The file cannot be read.</exception>
    /// <exception cref="UnauthorizedAccessException">The file may not be read.</exception>
    /// <exception cref="FormatException">MimeKit cannot parse the file as a message.</exception>
    internal static async Task WriteAsync(
        Utf8JsonWriter writer,
        string name,
        string path,
        CancellationToken cancellationToken
    )
    {
        ComplianceRecord record = new();
        FileStream stream = File.OpenRead(path);
        await using (stream.ConfigureAwait(false))
        {
            MimeParser parser = new(stream)
            {
                ComplianceLogger = record,
                ComplianceOptions = new MimeComplianceOptions
                {
                    MaxIssuesPerViolation = MaxIssuesPerViolation,
                },
            };
            using MimeMessage message = await parser
                .ParseMessageAsync(cancellationToken)
                .ConfigureAwait(false);

            writer.WriteStartObject();
            writer.WriteString("file", name);
            writer.WriteString("subject", message.Subject);
            WriteAddresses(writer, "from", message.From);
            WriteAddresses(writer, "to", message.To);
            WriteAddresses(writer, "cc", message.Cc);
            // MimeKit gives DateTimeOffset.MinValue for a Date header it cannot parse, as for none:
            // that is written as null, so it cannot be read as a real date.
            if (message.Headers.Contains(HeaderId.Date) && message.Date != DateTimeOffset.MinValue)
            {
                writer.WriteNumber("date", message.Date.ToUnixTimeSeconds());
            }
            else
            {
                writer.WriteNull("date");
            }
            writer.WriteString("messageId", message.MessageId);
            writer.WriteString("inReplyTo", message.InReplyTo);
            writer.WriteStartArray("references");
            foreach (string reference in message.References)
            {
                writer.WriteStringValue(reference);
            }
            writer.WriteEndArray();

            writer.WritePropertyName("body");
            IMimeEntity? body = message.Body;
            await WriteEntityAsync(writer, body, cancellationToken).ConfigureAwait(false);
            writer.WriteStartArray("violations");
            foreach (MimeComplianceIssue issue in record.Issues)
            {
                writer.WriteStartObject();
                writer.WriteString("name", issue.Violation.ToString());
                writer.WriteString("severity", issue.Severity.ToString());
                writer.WriteEndObject();
            }
            writer.WriteEndArray();
            writer.WriteEndObject();
        }
    }

    private static void WriteAddresses(
        Utf8JsonWriter writer,
        string field,
        InternetAddressList list
    )
    {
        writer.WriteStartArray(field);
        foreach (MailboxAddress mailbox in list.Mailboxes)
        {
            writer.WriteStartObject();
            writer.WriteString("name", mailbox.Name);
            writer.WriteString("address", mailbox.Address);
            writer.WriteEndObject();
        }
        writer.WriteEndArray();
    }

    /// <summary>
    /// Writes an entity: a multipart and an attached message hold parts, and a leaf part has
    /// content.
    /// </summary>
    /// <param name="writer">The writer of the line.</param>
    /// <param name="entity">The entity, or null where the message has no body.</param>
    /// <param name="cancellationToken">Stops the decoding of content.</param>
    /// <returns>A task that completes when the entity is written.</returns>
    private static async Task WriteEntityAsync(
        Utf8JsonWriter writer,
        IMimeEntity? entity,
        CancellationToken cancellationToken
    )
    {
        if (entity is null)
        {
            writer.WriteNullValue();
            return;
        }
        writer.WriteStartObject();
        writer.WriteString("type", entity.ContentType.MimeType);
        switch (entity)
        {
            case IMultipart multipart:
                writer.WriteStartArray("parts");
                foreach (IMimeEntity child in multipart)
                {
                    await WriteEntityAsync(writer, child, cancellationToken).ConfigureAwait(false);
                }
                writer.WriteEndArray();
                break;
            case IMessagePart attached:
                writer.WriteStartArray("parts");
                IMimeEntity? body = attached.Message?.Body;
                await WriteEntityAsync(writer, body, cancellationToken).ConfigureAwait(false);
                writer.WriteEndArray();
                break;
            default:
                if (entity is IMimePart part)
                {
                    await WriteLeafAsync(writer, part, cancellationToken).ConfigureAwait(false);
                }
                break;
        }
        writer.WriteEndObject();
    }

    private static async Task WriteLeafAsync(
        Utf8JsonWriter writer,
        IMimePart part,
        CancellationToken cancellationToken
    )
    {
        writer.WriteString("charset", part.ContentType.Charset);
        writer.WriteString("encoding", EncodingOf(part));
        writer.WriteString("fileName", part.FileName);
        if (part.Content is null)
        {
            writer.WriteNull("decodedLength");
            return;
        }
        MemoryStream decoded = new();
        await using (decoded.ConfigureAwait(false))
        {
            await part.Content.DecodeToAsync(decoded, cancellationToken).ConfigureAwait(false);
            writer.WriteNumber("decodedLength", decoded.Length);
        }
    }

    /// <summary>
    /// The header's own token in lower case when it is one MimeKit knows, otherwise its text as
    /// found, so that an unknown or misspelt encoding shows as written.
    /// </summary>
    /// <param name="part">The part whose header is read.</param>
    /// <returns>The encoding, or null when the part has no such header.</returns>
    private static string? EncodingOf(IMimeEntity part)
    {
        string? header = part.Headers[HeaderId.ContentTransferEncoding]?.Trim();
        return header is null
            ? null
            : Array.Find(KnownEncodings, known =>
                string.Equals(known, header, StringComparison.OrdinalIgnoreCase)
            ) ?? header;
    }
}
