// SPDX-License-Identifier: MPL-2.0
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

using System.Buffers;
using System.Text.Json;

namespace Oracle;

/// <summary>
/// Reads every generated message file of a directory with MimeKit and prints, for each, one JSON
/// line of what MimeKit made of it. It decides nothing: the caller compares the lines with what
/// it meant to write.
/// </summary>
internal static class Program
{
    private const int Success = 0;
    private const int UnreadableFile = 1;
    private const int Usage = 2;

    private static readonly byte[] Newline = "\n"u8.ToArray();

    private static async Task<int> Main(string[] args)
    {
        if (args is not [var directory])
        {
            await Console
                .Error.WriteLineAsync(
                    "usage: Oracle <directory of NNNNNNN.eml files>".AsMemory(),
                    CancellationToken.None
                )
                .ConfigureAwait(false);
            return Usage;
        }

        string[] names;
        try
        {
            names = MessageFiles.In(directory);
        }
        catch (Exception error) when (error is IOException or UnauthorizedAccessException)
        {
            await Console
                .Error.WriteLineAsync(
                    $"oracle: {directory}: {error.Message}".AsMemory(),
                    CancellationToken.None
                )
                .ConfigureAwait(false);
            return Usage;
        }

        BufferedStream output = new(Console.OpenStandardOutput());
        await using (output.ConfigureAwait(false))
        {
            return await WriteLinesAsync(output, directory, names, CancellationToken.None)
                .ConfigureAwait(false);
        }
    }

    private static async Task<int> WriteLinesAsync(
        Stream output,
        string directory,
        string[] names,
        CancellationToken cancellationToken
    )
    {
        ArrayBufferWriter<byte> line = new();
        Utf8JsonWriter writer = new(line);
        await using (writer.ConfigureAwait(false))
        {
            foreach (string name in names)
            {
                // A line is written only once the whole message has been read, so a failure
                // never leaves half a line behind it.
                line.ResetWrittenCount();
                writer.Reset(line);
                try
                {
                    await MessageJson
                        .WriteAsync(writer, name, Path.Join(directory, name), cancellationToken)
                        .ConfigureAwait(false);
                }
                catch (Exception error)
                    when (error is IOException or UnauthorizedAccessException or FormatException)
                {
                    await output.FlushAsync(cancellationToken).ConfigureAwait(false);
                    await Console
                        .Error.WriteLineAsync(
                            $"oracle: {name}: {error.Message}".AsMemory(),
                            cancellationToken
                        )
                        .ConfigureAwait(false);
                    return UnreadableFile;
                }
                await writer.FlushAsync(cancellationToken).ConfigureAwait(false);
                await output
                    .WriteAsync(line.WrittenMemory, cancellationToken)
                    .ConfigureAwait(false);
                await output.WriteAsync(Newline, cancellationToken).ConfigureAwait(false);
            }
        }
        return Success;
    }
}
