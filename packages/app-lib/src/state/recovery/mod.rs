// SPDX-FileCopyrightText: 2026 Axolotl Team
// SPDX-License-Identifier: GPL-3.0-only

//! Per-operation immutable recovery records. SQL retains only publication decisions.
pub(crate) mod coordinator;
pub(crate) mod record;
