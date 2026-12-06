// SPDX-FileCopyrightText: Rinth, Inc. and Modrinth contributors
// SPDX-License-Identifier: GPL-3.0-only

package com.modrinth.theseus.agent;

// Must be kept up-to-date with quick_play_version.rs
public enum QuickPlayServerVersion {
    BUILTIN,
    BUILTIN_LEGACY,
    INJECTED,
    UNSUPPORTED;

    public static final QuickPlayServerVersion CURRENT =
            valueOf(System.getProperty("modrinth.internal.quickPlay.serverVersion"));
}
