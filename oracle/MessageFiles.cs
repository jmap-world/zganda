// SPDX-License-Identifier: GPL-3.0-only
// SPDX-FileCopyrightText: 2026 Aryan Ameri <github@aryan.ameri.coffee>

namespace Oracle;

/// <summary>Finds the message files of a directory.</summary>
internal static class MessageFiles
{
    private const string Extension = ".eml";
    private const int Digits = 7;

    /// <summary>
    /// The names of the files of the directory named by seven decimal digits and the extension
    /// eml, in ordinal order, which is the order of their numbers.
    /// </summary>
    /// <param name="directory">The directory to read.</param>
    /// <returns>The file names, without the directory.</returns>
    /// <exception cref="IOException">The directory cannot be read.</exception>
    /// <exception cref="UnauthorizedAccessException">The directory may not be read.</exception>
    internal static string[] In(string directory) =>
        [
            .. Directory
                .EnumerateFiles(directory, "*" + Extension)
                .Select(Path.GetFileName)
                .OfType<string>()
                .Where(IsMessageFile)
                .Order(StringComparer.Ordinal),
        ];

    private static bool IsMessageFile(string name) =>
        name.Length == Digits + Extension.Length
        && name.EndsWith(Extension, StringComparison.Ordinal)
        && !name.AsSpan(0, Digits).ContainsAnyExceptInRange('0', '9');
}
